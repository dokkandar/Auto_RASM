# CODING INSTRUCTION PATH — RUST-AutoRASM

**One ordered implementation plan** merging the kernel-mentor review
(`KERNEL_REVIEW_FINDINGS.md`) and the second agent's two reports
(`farzad/RUST-AutoRASM_Bugs_Report.md`, `_Performance_Report.md`), reconciled and
de-duplicated. Work top-to-bottom: phases are ordered by dependency, items within
a phase by severity.

**Date:** 2026-07-14 · **Author:** kernel/command-engine/architecture mentor
(review-only — these are instructions, not code).

---

## How to use this document

1. **Re-anchor by symbol, not line.** `app.rs` line numbers from both reviews
   drift (the source is ~34,800 lines and the two reviewers used different
   checkouts). Every item names a **function/field** — find that, don't trust the
   line. `cad_kernel` / `cad_io` line numbers are reliable.
2. **Log command-line / tool-state edits in `KERNEL_EDITS.md`.** Items marked
   **[LOG]** touch the parser / `run_command` / tool-state and fall under the
   standing command-line exception — log each one (what/why/where/risk/verify).
3. **Do the Phase 0 foundations first.** Four items unblock and de-risk most of
   the rest; skipping them means patching symptoms.
4. **Honor the caching caveat (Phase 3).** Performance caching and render
   correctness are coupled — read the Phase 3 preamble before touching either.
5. **Verify, don't assume.** Each item has a concrete check. Where an item says
   **[VERIFY & CLOSE]**, the current tree may already be correct — confirm before
   coding.
