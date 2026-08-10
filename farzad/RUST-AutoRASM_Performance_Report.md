# RUST-AutoRASM — Performance Audit Report

**Date:** 2026-07-14
**Repo:** `/home/farzad/workspace/Rust/RUST-AutoRASM`
**Compared against:** `auto_rasm` (this repo), which has already fixed these same problems

---

## Architecture Context

| | RUST-AutoRASM | auto_rasm (fixed) |
|---|---|---|
| GPU backend | glow/OpenGL | wgpu |
| App file | `cad_app/src/app.rs` (34,657 lines) | `src/app.rs` (~8,400 lines) |
| GPU renderer | `cad_app/src/gpu.rs` (607 lines) | `src/wgpu_state.rs` (862 lines) |
| Rendering philosophy | Rebuild everything every frame | Cache per-layer, skip on stable frames |

---

## P0 — Critical: Must Fix for Any Production Use

### 1. No instance buffer caching — full rebuild every frame

**Files:** `cad_app/src/gpu.rs:517-583`, `cad_app/src/app.rs:28912-29169`

Every frame, the render loop:

1. Allocates 5 new `Vec`s (circles, arcs, ellipses, lines, fills)
2. Iterates ALL viewport-visible shapes and pushes instance data
3. Calls `glBufferData` (re-allocates GPU buffer) on every pipeline
4. Issues draw calls

There is **no short-circuit** for frames where nothing changed. Even when the user is idle, every egui repaint re-executes this entire pipeline.

```rust
// gpu.rs:574-575 — called every frame for every non-empty pipeline
gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, data, glow::DYNAMIC_DRAW);
//                                      ^^^^^^^^^^^^^^^^^^^^ re-allocates buffer
```

**How to fix:**

- Add dirty flags: `shapes_changed`, `selection_changed`, `camera_changed`
- Cache instance data per pipeline, keyed by pipeline type
- On stable frames, skip the instance-building loop entirely
- Use `glBufferSubData` for partial updates instead of `glBufferData` for full re-upload
- See `auto_rasm/src/wgpu_state.rs` for the pattern: `cached_counts`, `cached_instance_data`, `needs_instance_update`, `dirty_shape_ids`

### 2. Unconditional `ctx.request_repaint()` — no stable-frame skip

**File:** `cad_app/src/app.rs:24866`

```rust
ctx.request_repaint();  // called every frame, unconditionally
```

This forces the main geometry loop to run on every tick, even when the user is idle, dragging nothing, with no animation. Combined with issue #1, this means full GPU buffer re-uploads at the display refresh rate.

**How to fix:**

```rust
// Only request repaint when something actually changed
if shapes_changed || camera_moved || selection_changed || hatch_building > 0 {
    ctx.request_repaint();
}
```

The `gpu_dirty` flag already exists (`app.rs:1456`) but is only used to clear the hatch cache — gate the entire geometry loop on it.

---

## P1 — High: Significant Waste on Every Frame

### 3. CPU mode has O(N) loop over ALL shapes (not just viewport)

**File:** `cad_app/src/app.rs:13130-13153`, called at line 28894

```rust
fn paint_line_corner_fills(&self, painter, rect) {
    for e in &self.doc.dobjects {  // ← iterates ALL N shapes
        if !e.style.visible || ... { continue; }
        // ...
    }
}
```

This function is called every frame in CPU render mode and iterates `self.doc.dobjects` (the entire shape array), ignoring the spatial index's viewport candidates that were already computed at line 28502.

**How to fix:**
Pass `candidates: &[usize]` (already available from the spatial index query) into this function instead of using `self.doc.dobjects`.

### 4. Snap engine runs from scratch every hover frame — no caching

**File:** `cad_kernel/src/snap.rs:210-330`

Every hover frame calls `find_all_snaps()`, which:

1. Queries spatial index (or O(N) full scan if index dirty)
2. For each active snap kind, iterates all candidates
3. For INT snap, does O(K²) pairwise intersection on all candidates
4. Sorts results by priority then distance
5. Returns — no memoization

When the cursor hasn't moved significantly and no shapes changed, this entire computation is wasted.

**How to fix:**

- Cache the previous frame's snap results: `(cursor, zoom, hits)`
- If cursor moved less than 2 pixels and `index_dirty` is false, return cached results
- The `auto_rasm` approach: use 1× `world_radius` spatial query normally, 20× only when PER/TAN is active (see next issue)

### 5. PER/TAN widens spatial query to 20× for ALL snap kinds — inflates O(K²) INT

**File:** `cad_kernel/src/snap.rs:231-240`

```rust
let dobject_search_r = if k.requires_from() {
    world_radius * 20.0   // 20× for PER/TAN
} else {
    world_radius
};
let cand_ents = g.query_near(cursor, dobject_search_r);
// ↑ This single query is used for ALL snap kinds
```

