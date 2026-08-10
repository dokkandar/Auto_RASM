# RUST-AutoRASM — Bugs & Incomplete Features Report

**Date:** 2026-07-14
**Repo:** `/home/farzad/workspace/Rust/RUST-AutoRASM`

---

## 1. Save/Load — Data Loss & Missing Serialization

### HIGH — DXF text round-trip completely broken

**File:** `cad_io/src/dxf.rs:345-500, 728-744`

The DXF writer emits TEXT entities. The DXF reader has no TEXT handler. Any DXF file containing text (including text written by this app) silently drops all TEXT entities on import.

### HIGH — DXF silently drops Splines, Hatches, Dimensions

**File:** `cad_io/src/dxf.rs:704, 708`

`Geom::Hatch` and `Geom::Spline` produce empty output in the DXF writer (silent data loss). No reader handlers exist for any of them.

### MEDIUM — WallStyle.insulation, Block.params, Block.cut_edges not persisted

**File:** `cad_io/src/rsm.rs:234, 119-131, 751`

Three fields on core data structures are explicitly marked "not persisted yet" with hardcoded defaults on load. Round-trip save/load silently discards them.

### MEDIUM — Dimension DXF export writes only text label, no geometry

**File:** `cad_io/src/dxf.rs:745-765`

The writer creates a TEXT entity for the dimension string only — no polyline geometry for dimension lines or extension lines. When re-imported, even the text is dropped (see TEXT bug above). Dimensions are entirely lost in DXF.

### MEDIUM — BlockRef DXF export explodes blocks (lossy round-trip)

**File:** `cad_io/src/dxf.rs:766-784`

Block instances are expanded to world-space geometry on export. Block identity, nesting, scaling, and rotation are lost. The DXF reader correctly imports INSERT as BlockRef, but the writer destroys them.

### LOW — No file integrity checksum

**File:** `cad_io/src/rsm.rs`

The RSM format has no CRC or checksum. Single-bit corruption (disk bit-rot, bad transfer) is undetectable and produces silently corrupted geometry.

### LOW — DXF reader misses standard properties

**File:** `cad_io/src/dxf.rs:621-640, 637`

TrueColor (group 420), lineweight (group 370), and linetype scale (group 48) are not emitted in DXF export. Colors default to ByLayer, lineweights default to 0.

### LOW — Layer visible/frozen conflated in DXF import

**File:** `cad_io/src/dxf.rs:148-151`

Both `visible` and `frozen` derive from `(flags & 0x01)`, making them mutually exclusive. The DXF standard allows independent control.

### LOW — No bounds-check on cross-reference indices

**File:** `cad_io/src/rsm.rs:718`

Layer and linetype indices from file are raw u32 with no validation. Corrupt files can produce out-of-bounds lookups.

---

## 2. Undo/Redo — Missing Coverage & Bugs

### HIGH — Drawing tools have NO undo support

**File:** `cad_app/src/app.rs:20057-20259`

Line, Rectangle, Wall, Point, Circle, Ellipse, EllipseArc, Arc, Text, Dimension — all call `add_dobject()` without `snapshot_doc()`. The user can draw dozens of objects and a single Ctrl+Z reverts all of them to the last snapshot from a completely different operation. There is no per-object undo for basic drawing.

### HIGH — Layer operations have NO undo support

**File:** `cad_app/src/app.rs:10627, 10645, 10872`

Adding, deleting, and renaming layers mutate the document with no `snapshot_doc()` call. Layer visibility, freeze, and lock toggles are also non-undoable. These are permanent changes.

### HIGH — Parametric solver silently clears redo history

**File:** `cad_app/src/app.rs:34592-34606`

Every parametric solve calls `snapshot_doc()`, which unconditionally calls `self.redo_stack.clear()`. The entire redo history is lost on every solve, even successful ones.

### MEDIUM — Offset command's internal undo bypasses redo stack

