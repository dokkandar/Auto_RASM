# RUST-AutoRASM — Open Issues Report

**Date:** 2026-07-16
**Repo:** `/home/farzad/workspace/Rust/RUST-AutoRASM`
**Scope:** All bugs and performance issues confirmed STILL PRESENT after latest pull.

---

## BUGS

---

### B1 — Drawing tools have no undo (10 of 11 tools)

**Severity:** P0
**Files:** `cad_app/src/app.rs`

The following tool-finalisation paths call `add_dobject()` without a preceding `snapshot_doc()`. A single Ctrl+Z reverts all objects drawn since the last unrelated snapshot.

| Tool | Approx. line |
|------|-------------|
| Line | 20832 |
| Rectangle | 20860 |
| Wall | 20875 |
| Polyline | 20666 |
| Spline | 20678, 20718 |
| Point | 20929 |
| Ellipse | 20964 |
| EllipseArc | 20996 |
| Arc | 21024 |
| Circle (2-click path) | 20942 |

The new `flow_finish_circle` (line 17143) correctly calls `snapshot_doc()` before `add_dobject()` and is the pattern to follow.

**Fix:**
```rust
// Before each add_dobject() call in the tool-finalisation paths above:
self.snapshot_doc();
self.doc.add_dobject(obj);
self.gpu_dirty = true;
self.index_dirty = true;
```

---

### B2 — Layer operations have no undo

**Severity:** P0
**Files:** `cad_app/src/app.rs`

All layer mutations in `render_layer_panel()` bypass `snapshot_doc()`:

| Operation | Approx. line |
|-----------|-------------|
| Add layer | 11264 |
| Delete layer | 11282 |
| Rename layer | 11509 |
| Visibility toggle | 11492 |
| Freeze toggle | 11498 |
| Active layer change | 11483 |

These are permanent, unrecoverable changes.

**Fix:**
```rust
// Before each layer mutation:
self.snapshot_doc();
// … then perform the mutation
self.gpu_dirty = true;
self.index_dirty = true;
```

