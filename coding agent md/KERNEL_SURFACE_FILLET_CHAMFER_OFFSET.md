# KERNEL geometry — Fillet · Chamfer · Offset (as-built handoff)

> **Living as-built doc for the KERNEL/ARCH mentor.** These are **real
> `cad_kernel` geometry changes** shipped this branch that were logged in
> `KERNEL_EDITS` (#055 fillet, #056 chamfer, #057/#058 offset, #060 spline
> offset) but never packaged into a kernel-mentor handoff — surfaced by the
> "is-everything-handed-off" audit. Reconcile your kernel/geometry notes to this;
> the command-line/UI prompt side is app-layer (see the KERNEL_EDITS entries).
> Commits: fillet/chamfer `2bb27e0..e03a7b1` (13), offset `c59f33b`.

---

## 1. Fillet / Chamfer corner selection — `cad_kernel/src/fillet.rs`
A 13-commit consolidation (net **−195 lines** — the old branchy corner logic
collapsed into one rule). Public API unchanged (`fillet_geoms`, `chamfer_geoms`,
`fillet_polyline_corner`/`_all`, `chamfer_polyline_corner`/`_all`); the internals
that changed are `solve_fillet`, `arc_keep`, `walk_from_corner`.

**The rule (now consistent fillet ↔ chamfer):**
- **A LINE pick decides the corner.** A line spans BOTH candidate corners, so its
  pick point is the reliable side signal — the corner nearest the line's pick wins
  (shared helper; `solve_fillet` weights by the segment pick, `chamfer_geoms`
  mirrors it). Was: ambiguous / far-side landings.
- **An ARC's own pick decides which END grows.** `arc_keep(center,r,a0,sweep,tp,
  pick)` keeps the arc side under the pick and **extends the NEAR end the short
  way** (not the long way around). Line-sets-corner + arc-pick-sets-end compose
  (`fillet_line_sets_corner_arc_pick_sets_which_end_grows`).
- **Arc extent respected** — a short arc fillets **where it is**; the tangent lands
  on the arc's actual extent (`walk_from_corner` for chamfer does NOT extend an arc,
  so a line-pick corner off the arc's extent still can't be chamfered — a known
  fillet↔chamfer asymmetry, flagged).
- **Degenerate guards:** reject an arc-coincident/degenerate fillet; `radius ==
  arc radius` must not return the arc itself; a pick-distance selector picks the
  nearer solution.

**Tests (10 in fillet.rs):** `fillet_line_arc_lands_on_the_clicked_side_not_the_
far_side`, `chamfer_line_pick_decides_the_corner`, `fillet_arc_extends_the_near_
end_not_the_long_way`, `fillet_arc_hover_side_decides_the_corner`, `fillet_line_
sets_corner_arc_pick_sets_which_end_grows`, `fillet_short_arc_tangent_lands_on_
the_arc_extent`, `fillet_radius_equal_to_arc_radius_does_not_return_the_arc_
itself`, `fillet_line_inside_arc_circle_stays_on_clicked_side`, + 2 base.

## 2. Offset — self-crossing rejection + spline offset — `cad_kernel/src/modify.rs`
`c59f33b` (KERNEL_EDITS #060, pairs #057/#058):
- **Self-crossing / collapsed CLOSED offset rejected.** `offset_polyline` now
  checks the result's non-adjacent segments with **`segs_cross(a0,a1,b0,b1)`** (a
  *proper* interior crossing — shared/touching endpoints and collinear overlaps do
  NOT count) and returns **`Err("edges cross — reduce the offset value")`** instead
  of emitting a tangled polygon (owner: over-offsetting a closed shape inverted it).
- **Spline offset implemented** (was `Err("… not implemented")`). The true parallel
  of a NURBS isn't a NURBS, so — mirroring the ellipse path —
  **`offset_spline_samples(sp,dist,side)`** tessellates (96–512 samples by span),
  shifts each sample along its **finite-difference normal** (sign from the first
  sample via `side`), and returns a smooth **open Polyline**. A refit back to a
  Spline is a future refinement. Test:
  `offset_spline_returns_a_parallel_polyline` (every vertex ~`dist` from the source).

## 3. ★ Questions for the kernel mentor
1. **Chamfer-doesn't-extend-arc asymmetry** (§1) — intentional, or should
   `walk_from_corner` extend like fillet's `arc_keep`?
2. **Spline offset returns a Polyline, not a refit Spline** (§2) — accept as the
   contract, or is a NURBS refit wanted?
3. **`segs_cross` self-crossing guard** is on CLOSED polyline offsets only — extend
   it to open polylines / other geoms, or leave open offsets permissive?

## 4. Status
Shipped + owner-verified + PUSHED. `cargo test -p cad_kernel` green (fillet/chamfer
+ offset suites incl. the 11 tests above). No public-API signature changed.