**File:** `cad_app/src/app.rs:4738-4744`

The Offset `u` sub-command pops `undo_stack` directly without pushing to `redo_stack`. Redo is impossible after this internal undo. Selection is not cleared.

### MEDIUM — Error rollback paths skip state cleanup (17 locations)

**File:** `cad_app/src/app.rs:17358, 17850, 17857, 17894, ...`

When an operation fails and restores the document via `undo_stack.pop()`, the code does not set `index_dirty = true`, `gpu_dirty = true`, or clear `intersections`. The stale spatial index may serve wrong results until the next mutation.

### LOW — Hatch preview snapshot interleaving

**File:** `cad_app/src/app.rs:7000, 8880`

If another operation calls `snapshot_doc()` while the hatch confirm panel is open (e.g., grip drag), the undo stack gets an out-of-order snapshot. Subsequent undo after hatch confirm may skip to the wrong state.

### LOW — `do_undo()` doesn't invalidate derived state

**File:** `cad_app/src/app.rs:14625-14682`

When restoring a full document snapshot, cached texture signatures and block lookups are not invalidated. Self-corrects on next frame but produces one frame of stale rendering.

---

## 3. Trim/Extend — Bugs & Gaps

### MEDIUM — Spline and Hatch silently fail as cutters

**File:** `cad_kernel/src/intersect.rs:55, 60-61`

Spline↔Anything and Hatch↔Anything intersection queries return empty vectors. Using a Spline or Hatch as a cutting edge produces `Err("target has no intersection with the cutting edges")` — misleading since the intersection exists but isn't detected.

### MEDIUM-HIGH — EllipseArc, Circle, and Ellipse extend NOT supported

**File:** `cad_kernel/src/trim.rs:576`

The `extend_to()` match has arms only for Line, Arc, Wall, and Polyline. All other types (including `EllipseArc`) fall to a catch-all `Err`. EllipseArc is a first-class editable shape but cannot be extended.

### MEDIUM — Arc extend can choose wrong end

**File:** `cad_kernel/src/trim.rs:528-563`

The `at_end` flag uses `pick.dist(e2) < pick.dist(e1)` — raw distance from click to endpoints. If the user clicks near the arc midpoint but slightly closer to one endpoint, the wrong side extends.

### MEDIUM — Polyline extend only touches end segments

**File:** `cad_kernel/src/trim.rs:458-491`

Interior polyline vertices cannot be extended. Only the first or last segment is targeted.

### LOW — Extend has no debug logging

**File:** `cad_app/src/app.rs:17935-17975`

`apply_trim_pick` has extensive geometry/intersection logging. `apply_extend_pick` has none — missing pre-extend geometry dumps and `EdgMod` status.

---

## 4. Fillet/Chamfer — Bugs & Gaps

### HIGH — Chamfer does not support Walls (fillet does)

**File:** `cad_app/src/app.rs:18641-18648`

The fillet dispatcher accepts `Geom::Wall`. The chamfer dispatcher only accepts `Geom::Line`. Wall+Wall chamfer falls through to the general solver, which rejects `Geom::Wall`. Inconsistent with fillet behavior.

### MEDIUM — Chamfer d1=0 AND d2=0 creates degenerate zero-length bridge

**File:** `cad_kernel/src/modify.rs:428-429`, `cad_app/src/app.rs:18663-18670`

When both chamfer distances are zero, `walk_from_corner(0)` returns the corner itself. A zero-length bridge line is pushed to the document. Fillet handles r=0 correctly by producing `arc: None`.

### LOW — `chamfer_lines` lacks collinear check (`fillet_lines` has one)

**File:** `cad_kernel/src/modify.rs:310-314, 395-435`

`fillet_lines` checks if the two rays are near-collinear and rejects with a clear error. `chamfer_lines` has no equivalent check, potentially producing tangent points far outside the visible line extents.

### LOW — First click in fillet/chamfer accepts invalid entity types

