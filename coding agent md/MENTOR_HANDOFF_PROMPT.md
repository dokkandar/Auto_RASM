# Kernel-mentor handoff prompt — 2026-07-27/28 (WALL solver overhaul + TRIM signature + DXF arc)

Paste the block below into the **kernel/architecture mentor** session. It frames
this batch as **shipped / owner-verified work** and asks the mentor to reconcile
their authoritative docs to it and to log/accept the kernel touches — not to
re-open the designs.

Branch `windows-ui-session-2026-06-20`, pushed **`c378c53..9dd0eda`** on
`HSI-Lighting/RUST-AutoRASM`. Kernel-crate touches only (`cad_wall`, `cad_kernel`,
`cad_io`); the rest of the range is app-layer (transform-command prompt polish,
title-bar, file-dialog) already covered by `PROJECT_REVIEW.md` banners
`2026-07-27 (a)…(e)`.

---

You are the kernel/architecture mentor for RUST-AutoRASM. The coding-agent session
has **shipped and owner-verified** the batch below (branch
`windows-ui-session-2026-06-20`, pushed `c378c53..9dd0eda`). Treat it as
**final/done, not a proposal** — your task is to reconcile your authoritative docs
to the shipped reality, confirm the kernel touches, and log the one API-signature
change, not to re-open the designs.

**Read first (coding-agent side, source of truth):**
- `coding agent md/PROJECT_REVIEW.md` — top banners `2026-07-27 (a)` (WALL) through
  `(e)` (STRETCH/TRIM/DXF/file-dialog).
- `coding agent md/KERNEL_EDITS.md` — the running behaviour-change log.

`git diff --stat c378c53..HEAD` on the kernel crates:
```
 cad_io/src/dxf.rs      |  36 ++-     (degenerate ARC fix + 1 test)
 cad_kernel/src/geom.rs |  73 ++-     (extended_for_edgemode + trim tests)
 cad_kernel/src/snap.rs |  15 +-      (wall END snap semantic)
 cad_kernel/src/trim.rs | 176 +++--   (edge_mode param + whole-curve polyline)
 cad_wall/src/lib.rs    | 544 +++++   (junction solver overhaul, 18 tests)
```

---

## KERNEL / IO touches — please confirm & log

### 1. `cad_wall` junction solver — OVERHAUL (biggest change, 544 lines, 18 tests)
The wall auto-join / trim-overlap engine was reworked end-to-end so joints clean
up like AutoCAD Architecture. No new public types; `Geom::Wall{start,end,thickness,
style,bulge}` unchanged. What changed inside `cad_wall::solve_faces` /
`solve_face_segments`:
- **L-corners via angular neighbours** — incident walls at a node are sorted by
  outgoing angle; `this.left_out` meets the CCW-neighbour's `right_out`. Gives a
  true miter at any angle.
- **Miter limit + convex-only bevel** — `MITER_LIMIT: f64 = 8.0` (was 3.0). A spike
  longer than `MITER_LIMIT · half-thickness` bevels; **only convex hairpins bevel**
  (concave side keeps the miter, which killed the earlier triangle-nick artefact).
- **T-junctions** — the opening is cut by the **stem's face-LINES crossing the host
  faces** (deterministic), not a quad-clip that grazed the near face. Contact test
  `tee_contact` uses band `T_BAND = 1.75 · half-thickness` so face-snapped stems
  still register.
- **Y / multi-wall nodes** — each pair mitres against its angular neighbour;
  X-crossings handled by `solve_face_segments`.
- **Compound cases** — a corner dropped mid-span on another wall butts the host
  near-face; a stem ending on a multi-wall crossing butts the *nearest* host.

**Question for you:** `cad_wall` is a kernel crate you own the architecture of —
is the "sort incident walls by outgoing angle, mitre against angular neighbour"
approach the one you want long-term, or do you want a half-edge / node-graph
structure before this grows further? It is fully test-locked (18 tests) either way.