Consider whether `Active layer change` warrants its own undo entry or should be excluded (most CAD apps don't undo view/layer switching).

---

### B3 — Parametric solver clears entire redo history

**Severity:** P1
**Files:** `cad_app/src/app.rs:35895`

Every parametric solve calls `snapshot_doc()`, which unconditionally clears `self.redo_stack` (line ~15328). The solver keeps a private `before` clone for rollback but still kills the global redo history.

**Fix:**
Instead of `snapshot_doc()`, push to `undo_stack` separately without clearing `redo_stack`:
```rust
let before = self.doc.clone();
// … solve …
if failed {
    self.doc = before;
} else {
    let current = std::mem::replace(&mut self.doc, before);
    self.undo_stack.push(current);
    // Do NOT clear self.redo_stack
}
```
Or add a `snapshot_doc_preserve_redo()` that skips the `redo_stack.clear()`.

---

### B4 — Chamfer does not support Walls (fillet does)

**Severity:** P1
**Files:** `cad_app/src/app.rs:19366-19472`, `cad_kernel/src/modify.rs:395-435`

The chamfer dispatcher only routes `Line+Line`. The `apply_chamfer_lines` helper explicitly rejects non-Line types. Compare with `apply_fillet` which accepts `Geom::Line | Geom::Wall` on line 19156.

**Fix:**
Add `Geom::Wall` to the chamfer dispatcher's type check and in `apply_chamfer_lines`:
```rust
// cad_app/src/app.rs ~19487 — change:
(Geom::Line(a), Geom::Line(b)) => (*a, *b),
// to:
(Geom::Line(a) | Geom::Wall(a), Geom::Line(b) | Geom::Wall(b)) => (*a, *b),
```
The kernel's `chamfer_lines` already operates on `Line` — just extract the `Line` from the `Wall` variant.

---

### B5 — EllipseArc, Circle, Ellipse extend not supported

**Severity:** P1
**Files:** `cad_kernel/src/trim.rs:576`

The `extend_to()` match has arms for `Line`, `Arc`, `Wall`, and `Polyline`. All other types fall to a wildcard that returns `Err("extend: only Line / Arc / Wall are supported in v1")`.

**Fix:**
For `Circle` and `Ellipse`: extend is geometrically impossible (closed curves have no free end to extend). Return a clear error: `Err("cannot extend closed shapes")`.

For `EllipseArc`: compute the tangent direction at the picked endpoint, find the intersection of the tangent ray with the boundary, and move the endpoint there. This follows the same pattern as the `Arc` arm.

---

### B6 — Chamfer d1=d2=0 creates degenerate zero-length bridge

**Severity:** P2
**Files:** `cad_kernel/src/modify.rs:395-400`

```rust
if d1 < 0.0 || d2 < 0.0 { return Err("chamfer: distances must be ≥ 0"); }
```
Both distances zero passes this guard. `walk_from_corner(0)` returns the corner itself, producing coincident endpoints and a zero-length line.

**Fix:**
Add a guard for the d1=d2=0 case before the existing check (mirror how fillet handles r=0):
```rust
if d1 == 0.0 && d2 == 0.0 {
    return Err("chamfer: at least one distance must be > 0");
}
if d1 < 0.0 || d2 < 0.0 { return Err("chamfer: distances must be ≥ 0"); }
```

---

### B7 — Spline/Hatch silently fail as cutters in trim/extend

**Severity:** P2
**Files:** `cad_kernel/src/intersect.rs:55-61`

```rust
(Hatch(_), _) | (_, Hatch(_)) => Vec::new(),
(Spline(_), _) | (_, Spline(_)) => Vec::new(),
```
Both return empty vectors. The user gets `"target has no intersection with the cutting edges"` — misleading since the geometry does intersect but the math isn't implemented.

**Fix:**
For Spline: NURBS-NURBS intersection is a deferred feature. The error message should say `"trim/extend with spline cutters is not yet supported"` rather than the generic "no intersection" message. Add this check in `apply_trim_pick`/`apply_extend_pick` before entering the kernel call.

For Hatch: a hatch's boundary is stored as `Vec<Geom>`. Decompose it into its constituent segments and intersect each against the target individually.

Alternatively: return a specific `Err` variant from the kernel so the app can display a meaningful message without needing to inspect geometry types at the callsite.

---

### B8 — Offset undo bypasses redo stack; no state cleanup on error rollback

**Severity:** P2
**Files:** `cad_app/src/app.rs:18083`

On offset failure:
```rust
if let Some(prev) = self.undo_stack.pop() { self.doc = prev; }
```
Pops the just-pushed snapshot but does **not**:
- Push the discarded current state to `redo_stack`
- Set `self.index_dirty = true`
- Set `self.gpu_dirty = true`
- Clear `self.intersections`

The same pattern repeats in 10 other error-rollback locations (trim: 18575, 18582, 18619; extend: 18672, 18678, 18695; fillet: 19195, 19231; chamfer: 19404, 19468).

**Fix:**
Create a helper function for error rollback that handles all cleanup:
```rust
fn rollback_last_snapshot(&mut self) {
    if let Some(prev) = self.undo_stack.pop() {
        self.redo_stack.push(std::mem::replace(&mut self.doc, prev));
    }
    self.index_dirty = true;
    self.gpu_dirty = true;
    self.intersections.clear();
}
```
Replace all individual `undo_stack.pop()` error-restore calls with `self.rollback_last_snapshot()`.

---

### B9 — WallStyle.insulation, Block.params, Block.cut_edges not persisted

**Severity:** P2
**Files:** `cad_io/src/rsm.rs`

| Field | Load default | Writer |
|-------|-------------|--------|
| `WallStyle.insulation` | `false // not persisted yet` (line 782) | Not written (line 234-243) |
| `Block.params` | `Vec::new()` (lines 751, 1012, 1022) | Not written |
| `Block.cut_edges` | `Vec::new()` | Not written |

These are structural fields that round-trip silently lose data.

**Fix:**
1. Write `insulation` as a byte flag in the wall-def record (RSM `WALLTYPE` section).
2. Write `Block.params` as a separate sub-table with key-value pairs per block definition.
3. Write `Block.cut_edges` as an index list referencing the block's geometry.
4. On load, read them with `#[serde(default)]` for backward compat with older files.

---

### B10 — DXF Hatch silently produces empty export (data loss)

**Severity:** P2
**Files:** `cad_io/src/dxf.rs:764`

```rust
Geom::Hatch(_) => {}  // empty arm — silently drops the entity
```
Hatch is a first-class geometry type but vanishes from DXF files.

**Fix:**
Write the hatch boundary as a closed polyline or individual line segments to DXF. Hatch fill patterns (solid/hatch) can use the DXF HATCH entity (group code `(0 . "HATCH")`) with boundary path data, or as a fallback, explode to the boundary polyline(s) with a note in the user-facing log that hatch fill was discarded.

---

### B11 — `status_msg` field referenced in AGENTS.md but does not exist

**Severity:** P3
**Files:** `cad_app/src/app.rs`

AGENTS.md Rule 10 mandates `self.status_msg = Some(...)` for surfacing errors. The `CadApp` struct has no `status_msg` field. Errors are routed to `self.history.push(...)` (command transcript) and `self.set_prompt(...)`.

**Fix:**
Either add the field to `CadApp`:
```rust
pub status_msg: Option<String>,  // displayed in a status bar widget
```
And render it in the UI footer, then update all error paths to set it. Or update AGENTS.md Rule 10 to document the actual error-surfacing mechanism (`self.history.push(...)` + `ctx.request_repaint()`).

---

### B12 — RSM cross-reference indices have no bounds validation

**Severity:** P3
**Files:** `cad_io/src/rsm.rs:718`

```rust
let layer = r.u32()?;
```
Layer and linetype indices are read as raw u32 with no validation against `doc.layers.len()` / `doc.linetypes.len()`. A corrupt file causes a panic in downstream indexing.

**Fix:**
Wrap the load in index validation:
```rust
let layer_idx = r.u32()?;
if layer_idx as usize >= doc.layers.len() {
    return Err(RSMError::InvalidIndex("layer", layer_idx));
}
```
Do the same for `linetype` at ~line 720.

---

### B13 — Error messages for trim/extend failure are sometimes misleading

**Severity:** P3
**Files:** `cad_app/src/app.rs` (trim/extend dispatch)

When a spline is used as cutter, the kernel returns empty intersections, and the app says "target has no intersection with the cutting edges". The user sees intersecting geometry but gets told there's no intersection.

**Fix:**
Add pre-checks in `apply_trim_pick` and `apply_extend_pick` that inspect cutter geometry types and return specific messages like `"trim/extend with spline cutters is not yet supported"` for known-unimplemented combinations, before calling the kernel.

---

## PERFORMANCE

---

### P1 — No instance buffer caching: full GPU buffer rebuild every frame

**Severity:** P0 (critical for drawings with >10k shapes)
**Files:** `cad_app/src/gpu.rs:517-583`, `cad_app/src/app.rs:29716-30145`

Every frame:
1. Allocates 5 new `Vec`s for instance data
2. Iterates ALL viewport-visible shapes
3. Calls `glBufferData` (full GPU buffer reallocation) on every non-empty pipeline

The `gpu_dirty` flag exists (line 1531) and is set on mutations but is never used to skip the render loop. It's only used to flush the hatch cache.

**Fix (2-phase):**

Phase 1 — short-circuit on stable frames:
```rust
// At the top of the render block (~line 29716):
if !self.gpu_dirty && !self.index_dirty {
    return;  // no geometry/visibility changes → reuse last frame's GPU state
}
```

Phase 2 — cache instance data:
```rust
// In GpuShapeRenderer, cache per-pipeline:
cached_circle_data: Vec<CircleInstance>,
cached_line_data: Vec<LineInstance>,
// etc.

// Only rebuild when dirty; otherwise re-issue draw calls with cached buffers.
// Use glBufferSubData for partial updates when possible.
```

---

### P2 — Unconditional `ctx.request_repaint()` prevents GPU from idling

**Severity:** P0
**Files:** `cad_app/src/app.rs:26018`

```rust
ctx.request_repaint();  // called every frame, top of update()
```
Even when the user is idle, the GPU re-uploads buffers every vsync.

**Fix:**
Gate the repaint request on actual state changes:
```rust
let needs_repaint = self.gpu_dirty
    || self.index_dirty
    || self.camera_changed
    || self.selection_changed
    || self.hatch_cache.building > 0
    || self.pulse_animation_active;
if needs_repaint {
    ctx.request_repaint();
}
```
Track `camera_changed` by comparing the viewport rect and zoom to their previous values each frame, and reset it after consuming.

---

### P3 — CPU render mode iterates ALL shapes (not just viewport-filtered candidates)

**Severity:** P1
**Files:** `cad_app/src/app.rs:13854-13877`

`paint_line_corner_fills` iterates `for e in &self.doc.dobjects` — all N shapes, ignoring the spatial index's viewport candidates already computed at line 29717.

**Fix:**
Pass the candidate list into this function:
```rust
fn paint_line_corner_fills(&self, painter: &Painter, candidates: &[usize]) {
    for &idx in candidates {
        let e = &self.doc.dobjects[idx];
        // … rest of logic unchanged …
    }
}
```
The caller already has `candidates` from the spatial index query — just forward it.

---

### P4 — Snap engine recomputes from scratch every hover frame

**Severity:** P1
**Files:** `cad_kernel/src/snap.rs:199-330`

`find_all_snaps()` re-queries the spatial index, re-computes all snap points, re-sorts — every mouse-move frame, even when cursor hasn't moved and shapes haven't changed.

**Fix:**
```rust
// In the snap engine or CadApp:
struct SnapCache {
    cursor: Vec2,
    zoom: f64,
    hits: Vec<SnapResult>,
    index_generation: u64,
}

// In find_all_snaps (or the app's hover handler):
if let Some(cache) = &self.snap_cache {
    let moved_pixels = (world_cursor - cache.cursor).length() * zoom_pixels_per_unit;
    if moved_pixels < 2.0 && !self.index_dirty {
        return cache.hits.clone();
    }
}
self.snap_cache = Some(SnapCache { cursor: world_cursor, zoom, hits, index_generation });
```

---

### P5 — `resolve_color()` called per shape per frame in hot render loop

**Severity:** P2
**Files:** `cad_app/src/app.rs:29872-29874, 29952-29954, 30029-30031, 30076-30078, 30101-30103, 30175-30177`

Color resolution (ACI → RGB, layer color inheritance) runs for every visible shape every frame, in all render branches (APX, CPU, GPU).

**Fix:**
Pre-resolve layer colors once when layers change:
```rust
// In CadApp:
needs_color_apply: bool,  // set true when layer colors change

// At the top of the render block:
if self.needs_color_apply {
    for e in &mut self.doc.dobjects {
        let (r, g, b) = resolve_color(e.style.color, e.style.layer, &self.doc.layers);
        // Store resolved color directly on the shape or in a parallel Vec
    }
    self.needs_color_apply = false;
}
```
The render loop then reads the pre-resolved color without calling `resolve_color()`.

---

### P6 — Redundant per-shape bbox check after spatial index already filtered

**Severity:** P2
**Files:** `cad_app/src/app.rs:29852-29855 (APX), 29994-30000 (CPU), 30160-30168 (GPU)`

All three render branches re-check per-shape bounding boxes against the viewport, even though `UniformGrid::query_bbox()` already returned only objects whose cells overlap the viewport.

**Fix:**
Remove the per-shape bbox checks. The spatial index guarantees viewport overlap. Only keep the `sd.visible` check.

---

### P7 — Monolithic instance arrays force full rebuild on any layer toggle

**Severity:** P2
**Files:** `cad_app/src/gpu.rs:95-100`

Instance arrays (`circle`, `arc`, `ellipse`, `line`, `fill`) merge all layers into single monolithic vectors. Toggling a single layer's visibility forces a full rebuild of all instance arrays.

**Fix:**
Cache instance data per layer, keyed by `(geometry_type, layer_id)`:
```rust
// In GpuShapeRenderer:
cached_instances: HashMap<(String, u32), Vec<u8>>,  // (pipeline_key, layer_id) → instance bytes

// In the render loop:
for layer in doc.layers.iter() {
    if !layer.shown() { continue; }
    let key = ("circle", layer.id);
    if !gpu_dirty_for_layer(layer.id) {
        // Reuse cached data
        renderer.draw_circles(&cached_instances[&key]);
    } else {
        // Rebuild only this layer's data
    }
}
```

---

### P8 — Hatch/BlockRef appended to EVERY spatial query unconditionally

**Severity:** P3
**Files:** `cad_kernel/src/spatial.rs:192-198`

After the cell-based spatial query, `view_independent` entities (Hatch, BlockRef) are unconditionally appended via a dedup loop. On a tiny viewport query, this pulls in all hatches and block refs in the drawing.

**Fix:**
Assign proper bounding boxes to Hatch and BlockRef at index build time so they participate in the regular cell-based query. Hatch bbox = union of boundary geometry bboxes. BlockRef bbox = block geometry bbox transformed by the insertion matrix.

Remove or gate the `view_independent` fallback:
```rust
// Only include view-independent entities when the query covers enough area:
if query_area > total_area * 0.25 {
    results.extend(&self.view_independent);
}
```

---

## Priority Summary

### P0 — Must fix before any production use

| # | Area | Issue |
|---|------|-------|
| B1 | Undo | Drawing tools have no undo |
| B2 | Undo | Layer operations have no undo |
| P1 | GPU | No instance buffer caching |
| P2 | GPU | Unconditional request_repaint |

### P1 — Degrades UX significantly

| # | Area | Issue |
|---|------|-------|
| B3 | Undo | Parametric solver clears redo |
| B4 | Feature | Chamfer no Wall support |
| B5 | Feature | EllipseArc/Circle/Ellipse extend not supported |
| P3 | CPU | paint_line_corner_fills O(N) over all shapes |
| P4 | Snap | No snap result caching |

### P2 — Noticeable at scale

| # | Area | Issue |
|---|------|-------|
| B6 | Correctness | Chamfer d1=d2=0 degenerate |
| B7 | Correctness | Spline/Hatch silent cutter failure |
| B8 | Undo | Offset undo bypasses redo + no rollback cleanup |
| B9 | Save | Wall/Block params not persisted |
| B10 | Save | DXF Hatch silently dropped |
| P5 | GPU | Per-shape color resolution in hot loop |
| P6 | GPU | Redundant per-shape bbox check |
| P7 | GPU | No per-layer instance caching |

### P3 — Nice to have

| # | Area | Issue |
|---|------|-------|
| B11 | DX | status_msg field missing |
| B12 | Save | RSM index bounds validation |
| B13 | UX | Misleading trim/extend error messages |
| P8 | Spatial | View-independent entities always queried |