6. Source tags: **[M-xx]** = mentor finding (see `KERNEL_REVIEW_FINDINGS.md`),
   **[F-Bugs §n]** / **[F-Perf #n]** = farzad. Full traceability table at the end.

---

## PHASE 0 — Foundations (do first; everything depends on these)

These four create the primitives the later fixes reuse. Building them once
prevents the same class of bug from recurring.

### WP0.1 — Single-source "cancel all command state" [LOG]
- **Source:** [M-C1], [M-C2], KERNEL_EDITS supersede thread (#001–#004, #010).
- **Where:** `app.rs` — `supersede_active_command`, the global Esc handler, and
  the menu dispatch path (menus call `run_command` directly, bypassing
  `execute()`).
- **Problem:** `supersede_active_command`'s hand-maintained field list has drifted
  out of sync with the full set of command-owning `*_state` fields, and menus
  don't route through the supersede at all.
- **Instruction:** derive one canonical list of "command-owning state" (audit the
  `*_state` field inventory on `CadApp`). Build a single `cancel_all_command_state()`
  used by **Esc, `supersede_active_command`, AND menu dispatch**. Make "is any
  command active?" derive from the same inventory so it can't drift again.
- **Verify:** a regression test matrix — for each command, start it, fire a
  superseding command (typed, rail, **and menu**), assert the app returns to idle
  and no stale `*_state` remains. This test would have caught C1/C2.
- **Unblocks:** WP1.1, WP1.2, the #010 menu-bypass gap.

### WP0.2 — Scale-aware tolerance helper in `cad_kernel`
- **Source:** [M-G1], [M-G2], [M-G4], [M-G8].
- **Where:** new helper in `cad_kernel` (near `math.rs`); consumers in `math.rs`,
  `intersect.rs`, `fillet.rs`, `construct.rs`.
- **Problem:** the kernel compares residuals/denominators against **absolute**
  epsilons (`1e-6`, `1e-9`, `1e-12`) that don't scale with coordinate or radius,
  so real intersections/fillets silently fail at large scale. `intersect_line_circle`
  already shows the correct pattern (`tol = 1e-6 * r.max(1.0)`).
- **Instruction:** add a relative-tolerance convention (e.g. tolerance derived
  from a caller-supplied characteristic magnitude, or normalize the residual
  before comparison). Do **not** patch each site with its own magic number —
  route them through the helper.
- **Verify:** unit tests at 1×, 1e3×, 1e6× coordinate scale for circle∩ellipse,
  ellipse∩ellipse, circle∩circle tangency, and large-radius fillet — each must
  return the geometrically-correct hit count.
- **Unblocks:** WP2.1 (the kernel tolerance sweep).

### WP0.3 — Async epoch/generation guard on backgrounded ops
- **Source:** [M-A1], [M-A2], [M-A3], [M-GP9]; Background_Ops_Pattern I-3.
- **Where:** `app.rs` — `spawn_hatch_worker(_scoped)`, `poll_hatch_worker`,
  `HatchWorker`, `HatchWorkerResult`; Esc handler.
- **Problem:** `poll_hatch_worker` applies whatever `Success` is in the channel
  with no check that the spawning session is still current, so a superseded /
  post-Esc result is materialized into the live doc (violates "cancel = drop the
  result").
- **Instruction:** stamp each spawn with a monotonic **generation id** (+ command
  id + active-layer + pick-armed snapshot); store it on `HatchWorker` and in the
  result envelope. In `poll_hatch_worker`, **discard any result whose generation ≠
  the current expected generation** (log only). Have the Esc handler set
  `self.hatch_worker = None` so an undrained result can't apply. Wrap the worker
  body in `catch_unwind` and send an explicit `Failure`/`Panicked` variant; treat
  `Disconnected`/panic as a hard failure that runs the cheap-path fallback (not
  "likely cancelled").
- **Verify:** start a heavy pick-point trace, then (a) press Esc before it drains,
  (b) switch active layer mid-trace — in both cases the completed result must be
  dropped, doc unchanged. Force a worker panic → cheap-path fallback runs, message
  says "failed", not "cancelled".
- **Unblocks:** WP1.3; also the correct home for the GP9 hatch-invalidation audit.

### WP0.4 — Establish the error-surface channel (`status_msg`)
- **Source:** [M-Rule10], [F-Bugs §4/§7] (`status_msg` has **0 occurrences**).
- **Where:** `CadApp` struct + the status bar; AGENTS.md Rule 10.
- **Problem:** AGENTS Rule 10 mandates surfacing failures via `self.status_msg`,
  but that field **does not exist** — errors only reach `history`/`set_prompt`.
- **Instruction:** either add a real `status_msg` field + status-bar render, OR
  formally adopt `history`/`set_prompt` as the channel and rewrite Rule 10 to name
  it. Pick one and make it the single "surface a failure" path.
- **Verify:** a deliberately-failed op (e.g. fillet with wrong selection) shows a
  user-visible message through the chosen channel.
- **Unblocks:** WP2.7 and every "never silently swallow" item (P6, A3).

---

## PHASE 1 — P0: crashes, data loss, command hijack

### WP1.1 — Fix command hijack: add `block_def_state` + `insert_state` to supersede [LOG]
- **Source:** [M-C1], [M-C2].
- **Where:** `app.rs` — `supersede_active_command` active-guard + reset (via WP0.1).
- **Problem:** the guard omits `block_def_state` and `insert_state`, so starting a
  new command mid-BLOCK (`WaitingForBase`) or mid-INSERT (`WaitingForPoint`) lets
  the next canvas click create a block / place an insert instead of running the
  new command.
- **Instruction:** include both states in the WP0.1 canonical inventory (guard +
  reset). Esc and the snap guard already treat them as active — align supersede.
- **Verify:** `block x` → Enter → type `line` → click ⇒ a LINE starts, no block.
  Same for `insert x` → `line` → click.
- **Depends on:** WP0.1.

### WP1.2 — Route menu dispatch through supersede (menu-bypass gap) [LOG]
- **Source:** [M-KERNEL_EDITS #010].
- **Where:** `app.rs` — menu command dispatch (calls `run_command` directly).
- **Problem:** rails/palette cancel the active command (via `execute()`), but
  menus don't, so a Draw-menu ▸ Arc while PLINE is active switches PLINE's sub-mode
  instead of starting ARC.
- **Instruction:** call the WP0.1 `cancel_all_command_state()` at the top of the
  menu path (or route menus through `execute`).
- **Verify:** PLINE active → Draw-menu ▸ Arc ⇒ PLINE cancelled, ARC starts.
- **Depends on:** WP0.1.

### WP1.3 — Async: drop superseded/post-Esc results
- **Source:** [M-A1], [M-A2], [M-A3].
- **Instruction & verify:** delivered by WP0.3 (this is the same fix; listed here
  so it appears in the P0 severity bucket).
- **Depends on:** WP0.3.

### WP1.4 — Panic: bounds-check snap candidate indices
- **Source:** [M-P2].
- **Where:** `cad_kernel/snap.rs` — `find_all_snaps` (both the INT loop and the
  main loop); `spatial.rs` `query_bbox`.
- **Problem:** candidate indices from a stale/oversized grid can exceed
  `dobjects.len()` → `&dobjects[idx]` panics when a delete shrank the doc before
  `ensure_index()` reran.
- **Instruction:** filter candidate indices `< dobjects.len()` before indexing
  (cheap fix); better, make the grid/doc coupling non-optional so a stale grid
  can't be passed.
- **Verify:** build grid from N, delete the last few, call `find_snap` before
  rebuild with a fast-path query ⇒ no panic.

### WP1.5 — Panic: guard the arc-split clamp
- **Source:** [M-G3].
- **Where:** `cad_kernel/trim.rs:601, 614` (`split_at`).
- **Problem:** `f64::clamp(EPS, sweep - EPS)` panics (`min > max`) when
  `sweep < 2·EPS` — a valid-radius, near-zero-sweep arc.
- **Instruction:** guard sweep against a minimum and return
  `Err("split: arc too small to split")` before clamping. Leave the correctly-
  ordered `trim_at` clamps (:264, :288) alone.
- **Verify:** `Arc{radius:5.0, sweep_angle:1e-10}.split_at(pick)` ⇒ `Err`, no panic.

### WP1.6 — Silent corruption: negate polyline mirror bulges
- **Source:** [M-P1].
- **Where:** `cad_kernel/geom.rs:801-807` — `Geom::Polyline` mirror arm.
- **Problem:** vertex positions reflect but `bulge` is copied unchanged;
  reflection reverses arc winding, so bulges must negate. The sibling `Wall` arm
  (`:821`) already does `bulge: -w.bulge`.
- **Instruction:** negate the mapped bulge (`bulge: -v.bulge`) in the Polyline arm.
- **Verify:** mirror a polyline with a bulged segment ⇒ the arc curves the mirror-
  image way.

### WP1.7 — GPU: fallible init + auto-fallback to CPU (stop the crash)
- **Source:** [M-GP4].
- **Where:** `gpu.rs` — `ensure_init`, `compile` (currently `unwrap`/`panic!`);
  `app.rs` GPU `PaintCallback` (`renderer.lock().unwrap()`).
- **Problem:** `#version 330 core` shaders `panic!` inside the GL-thread callback
  on a GLES/ANGLE or GL<3.3 context (common on Windows), and one panic poisons the
  mutex so every later frame dies too. No revert to CPU.
- **Instruction:** make `ensure_init`/`compile` return `Result` (log, set a "GPU
  unavailable" flag); on failure auto-revert `render_mode` to CPU + status notice.
  Add a GLES-compatible shader variant / version preamble. Replace
  `lock().unwrap()` with `lock().unwrap_or_else(|e| e.into_inner())`.
- **Verify:** force a GLES2/ANGLE context, switch to GPU ⇒ falls back to CPU with
  a notice, no crash.

### WP1.8 — DXF: stop silent data loss (readers + writers)
- **Source:** [F-Bugs §1] (verified accurate; cad_io lines match the tree).
- **Where:** `cad_io/dxf.rs` — reader entity match (~:383-474, has ARC/ELLIPSE/
  LWPOLYLINE/INSERT only); writer arms `Geom::Hatch(_) => {}` (:704),
  `Geom::Spline(_) => {}` (:708), Dimension text-only (:745-752), BlockRef
  explode (:766-784).
- **Problem:** DXF **reader has no TEXT / SPLINE / HATCH / DIMENSION handler**, and
  the **writer** drops Spline/Hatch (empty arms), writes dimensions as text-only,
  and explodes BlockRefs — round-trip data loss, including for files this app
  wrote itself.
- **Instruction:** add reader handlers for TEXT (and SPLINE/HATCH/DIMENSION as
  their writers gain geometry); implement writer output for Spline and Hatch;
  write dimension line/extension geometry, not just the label; preserve BlockRef
  as INSERT (don't explode). Surface any unsupported-entity skip through the
  WP0.4 channel — never a silent `{}`.
- **Verify:** round-trip a drawing containing text, a spline, a hatch, a
  dimension, and a block through DXF export→import ⇒ all survive.

### WP1.9 — Undo: snapshot on drawing-tool commits
- **Source:** [F-Bugs §2] (verified: `line_close_chain`/`spline_close` call
  `add_dobject` with no `snapshot_doc`).
- **Where:** `app.rs` — every draw commit path (`add_dobject` call sites for Line,
  Rectangle, Wall, Point, Circle, Ellipse, EllipseArc, Arc, Text, Dimension).
- **Problem:** drawing tools mutate the doc without `snapshot_doc()`, so a single
  Ctrl+Z reverts many objects back to some earlier unrelated snapshot — there is
  no per-object drawing undo.
- **Instruction:** ensure each drawing commit takes an undo snapshot (either make
  `add_dobject` snapshot, or snapshot at each commit site). Confirm this satisfies
  AGENTS Rule 9 (undo for every op). Watch interaction with the hatch
  snapshot-promotion path (KERNEL_EDITS #021) so you don't double-snapshot.
- **Verify:** draw 3 lines, Ctrl+Z three times ⇒ they disappear one at a time.

---

## PHASE 2 — P1: correctness, robustness, feature gaps

### WP2.1 — Kernel relative-tolerance sweep
- **Source:** [M-G1], [M-G2], [M-G4], [M-G8].
- **Where:** `math.rs:84` (Newton residual `1e-6`), `intersect.rs:236/239/249`
  (circle-circle tangent), `fillet.rs:218-219/145/154/164/178` (accept-tol +
  un-normalized dirs into `line_line`), `intersect.rs:168` /
  `construct.rs:89` (line-line & 3-pt predicates).
- **Instruction:** route each through the WP0.2 helper: normalize the Newton
  residual (callers pass squared-distance, which scales with coordinate²); make
  the circle-circle far/inside/tangent gates radius-relative; scale the fillet
  accept-tolerances by `r` and normalize direction vectors before the `line_line`
  denom test; make the line-line and 3-point-arc predicates compare
  cross/sine against a length-relative tolerance.
- **Verify:** WP0.2's scale tests, extended to fillet-at-large-radius and
  ellipse-trim at 1e6 coordinates.
- **Depends on:** WP0.2.

### WP2.2 — Undo coverage: layer ops + parametric redo-clear + offset internal-undo [partly LOG]
- **Source:** [F-Bugs §2].
- **Where:** `app.rs` — layer add/delete/rename + visibility/freeze/lock toggles;
  the parametric solve path (`snapshot_doc` → `redo_stack.clear()`); Offset `u`
  sub-command.
- **Problem:** layer ops have no undo; every parametric solve unconditionally
  clears redo history; the Offset `u` pops `undo_stack` without pushing
  `redo_stack` (redo impossible) and doesn't clear selection.
- **Instruction:** snapshot before layer mutations; make the parametric solve
  preserve redo on success (only clear on an actual new branch); make Offset `u`
  push to `redo_stack` and clear selection. *(Offset `u` is command-line
  behaviour → **[LOG]**.)*
- **Verify:** rename a layer → Ctrl+Z restores it; solve twice → redo still
  available; Offset `u` → Ctrl+Y redoes.

### WP2.3 — Mirror/scale winding for curved entities
- **Source:** [M-P4], [M-P5].
- **Where:** `geom.rs` — `EllipseArc` mirror arm (:790-797); `scaled` (:674-699).
- **Problem:** EllipseArc mirror leaves `start_param`/`sweep_param` unchanged while
  `major.perp()` (CCW) flips sign under reflection → wrong side swept. Negative
  scale is a point-reflection but Arc/EllipseArc keep start angle/param → arc on
  the wrong side.
- **Instruction:** mirror the EllipseArc like the `Arc` arm (reconstruct
  `start_param` from reflected endpoints and/or negate `sweep_param`); for negative
  scale, rotate arc start angles by π (or forbid negative uniform scale). Audit
  **every** `Geom` arm of `mirrored`/`scaled` for winding while here.
- **Verify:** mirror a quarter elliptical arc across a non-axis-aligned line ⇒ it
  occupies the mirror-image quadrant.

### WP2.4 — Scale: reject zero/near-zero factor [LOG]
- **Source:** [M-P5], [F-Bugs §4] (degenerate-entity class).
- **Where:** the Scale command boundary in `app.rs` (`factor = target/ref`).
- **Problem:** a coincident reference click gives `0`/`NaN`/`inf`; `scaled(0)`
  collapses entities to the pivot and injects zero-radius degenerates.
- **Instruction:** reject `|factor| < EPS` at the command boundary with a surfaced
  error (via WP0.4), before calling `scaled`.
- **Verify:** Scale with coincident reference points ⇒ error, no degenerate
  entities in the doc. *(Command-line behaviour → **[LOG]**.)*
- **Depends on:** WP0.4.

### WP2.5 — Chamfer parity + degeneracy
- **Source:** [F-Bugs §4].
- **Where:** `app.rs` chamfer dispatcher (~:18641, Line-only vs fillet's
  Wall-aware); `modify.rs:428-429` (d1=d2=0 zero-length bridge);
  `modify.rs:395-435` (`chamfer_lines`, no collinear check).
- **Instruction:** accept `Geom::Wall` in the chamfer dispatcher (match fillet);
  when both chamfer distances are 0, produce no bridge (mirror fillet's `r=0 →
  arc:None`); add a near-collinear rejection to `chamfer_lines` like `fillet_lines`
  has. Validate entity type on the **first** click, not the second.
- **Verify:** Wall+Wall chamfer works; d1=d2=0 leaves a clean corner; collinear
  input errors cleanly.

### WP2.6 — Trim/Extend feature gaps
- **Source:** [F-Bugs §3], adjacent to [M-G3].
- **Where:** `cad_kernel/trim.rs:576` (`extend_to` arms: Line/Arc/Wall/Polyline
  only), `:528-563` (arc extend end-choice), `:458-491` (polyline interior);
  `intersect.rs:55/60-61` (Spline/Hatch return empty).
- **Instruction:** add `extend_to` arms for EllipseArc / Circle / Ellipse (or a
  clean "not extendable" error where geometrically undefined); fix arc-extend
  end-choice to use nearest-*endpoint-along-curve* rather than raw click distance;
  allow interior-segment polyline extend; implement Spline and Hatch intersection
  so they work as cutters (or surface an explicit "spline cutter unsupported"
  instead of the misleading "no intersection"). Coordinate with WP1.5 (same file).
- **Verify:** extend an EllipseArc to a boundary; trim with a spline/hatch cutter
  succeeds or errors honestly.

### WP2.7 — Never silently swallow failures
- **Source:** [M-P6], [M-A3], [F-Bugs §4], AGENTS Rule 10.
- **Where:** `parser.rs:363-364` (hatch scale/angle default on parse failure);
  async worker `Disconnected` arm (from WP0.3); any op that `eprintln!`s or `{}`s
  a failure.
- **Instruction:** parser returns `Err` on a present-but-unparseable hatch
  scale/angle token (mirror the `.map_err` pattern) instead of defaulting; every
  swallowed failure surfaces through the WP0.4 channel.
- **Verify:** `hatch ANSI31 2x 30` ⇒ error, not a silent scale=1.0.
- **Depends on:** WP0.4.

### WP2.8 — Selection: outline-only hit-test for closed shapes
- **Source:** [F-Bugs §5].
- **Where:** `cad_kernel/geom.rs` `distance_to_point` for Circle/Ellipse/Rect;
  click hit-test in `app.rs` (~:19786).
- **Problem:** interior-based `distance_to_point` returns 0 anywhere inside, so
  clicking the fill selects the shape as if on its boundary.
- **Instruction:** use outline-only distance for selection proximity, with a
  `line_width.max(1.0) + tolerance` band (the `auto_rasm` fix). Keep fill-interior
  hit only where intended (e.g. hatch pick).
- **Verify:** clicking inside an unfilled circle does not select it; clicking its
  ring does.

### WP2.9 — RSM: persist dropped fields
- **Source:** [F-Bugs §1].
- **Where:** `cad_io/rsm.rs:234` (`WallStyle.insulation`), `:119-131`
  (`Block.params`), `:751` (`Block.cut_edges`).
- **Instruction:** serialize and load these three fields (currently hardcoded
  defaults on load). Follow AGENTS Rule 4 — single flat writer format; reader
  back-compat for shipped versions is fine.
- **Verify:** set wall insulation + a parametric block, save, reload ⇒ preserved.

---

## PHASE 3 — Performance (READ THIS PREAMBLE FIRST)

> **The caching caveat.** farzad's perf report is largely "port `auto_rasm`'s
> per-layer instance caching and dirty-gated rendering into RUST-AutoRASM." Those
> are real wins — but **caching is exactly what reintroduces stale-render bugs.**
> The one cache that exists today (the hatch cache) is already a correctness
> liability: over-invalidated on selection ([M-GP1]) and under-invalidated on
> `index_dirty`-only edits ([M-GP9]). **Therefore: do not add render/instance
> caching without a correct, geometry-vs-selection dirty-tracking design.** WP3.1
> below is the shared prerequisite; every other Phase-3 item depends on it. Adding
> caching first and invalidation later will trade a perf problem for a correctness
> problem.

### WP3.1 — Correct dirty-tracking model (prerequisite for all caching)
- **Source:** [M-GP1], [M-GP9], [F-Perf #1], [F-Perf #2].
- **Where:** `app.rs` — `gpu_dirty`/`index_dirty` producers; hatch-cache clear
  (`if take(gpu_dirty) { hatch_cache.clear() }`); the top-of-`update`
  `ctx.request_repaint()` (~:25003, unconditional).
- **Instruction:** define distinct dirty signals — **geometry-changed**,
  **selection/highlight-changed**, **camera-changed** — and stop conflating them.
  Only geometry changes clear the hatch cache (fixes GP1's selection thrash); audit
  every op that alters a hatch or its boundary to raise the geometry signal (fixes
  GP9). Gate the geometry-rebuild loop and `request_repaint` on "something actually
  changed" (fixes the unconditional repaint), keeping repaint alive while a hatch
  worker is building.
- **Verify:** box-select/deselect repeatedly on a dense-hatch drawing ⇒ no hatch
  re-generation, no stutter; idle with nothing changing ⇒ no per-frame GPU
  re-upload; edit a hatch boundary ⇒ fill updates.
- **Note:** farzad Perf #2 cited line 24866 — that's a colour literal; the real
  unconditional repaint is at ~:25003.

### WP3.2 — Instance buffer caching (per-pipeline, then per-layer)
- **Source:** [F-Perf #1], [F-Perf #10].
- **Where:** `gpu.rs:517-583` (`glBufferData` every frame), `app.rs` instance-
  build loop (~:28912-29169).
- **Instruction:** cache instance data keyed by pipeline (then by
  `(pipeline, layer)`); on stable frames skip the build loop entirely; use
  `glBufferSubData` for partial updates. **Gate all of this on the WP3.1 geometry
  signal** so a stale cache can never render. Reference: `auto_rasm/wgpu_state.rs`
  (`cached_counts`, `needs_instance_update`, `dirty_shape_ids`).
- **Verify:** idle frame issues zero `glBufferData`; toggling one layer rebuilds
  only that layer.
- **Depends on:** WP3.1.

### WP3.3 — Kill O(N)-over-all-shapes in the render/pick hot paths
- **Source:** [F-Perf #3], [F-Perf #6], [F-Perf #8].
- **Where:** `app.rs` — `paint_line_corner_fills` (iterates all
  `self.doc.dobjects` every CPU frame); trim/extend pick (~:29403, O(N) linear
  scan); the redundant per-shape bbox re-check after the spatial query (~:28935).
- **Instruction:** pass the already-computed spatial-index candidate slice into
  `paint_line_corner_fills` and the trim/extend pick instead of scanning the whole
  doc; drop the per-shape bbox re-test (trust `query_bbox`), keeping only the
  visibility check.
- **Verify:** at 1M shapes, CPU-mode corner-fill and trim-pick cost scales with
  viewport candidates, not total N.

### WP3.4 — Snap caching + verify-and-close Perf #5
- **Source:** [F-Perf #4], [F-Perf #5 → VERIFY & CLOSE].
- **Where:** `cad_kernel/snap.rs:210-330`.
- **Instruction:** memoize `find_all_snaps` results keyed by `(cursor, zoom)` and
  return cached when the cursor moved < ~2px and `index_dirty` is false.
- **[VERIFY & CLOSE]:** farzad Perf #5 (PER/TAN 20× inflates INT for all kinds) is
  **already fixed** — `snap.rs:227-240` computes the radius inside the per-kind
  loop, so INT uses 1× and only PER/TAN use 20×. Confirm and close; do not change
  it. (This is why AGENTS Rule 16 holds.)
- **Verify:** hovering a static scene issues no repeated spatial queries; INT snap
  candidate count is unchanged when PER/TAN toggles.

### WP3.5 — Per-object color pre-resolution + minor idle waste
- **Source:** [F-Perf #7], [F-Perf #9], [F-Perf #11].
- **Where:** `cad_kernel/color.rs:97-118` (`resolve_color` per shape per frame);
  `app.rs:28601` (80ms pulse repaint); `spatial.rs:193-199` (view-independent
  entities appended to every query).
- **Instruction:** resolve layer colors once on `layers_changed`/`layout_changed`
  and cache on the shape (AGENTS Rule 18); drop or lengthen the idle pulse repaint
  when nothing is selected/animating; only append view-independent entities
  (hatch/blockref) to a query when it covers a meaningful viewport fraction, or
  give them real bboxes at build time.
- **Verify:** idle frames don't re-resolve colors; a tiny-region query doesn't drag
  in all hatches.

### WP3.6 — GPU↔CPU render parity (the Rule 2 "parity contract")
- **Source:** [M-GP2], [M-GP3], [M-GP5], [M-GP7], [M-GP6], [M-GP8].
- **Where:** `gpu.rs` circle/arc/ellipse instances + fragment shaders; `app.rs`
  GPU emit loop + `PaintCallback` ordering.
- **Instruction:** add per-instance half-width to circle/arc/ellipse and honor
  lineweight in their shaders (GP2); add corner-fill triangles / mitered strips for
  wide connected lines (GP3); replace the hardcoded-canvas-color hatch-hole
  over-draw with real even-odd/stencil or triangulate-with-holes, and stop
  hardcoding `rgb(18,22,28)` (GP5); dash the wall centerline on GPU (GP7);
  interleave fallback callbacks to preserve z-order (GP6); use an epsilon-below-TAU
  full-circle test (GP8).
- **Verify:** toggle CPU↔GPU on a scene with heavy-lineweight circles, thick line
  corners, a hatch-with-island over a fill, and a dashed wall ⇒ visually identical.

---

## PHASE 4 — P2: edge cases, hygiene, lower-impact

Batch these after the above; each is small and independent.

- **WP4.1 Geometry edge cases** [M-G5..G9]: `arc_chord_length` reject `f(lo)<=0`
  (construct.rs:200); concentric-arc join wrap across 0° via `circular_union`
  gap-rotation (join.rs:265-302); tighten `newton_roots_periodic` dedup + seeds
  (math.rs:86-90); `Ellipse::nearest_param` multi-seed (geom.rs:1365-1387).
- **WP4.2 Async lifecycle** [M-A4..A9]: retain+join the worker `JoinHandle`;
  `Release`/`Acquire` on `op_cancel`; give the hatch worker its own cancel Arc;
  reset the cancel flag per cancellable op; cap `DbgRecorder.snapshots` with a ring
  + size/time gate (it currently clones the whole `Document` on the UI thread,
  unbounded); fix event-eviction index desync.
- **WP4.3 Parser/misc** [M-P6 done in WP2.7], [M-P7] text quote-stripping
  (parser.rs:475-479); [M-C3] replace `partial_cmp().unwrap()` with
  `unwrap_or(Equal)`/`total_cmp` (app.rs convex_hull + bbox sorts).
- **WP4.4 DXF property gaps + RSM hardening** [F-Bugs §1]: emit TrueColor(420)/
  lineweight(370)/ltscale(48) in DXF; independent visible/frozen on import; add an
  RSM checksum; bounds-check layer/linetype xref indices on load.
- **WP4.5 Doc-hygiene: transient hatch boundaries** [M-KERNEL_EDITS #021/#022/#024]:
  stop persisting synthetic trace-boundary polylines into `self.doc` (or GC them on
  cancel/commit) instead of relying on invisibility — they accumulate and bloat
  saves.

---

## PHASE 6 — dokkandar fork sync (3 changes) — see `DOKKANDAR_MERGE_SPEC.md`

> **STATUS 2026-07-15 — IMPLEMENTED (commits `126a4af` → `452131d` → `ade57a0`,
> local, not pushed) + MENTOR-REVIEWED.** Merge clean (0 conflicts), grep-gate == 6,
> release build 0 errors, 187 kernel tests pass. Kernel-scope spot-checks done:
> `Document::push` is a correct pure-append; `stamp_fresh_style` keeps the
> full-default guard so an explicitly-styled hatch/copy is not clobbered; the
> derived paths (join/offset/…) inherit source style so removing push's active-layer
> inherit is AutoCAD-correct, not a regression; **WP2.3 ellipse-arc mirror math
> verified correct** (reflection anti-commutes with perp ⇒ negate both start+sweep);
> WP1.6 polyline bulge matches the Wall arm. **Remaining: owner runtime checklist
> (`DOKKANDAR_MERGE_SPEC.md` §6) — GUI-driven, cannot be verified statically.**

Three changes live only on `dokkandar/Auto_RASM`; verified **absent** from our
tree. Full wiring + the SAFE merge procedure (never resolve `app.rs` wholesale) is
in **`DOKKANDAR_MERGE_SPEC.md`**. Severity is high enough that WP6.1/WP6.2 should
run alongside Phase 1, not after Phase 4.

- **WP6.1 — §5 current-specs stamp fix** [KERNEL, my scope]: `Document::push`
  stamps current color/linetype/lineweight (+active layer) onto any fully-default
  object, so default-styled **copies** get re-styled. **Do first** — Change #1
  depends on it. **DECIDED: Fix A (owner, 2026-07-15)** — make `push` dumb (no
  stamp, no active-layer inherit); apply current-* + active-layer only at the
  app-layer fresh-draw commit (pairs with WP1.9). **Audit all `push`/`add_dobject`
  call sites** and default derived/loaded paths to no-stamp. See
  `DOKKANDAR_MERGE_SPEC.md` §4.
- **WP6.2 — `duplicate_dobjects` hatch handle remap** [LOG]: add the primitive +
  wire all 6 copy paths; **grep-count must be 6**. Fold WP1.6/WP2.3 mirror-winding
  fixes into the `apply_mirror` path here. Depends on WP6.1.
- **WP6.3 — array memory guard + APX auto-switch** [LOG]: OOM crash fix in
  `generate_array`; route refusal through the WP0.4 channel. Independent.
- **WP6.4 — extension tracking (EXT/OTRACK) + draw-commit fix** [LOG]: keep the
  `1e-6` phantom-index guard; fix BOTH shadowed `click_world` bindings (ideally
  collapse to one resolver). Independent.

## PHASE 6b — post-merge runtime findings (owner testing, 2026-07-15)

### WP6.5 — Basket/window-selected HATCH shows no selection highlight [LOG] · HIGH · CONFIRMED
- **Source:** owner runtime test #2 (mentor-diagnosed in source).
- **Symptom:** select a hatch by **window/crossing** (or any multi-select into the
  basket) → the hatch does **not** render highlighted, yet it IS selected (Del
  deletes it). Selecting the same hatch by **pointer-click** highlights correctly.
  More visible after copy/mirror/rotate because that leaves the result in the
  basket (`self.selection`) with no single primary (`self.selected`).
- **Root cause (render/pick parity, sibling to KERNEL_EDITS #022):** in the central
  paint loop, the **basket branch** `app.rs:29940`
  (`if in_selection || is_fillet_first || …`) renders members via `draw_dobject` +
  `draw_dobject_dashed` and `continue`s — but **a Hatch has no stroke outline**, so
  those draw nothing useful, and the branch skips the dedicated
  `render_hatch_fill` at `app.rs:29972-29973`. Only the **single-pick** path
  (`self.selected == Some(i)`, `app.rs:29957`) routes a hatch to `render_hatch_fill`
  (in the orange highlight colour). `add_window_selection` populates
  `self.selection` and sets `self.selected = None` (`app.rs:7834`), so a
  window-selected hatch never reaches the fill-highlight path. Del works because it
  operates on `self.selection`.
- **Fix (instruction):** make the basket branch route hatches to the hatch
  renderer. Minimal, reuses existing code:
  1. At `app.rs:29940`, exclude hatches from the pulse-dashed branch — add
     `&& !matches!(e.geom, Geom::Hatch(_))` to the condition so a basket hatch falls
     through.
  2. At `app.rs:29957`, change the highlight-colour test from
     `if self.selected == Some(i)` to
     `if self.selected == Some(i) || in_selection` so the fall-through hatch is
     drawn by `render_hatch_fill` in the highlight colour.
  Preserves pointer-select (unchanged) and non-hatch basket members (still get the
  pulsing dashed overlay). Optional nicety: give the highlighted hatch fill a pulse
  tint for parity with the dashed pulse on other members.
- **Verify:** window/crossing-select a hatch (alone, and a copied one) → it renders
  in the selection-highlight colour; pointer-select still highlights; Del still
  works. Regression-check a normal (unselected) hatch still fills normally.
- **[LOG]** — selection/render behaviour; log in `KERNEL_EDITS.md`.

### RESOLVED — copy vs current-specs semantics (owner test #1)
**Owner confirmed 2026-07-15: a COPY must PRESERVE the source's properties**
(new DRAWs still take current specs). That is exactly what §5/WP6.1 already
implements — **no change needed.** Owner test #1's "copy stayed red" was a
mis-ordered test (current colour set *before* drawing, so the source was already
red → the copy preserved red correctly). WP6.1 stands as shipped.

## PHASE 5 — Documentation reconciliation

- **WP5.1 Rewrite AGENTS.md against the real (single-binary, glow) tree.** Delete/
  replace the `auto_rasm`-architecture rules (1, 5, 8, 14, 15, 17, 18, 19, 21 —
  they describe wgpu/`wgpu_state.rs`/plugin-FFI that RUST-AutoRASM doesn't use).
  Keep the still-valid principles (3, 6, 7, 9, 11, 13). **Fix Rule 10** (name the
  real error channel per WP0.4). **Reframe Rule 2** as a CPU↔GPU *parity contract*
  (WP3.6 is its debt), not "GPU only." **Clarify Rule 4** — reader back-compat for
  shipped formats is allowed. Mark clearly which rules are *targets to port from
  `auto_rasm`* vs *rules in force today*.
- **WP5.2 Correct `SOURCE_MANIFEST.md`:** transforms (`rotated/scaled/mirrored/
  translated`) live in `geom.rs`, not `modify.rs`; `modify.rs` is
  OFFSET/FILLET/CHAMFER only; the array command is rectangular-only in `app.rs`.
- **WP5.3 Keep `KERNEL_EDITS.md` current:** log every **[LOG]** item above; close
  out entries the owner has since verified.

---

## Master traceability (nothing dropped)

| WP | Sources | Sev |
|---|---|---|
| WP0.1 canonical command-state reset | M-C1, M-C2, KE #001-4/#010 | P0 enabler |
| WP0.2 scale-aware tolerance helper | M-G1,G2,G4,G8 | P1 enabler |
| WP0.3 async epoch guard | M-A1,A2,A3, GP9 | P0 enabler |
| WP0.4 error channel / `status_msg` | M-Rule10, F-Bugs §4/§7 | P0 enabler |
| WP1.1 block/insert supersede | M-C1, M-C2 | P0 |
| WP1.2 menu supersede | KE #010 | P0/P1 |
| WP1.3 async drop stale result | M-A1, M-A2 | P0 |
| WP1.4 snap OOB bounds check | M-P2 | P0 |
| WP1.5 arc-split clamp panic | M-G3 | P0 |
| WP1.6 polyline mirror bulge | M-P1 | P0 |
| WP1.7 GPU fallible init/fallback | M-GP4 | P0 |
| WP1.8 DXF data-loss | F-Bugs §1 | P0 |
| WP1.9 drawing-tool undo | F-Bugs §2 | P0 |
| WP2.1 kernel tolerance sweep | M-G1,G2,G4,G8 | P1 |
| WP2.2 undo coverage (layer/param/offset) | F-Bugs §2 | P1 |
| WP2.3 mirror/scale winding | M-P4, M-P5 | P1 |
| WP2.4 scale zero-factor guard | M-P5, F-Bugs §4 | P1 |
| WP2.5 chamfer parity/degeneracy | F-Bugs §4 | P1 |
| WP2.6 trim/extend feature gaps | F-Bugs §3 | P1 |
| WP2.7 no silent-swallow | M-P6, M-A3, F-Bugs §4 | P1 |
| WP2.8 outline-only selection | F-Bugs §5 | P1 |
| WP2.9 RSM field persistence | F-Bugs §1 | P1 |
| WP3.1 dirty-tracking model | M-GP1, M-GP9, F-Perf #1/#2 | P1 (perf gate) |
| WP3.2 instance caching | F-Perf #1/#10 | P1 perf |
| WP3.3 kill O(N) hot paths | F-Perf #3/#6/#8 | P1 perf |
| WP3.4 snap cache + close Perf #5 | F-Perf #4/#5 | P1 perf |
| WP3.5 color pre-resolve + idle | F-Perf #7/#9/#11 | P2 perf |
| WP3.6 GPU↔CPU parity | M-GP2/3/5/6/7/8 | P1/P2 |
| WP4.1 geometry edge cases | M-G5..G9 | P2 |
| WP4.2 async lifecycle/recorder | M-A4..A9 | P2 |
| WP4.3 parser/NaN-cmp | M-P7, M-C3 | P2 |
| WP4.4 DXF props + RSM hardening | F-Bugs §1 | P2/P3 |
| WP4.5 transient hatch boundaries | KE #021/22/24 | P2 |
| WP6.1 §5 current-specs stamp | dokkandar §5 (mentor-verified) | P0/HIGH kernel |
| WP6.2 duplicate_dobjects hatch remap | dokkandar #1 | P0/HIGH |
| WP6.3 array memory guard | dokkandar #2 | P0/HIGH |
| WP6.4 extension tracking + commit fix | dokkandar #3/#4 | P1 |
| WP5.1-5.3 docs | both | — |

**Dropped on purpose:** farzad Perf #5 (already fixed — WP3.4 verify & close).
Everything else from both reviews maps to a WP above.

---

*Mentor note: this path is instructions only — I changed no code and staged
nothing. Items tagged **[LOG]** must be recorded in `KERNEL_EDITS.md` when applied.
Phase 0 before Phase 1; Phase 3 only after WP3.1. Ask the mentor if any item's
scope, sequencing, or the caching caveat is unclear.*