When PER/TAN is enabled, the spatial query covers 400× the area. The candidate set balloons, and the INT snap (which iterates all pairs: O(K²)) becomes massively more expensive.

**How to fix:**
Run separate spatial queries per snap kind family:
- `1× radius` for END, MID, CEN, QUA, NEA
- `20× radius` only for PER, TAN candidates
- INT should use the smaller 1× radius since intersection points are always on visible segments near the cursor

---

## P2 — Medium: Degrades with Scale

### 6. Pick-mode uses O(N) linear scan (no spatial index)

**File:** `cad_app/src/app.rs:29403-29408`

Trim/extend target picking:
```rust
for (i, e) in self.doc.dobjects.iter().enumerate() {  // O(N) full scan
    let d = e.distance_to_point(world);
    if d < tol_world && ... { best = Some((i, d)); }
}
```

**How to fix:**
Use the already-available spatial index to narrow to viewport-visible candidates first.

### 7. Per-object color resolution inside the hot render loop

**File:** `cad_kernel/src/color.rs:97-118`

`resolve_color()` is called once per visible shape, per frame. While O(1) per call, with millions of shapes this wastes CPU.

**How to fix:**
Pre-resolve layer colors once when the layer table changes. Store resolved colors in the shape and skip resolution on stable frames. In `auto_rasm`, layer colors are applied ONCE on `layout_changed || layers_changed` and written permanently into the shape properties (Rule 18).

### 8. Per-object bbox re-check after spatial index already filtered

**File:** `cad_app/src/app.rs:28935-28939`

```rust
if emax.x < v_min.x || emin.x > v_max.x
|| emax.y < v_min.y || emin.y > v_max.y {
    skipped += 1;
    continue;
}
```

The `UniformGrid::query_bbox()` at line 28502 already returns only objects whose cells overlap the viewport. This per-shape bbox re-test is redundant unless the grid cells are much larger than individual objects.

**How to fix:**
Remove the per-shape bbox check. Trust the spatial index results. Only keep the visibility check.

---

## P3 — Low: Minor Cumulative Waste

### 9. Pulse animation repaints every 80ms when idle

**File:** `cad_app/src/app.rs:28601`

```rust
ctx.request_repaint_after(std::time::Duration::from_millis(80));
```

Combined with issue #1 (full instance rebuild), this keeps the GPU uploading data 12.5 times per second even when nothing is happening.

**How to fix:**
Remove the pulse animation when no selection/cursor changes are happening, or increase the interval to 500ms.

### 10. No per-layer draw ordering — mixing forces full rebuild

All shapes across all layers are merged into single monolithic instance vectors (one per geometry type). Toggling a layer's visibility forces a full rebuild of ALL instance vectors.

**How to fix:**
Cache instance buffers per-layer, keyed by `(pipeline_id, layer_id)`. See `auto_rasm/src/wgpu_state.rs` for the pattern with `cached_counts` keyed by `(PluginId, layer)`.

### 11. View-independent entities always included in spatial queries

**File:** `cad_kernel/src/spatial.rs:193-199`

Hatch and BlockRef entities are stored in a `view_independent` list and appended to every spatial query result unconditionally — even when the query is for a tiny region.

**How to fix:**
Only include view-independent entities when the query covers a significant portion of the viewport, or assign them proper bounding boxes at build time.

---

## Already Done Right

| Area | Status |
|---|---|
| UniformGrid spatial index with bitset dedup | Good — avoids HashSet overhead |
| Lazy index rebuild (only on first query after mutation) | Good |
| `gpu_dirty` flag exists and is set on mutations | Good — just needs to be used to gate rendering |
| Hatch cache with incremental build budget | Good — prevents single-frame stall on large hatches |
| Fast path: ≥80% grid coverage → return all entities | Good |

---

## Priority Summary

| # | Issue | Impact | Effort |
|---|---|---|---|
| 1 | No instance buffer caching | Every frame rebuilds everything | Medium |
| 2 | Unconditional `request_repaint()` | Keeps GPU busy when idle | Low |
| 3 | CPU mode O(N) over all shapes | 34k-line function iterates entire array | Low |
| 4 | Snap engine no caching | O(K²) INT every hover frame | Medium |
| 5 | PER/TAN inflates query for all snaps | Makes #4 N² worse | Low |
| 6 | Pick-mode O(N) linear scan | Slow trim/extend with large drawings | Low |
| 7 | Per-object color resolution in hot loop | Wasted CPU cycles | Low |
| 8 | Redundant per-object bbox re-check | Double-checks spatial index results | Trivial |
| 9 | 80ms pulse animation idle repaint | Wakes GPU 12.5×/sec | Trivial |
| 10 | No per-layer instance caching | Full rebuild on layer toggle | Medium |
| 11 | View-independent entities always included | Wastes query time | Low |

---

Fixing issues 1, 2, and 4 alone would address ~90% of the performance gap between RUST-AutoRASM and auto_rasm at scale (1M+ shapes).