**File:** `cad_app/src/app.rs:28095-28098`

The first-click handler advances state for any entity type (Text, Spline, etc.). The error only surfaces on the second click. Should validate on the first click.

### LOW — No `status_msg` field exists

**File:** `cad_app/src/app.rs` — search for `status_msg` returns zero matches.

AGENTS.md Rule 10 mandates surfacing errors via `self.status_msg`, but this field does not exist anywhere in the codebase. All errors go to the history panel only.

---

## 5. Selection / Interaction — Design Issues

### MEDIUM — Closed shapes selectable by clicking fill interior

**File:** `cad_kernel/src/geom.rs` — various `distance_to_point` implementations

Circle, Ellipse, and Rectangle have interior-based `distance_to_point` (returns 0 for any point inside the shape). The click-hit-test in `app.rs:19786` uses `distance_to_point` for selection proximity. This means clicking anywhere inside a circle/ellipse/rectangle selects it as if you clicked its boundary.

**Note:** This was fixed in `auto_rasm` by changing `contains_point` to outline-only distance checks with `line_width.max(1.0) + 10.0` tolerance.

---

## 6. Partially Implemented Features

| Feature | Status | Impact |
|---|---|---|
| Spline trim/extend | Kernel returns explicit error ("knot insertion pending") | Known gap, not silent |
| Spline intersections | `intersect.rs` returns empty for all Spline pairs | Trim with spline cutter fails |
| Hatch as cutter | `intersect.rs` returns empty | Cannot trim with hatch boundary |
| Hatch DXF export | Silent no-op | Data loss |
| Spline DXF export | Silent no-op | Data loss |
| Dimension DXF export | Text-only, no geometry | Complete data loss |
| Block params persistence | Hardcoded empty on load | Parametric block state lost |
| Wall insulation persistence | Hardcoded false on load | Wall style setting lost |
| Per-object drawing undo | Not implemented | Cumulative undo only |
| Layer operation undo | Not implemented | Permanent operations |
| `status_msg` | Referenced in AGENTS.md, does not exist | Error visibility gap |

---

## 7. Architecture Issues

### AGENTS.md Rule 10 contradiction

The rule reads: *"Never silently swallow failures … surface it to the user via the status bar: `self.status_msg = Some(...)`"*. However, `self.status_msg` does not exist in the `CadApp` struct. All error surfacing goes to `self.history.push(...)` (the command transcript) or `self.set_prompt(...)`. Either the rule or the implementation needs updating.

### AGENTS.md Rule 4 — version branching in save format

The RSM **writer** always writes v7 (flat format, good). The RSM **reader** has `ver >= N` branches (lines 600-953) to support files from v1 through v6 that shipped to users. This is acceptable backward compatibility, not the "version branching" the rule warns against. The rule should clarify that reader-side compatibility for shipped formats is allowed.

---

## Priority Summary

| # | Severity | Area | Issue |
|---|----------|------|-------|
| 1 | **P0** | Undo | Drawing tools have no undo (Line, Rect, Circle, etc.) |
| 2 | **P0** | Save | DXF text/spline/hatch/dimension round-trip broken |
| 3 | **P1** | Undo | Layer operations have no undo |
| 4 | **P1** | Undo | Parametric solver clears redo history |
| 5 | **P1** | Fillet | Chamfer doesn't support Walls |
| 6 | **P1** | Trim | EllipseArc/Circle/Ellipse extend not supported |
| 7 | **P2** | Selection | Closed shapes selectable by clicking fill interior |
| 8 | **P2** | Chamfer | d1=d2=0 creates degenerate zero-length bridge |
| 9 | **P2** | Trim | Spline/Hatch silently fail as cutters |
| 10 | **P2** | Save | Block params, wall insulation not persisted |
| 11 | **P3** | Save | No RSM checksum |
| 12 | **P3** | General | `status_msg` referenced in AGENTS.md doesn't exist |