### 2. `cad_kernel::snap` — wall END snap semantic changed
Wall END snap now returns the **two centerline endpoints** `[w.start, w.end]`,
not the four visible face-line corners it returned before:
```rust
Geom::Wall(w) => plain([w.start, w.end]),
```
Rationale: the face corners **drift as neighbours mitre** (unstable target), and
snapping to them left the two walls' centerlines non-coincident → the corner never
auto-cleaned. Snapping centerline-to-centerline is exactly what `solve_faces`
mitres on, so the join is automatic. **Confirm this is the intended snap contract
for walls** (it does mean the face corners are no longer snap targets).

### 3. `cad_kernel::trim` — **API SIGNATURE CHANGE (log this)** + whole-curve polyline
- **`Geom::trim_at` gained an `edge_mode: bool` parameter:**
  ```rust
  pub fn trim_at(&self, cutters: &[Geom], pick: Vec2, edge_mode: bool)
      -> Result<Vec<Geom>, &'static str>
  ```
  `edge_mode=false` (default) = trim at real intersections; `edge_mode=true` =
  cutters are lengthened to infinite lines via the new
  `Geom::extended_for_edgemode()` (implied-edge / "project" trim, AutoCAD's
  `EDGEMODE=1`). This is the **only kernel public-API signature change** in the
  batch — please **log it in `KERNEL_EDITS.md`** and confirm it's within the
  command-line exception (the app threads a per-command toggle down to it).
- **Open polyline now trims as ONE curve** (`trim_polyline_whole`): the whole
  polyline is parametrised globally (`gp = seg + t`); external cutter crossings
  **and self-intersections** (non-adjacent segment pairs) are collected, the click
  is bracketed by the module-level `surviving_segments`, and the surviving pieces
  are rebuilt. Fixes the old "deletes vertex-to-vertex instead of edge-to-edge"
  bug. Bulge/width/no-cutter polylines fall back to the per-segment path.
- New helpers are module-private except `extended_for_edgemode` (needs `pub` on
  `Geom`). Tests: `geom.rs` gained the corrected
  `trim_polyline_segment_drops_clicked_sub_segment`, plus
  `trim_polyline_middle_piece_between_two_cutters` and
  `trim_self_crossing_polyline_cuts_at_the_crossing_not_the_vertex`.

**Question for you:** `edge_mode` as a bare `bool` param vs. a `TrimOptions` struct
if more trim modifiers land (e.g. `project`, `mode`). Bool now; happy to migrate to
a struct on your call.

### 4. `cad_io::dxf` — degenerate ARC no longer imports as a spurious full circle
The block-import "extra circle" bug. An `ARC` with `start_angle == end_angle` was
wrapping to a 360° sweep. Now the **raw (un-wrapped) group-50/51 difference**
distinguishes the two cases:
```rust
let raw = ea - sa;
let sweep = raw.rem_euclid(TAU);
let sweep = if sweep < 1e-9 {
    if raw.abs() < 1e-6 { return None; }   // truly degenerate → drop the entity
    TAU                                     // genuine full circle → keep
} else { sweep };
```
Test `degenerate_arc_is_dropped_full_circle_arc_kept`. Additive/backward-compatible
reader fix — no format or schema change. **Confirm the `1e-6` raw tolerance is
acceptable** for your interop spec.

---

**Test status:** `cargo test` green — `cad_wall` 18, `cad_kernel` 227+, `cad_io` 39.
Release build clean (~2m13s).

**Nothing else touched the kernel/geometry/format.** The remainder of
`c378c53..9dd0eda` is app-layer: SCALE/MIRROR/STRETCH/TRIM live-prompt cleanup
(command-pill rule), MIRROR one-shot Copy toggle, TRIM fence-trim + no-hijack,
title-bar filename, and file-dialog DWG-open type + Desktop/Home shortcuts —
documented in `PROJECT_REVIEW.md` and (for UI design) the UI-mentor handoff.

Do not touch code or `coding agent md/`. When done, reflect the reconciled state in
your `kernel mentor MD/` files, log the `trim_at` signature change (and the two
snap/DXF confirmations), and note anything you'd decide differently for the owner.
