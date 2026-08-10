# Kernel-mentor handoff prompt — 2026-07-28 (polyline every-vertex END snap + self-crossing / closed-ring TRIM)

Paste the block below into the **kernel/architecture mentor** session. It frames
this batch as **shipped / owner-verified work** and asks the mentor to reconcile
their authoritative docs to it and confirm the kernel touches — not to re-open the
designs.

Branch `windows-ui-session-2026-06-20`, pushed **`9dd0eda..a4f91de`** on
`HSI-Lighting/RUST-AutoRASM`. Kernel-crate touches this batch are **`cad_kernel`
only** (`snap.rs`, `trim.rs`, `geom.rs` tests); the large remainder of the range is
app-layer (`cad_app`) — command-granular undo, dokkandar sync (extension tracking,
through-offset), file-dialog browser, and the hatch/trim UX work — all covered by
`PROJECT_REVIEW.md` banners `2026-07-28 (b)…(g)`. **No kernel public-API signature
changed in this batch.**

---

You are the kernel/architecture mentor for RUST-AutoRASM. The coding-agent session
has **shipped and owner-verified** the batch below (branch
`windows-ui-session-2026-06-20`, pushed `9dd0eda..a4f91de`). Treat it as
**final/done, not a proposal** — your task is to reconcile your authoritative docs
to the shipped reality and confirm the kernel touches. **There is no API-signature
change this batch** — it is a behaviour refinement of the polyline snap + trim paths
introduced last batch, fully test-locked.

**Read first (coding-agent side, source of truth):**
- `coding agent md/PROJECT_REVIEW.md` — top banners `2026-07-28 (b)` (polyline trim
  + undo) through `(g)` (trim fence preview + drag-box).
- `coding agent md/KERNEL_EDITS.md` — the running behaviour-change log (undo grouping
  is #053; the snap/trim changes below are geometry-layer, not command-line).

`git diff --stat 9dd0eda..a4f91de` on the kernel crates:
```
 cad_kernel/src/geom.rs | 101 ++++    (self-crossing + closed-ring trim tests)
 cad_kernel/src/snap.rs |  38 ++      (polyline END = every vertex)
 cad_kernel/src/trim.rs | 140 ++++    (vertex-nodes + trim_polyline_whole_closed)
```
(The rest of the range — `cad_app/src/app.rs` +1374, `dbg_recorder.rs` +6 — is
app-layer only.)

---

## KERNEL touches — please confirm & log

### 1. `cad_kernel::snap` — polyline ENDpoint osnap now fires on EVERY vertex
Previously a polyline's END snap returned only the first/last vertex (the two
extreme ends). It now returns **every vertex**, open or closed:
```rust
Geom::Polyline(p) => {
    if p.vertices.is_empty() { Vec::new() }
    else { plain(p.vertices.iter().map(|v| v.pos).collect::<Vec<_>>()) }
}
```
Rationale: each vertex is the END of a segment, so AutoCAD's ENDpoint osnap lands on
all of them — and this is what makes a **polyline-in-progress snap to each
already-placed vertex during the ghost preview**, not only the start point (the
owner-reported gap that kicked this off). Behaviour change only, no signature change.
Test `open_polyline_end_snap_fires_on_a_middle_vertex` (cursor near the middle vertex
of a 3-vertex open polyline must snap). **Confirm this is the intended END-snap
contract for polylines.**

### 2. `cad_kernel::trim` — self-crossing polyline trims per-node; new closed-ring trimmer
Refines last batch's `trim_polyline_whole` so a click removes **only the sub-edge
between the two nearest NODES**, where **nodes = interior vertices AND every crossing**
(external cutters + self-intersections):
- **Open path** (`trim_polyline_whole`): interior vertices are now added to the
  global cut-param list (`for i in 1..nseg { cut_gp.push(i as f64); }`) alongside the
  collected crossings, so `surviving_segments` brackets the click at whichever node
  (vertex or crossing) is nearest — it never carries a neighbour arm across a plain
  vertex. Fixes the owner-reported "removed too much" on an over-crossed polyline
  (root cause: crossing-to-crossing spans jumped over vertices).
- **Closed path** — NEW `trim_polyline_whole_closed`: a straight, width-less **closed**
  polyline now trims as a ring. Ring params `0..nseg`; cut points = every vertex plus
  external-cutter crossings and self-intersections; adjacent shared-vertex pairs
  (`j==i+1` and the wrap pair `{0,n-1}`) are skipped as non-crossings. A click removes
  ONLY the clicked sub-arc and emits the **complementary arc `hi → (wrap) → lo` as one
  open polyline** — replacing the v1 "explode the closed polyline into independent
  Line/Arc segments" fallback. Bulge/width closed polylines still fall back to the v1
  explode (documented).
- Tests (`geom.rs`): `trim_self_crossing_arm_removes_only_the_clicked_arm_not_the_neighbour`
  and `trim_closed_polyline_removes_only_the_clicked_arc_keeps_the_rest_as_one`.

Owner chose per-node granularity via AskUserQuestion ("only the clicked arm"). No new
public types; `Geom::trim_at(cutters, pick, edge_mode)` signature is **unchanged** from
last batch. `trim_polyline_whole_closed` is module-private.

**Question for you:** the closed-ring trimmer only handles the straight/width-less
case and falls back to explode for bulge/width closed polylines. Is a unified
arc-aware ring trimmer (so a closed polyline with bulges also trims-not-explodes)
something you want scheduled, or is the explode fallback acceptable long-term for the
curved case?

---

**Test status:** `cargo test` green — `cad_kernel` 233+ (2 new trim + 1 new snap).
Release build clean (~2m15s).

**Nothing else touched the kernel/geometry/format this batch.** The remainder of
`9dd0eda..a4f91de` is app-layer (`cad_app`), documented in `PROJECT_REVIEW.md`:
- **(b)** command-granular main Undo — `finalize_cmd_undo_group` collapses a finished
  command's per-result snapshots so one `undo` reverts the whole previous command
  (KERNEL_EDITS **#053**, command-line exception — please note/accept).
- **(c)** dokkandar sync A/E/G — arc extension tracking (`TrackAnchor` enum), through-
  offset `distance_world_to_geom`, recorder `ui_scale`. App-layer OTRACK/measure only.
- **(d)** file-dialog system-browser (Places + columns). **(e)** trim-a-hatch (remove
  clicked sub-region via the pick-point tracer). **(f)** hatch acts as a trim cutting
  edge (boundary + pattern fill-lines; circle/arc-by-pattern-lines parked as a known
  limitation pending a curve-vs-region boolean). **(g)** trim target-phase fence
  preview + Window/Crossing drag-box.

Do not touch code or `coding agent md/`. When done, reflect the reconciled state in
your `kernel mentor MD/` files, confirm the two snap/trim contracts above, note the
undo-grouping entry, and flag anything you'd decide differently for the owner.
