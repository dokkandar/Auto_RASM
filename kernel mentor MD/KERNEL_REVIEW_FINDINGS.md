# KERNEL REVIEW — Findings & Instructions for the Coding Agent

**Reviewer:** Kernel / command-engine / architecture mentor
**Date:** 2026-07-14
**Mode:** REVIEW ONLY — no code changed, nothing staged/committed. Every item
below is an **instruction for the coding agent**, with `file:line` + a repro.
**Confidence labels:** CONFIRMED (traced in source) / PLAUSIBLE (strong but not
fully proven — verify before fixing). Line numbers are from the live tree at
review time; re-anchor by symbol if they have drifted.

> **Reconciled 2026-07-14** with a second agent's two reports (`farzad/
> RUST-AutoRASM_Bugs_Report.md`, `_Performance_Report.md`). See
> `FARZAD_REPORTS_EVALUATION.md` for the cross-check. Their reports are
> complementary — they own save/load+DXF, undo-coverage breadth, and the
> render-caching perf lens (my blind spots); I own kernel numerical robustness,
> command-state leaks, async epoch, and GPU parity. Points where they confirmed
> or sharpened my findings are marked **[farzad-confirmed]** below. The single
> merged, ordered implementation plan across BOTH reviews lives in
> **`CODING_INSTRUCTION_PATH.md`** — the coding agent should work from that.

---

## 0. Executive summary

The kernel (`cad_kernel`) is a clean, well-bounded geometry library and the
command-engine work logged in `KERNEL_EDITS.md` is disciplined and mostly
low-risk. The serious issues cluster into **five cross-cutting themes**, and
almost every high-severity finding is an instance of one of them:

1. **Absolute epsilons that don't scale with coordinates** — real intersections
   and fillets silently fail (or a tangent misclassifies) at large coordinates /
   large radii. *(G1, G2, G4, G8)*
2. **Command-state field drift in the `app.rs` monolith** — `supersede_active_command`
   has fallen out of sync with the full set of command-owning `*_state` fields,
   so starting a new command mid-BLOCK / mid-INSERT hijacks the next click.
   *(C1, C2; related: KERNEL_EDITS supersede thread, menu-bypass gap)*
3. **Reflection/scale of curved entities loses winding** — polyline bulges,
   ellipse-arc handedness, negative-scale arcs. Silent wrong geometry, no error.
   *(P1, P4, P5)*
4. **Async APPLY has no epoch/generation guard** — a superseded or post-Esc
   worker `Success` is still materialized into the live doc, violating the
   Background-Ops "cancel = drop the result" invariant (I-3). *(A1, A2, A3; GP9)*
5. **GPU/CPU render parity gaps + no GPU fallback** — lineweight, wide-corner
   fills, hatch-hole over-draw, and a hard crash (no CPU fallback) on non-GL-3.3
   contexts. *(GP1–GP5)*

**Fix-first shortlist (P0 — crashes, data corruption, command hijack):**
C1, C2 (command hijack) · P1 (mirror corrupts arcs) · P2 (snap OOB panic) ·
G3 (clamp panic) · A1/A2 (stale result applied) · GP4 (GPU crash, no fallback).

---

## 1. Architecture soundness

**Kernel / app boundary — solid in the geometry direction.** `cad_kernel` is a
pure geometry/document library with no app dependencies; `cad_app` consumes it.
That half of the boundary is healthy and worth preserving.

**`app.rs` monolith — the structural weak point.** At ~34,800 lines with dozens
of `*_state` fields on one `CadApp` and pervasive shared mutable state, the
command engine's correctness depends on every command's state being reset at
every command boundary. Findings **C1/C2** are the direct symptom: the reset
list drifted and two states leak. This is not a "rewrite app.rs" recommendation
— it's a **contain-the-blast-radius** one (see §6, Theme 2): make the
"cancel every command state" operation exhaustive and single-sourced.

**Background-ops pattern — sound design, incomplete APPLY.** The
snapshot-at-spawn + single-writer model in `Background_Ops_Pattern.md` is
correct and the worker side honors it (moved deep-clone snapshot, no shared
`self.doc`). The gap is on the **APPLY** side: `poll_hatch_worker` applies
whatever is in the channel with no check that the op is still current, so
invariant **I-3 ("cancel = drop the result")** is violated in practice (A1/A2).

**GPU path — deliberate second render path, thinly guarded.** Contrary to
AGENTS.md Rule 2, there are two real paths (`RenderMode::Cpu` / `::Gpu`) by
design. Non-hatch GPU geometry rebuilds every frame (no stale-geometry risk),
which is good, but parity with CPU is incomplete (GP2/3/5/7) and there is no
graceful fallback if the GL context can't compile the shaders (GP4).

---

## 2. Correctness risks — ranked

### P0 — crashes / data corruption / command hijack

#### C1 · HIGH · CONFIRMED — `supersede_active_command` ignores `block_def_state`; new command mid-BLOCK creates a block on the next click
- **Where:** active-guard `app.rs:3462-3483`, reset block `:3493-3547`; manifests `:28178-28186`.
- **Defect:** the `active` guard enumerates ~20 states but omits `block_def_state`.
  In `BlockDefState::WaitingForBase` (tool `None`, all else `Off`), supersede
  sees `active == false` and early-returns; `SetTool` doesn't touch it either.
- **Repro:** `block myblk` → select → Enter ("click BASE point") → type `line` →
  click canvas → the click hits the block branch (`:28178`, ahead of the draw
  branch) and creates a block at the click instead of starting LINE.
- **Instruction:** add `self.block_def_state != BlockDefState::Off` to the active
  guard and reset it to `Off` in the reset block. Esc (`:25111`) and the snap
  guard (`:27096`) already treat it as active — supersede is the outlier.

#### C2 · HIGH · CONFIRMED — same leak for `insert_state`; new command mid-INSERT hijacks clicks into an insertion
- **Where:** `app.rs:3462-3483`/`:3493-3547`; manifests `:28187-28203`.
- **Defect:** `insert_state` is likewise absent from the guard and reset. After
  `insert <name>` the app sits in `InsertState::WaitingForPoint`; a new command
  early-returns and the state survives.
- **Repro:** `insert widget` → type `line` → click → the click advances the
  insert state and places a block instead of drawing a line. (`WaitingForAngle`
  is safe — intercepted earlier at `:4233`; only `WaitingForPoint` leaks.)
- **Instruction:** add `insert_state != Off` to the guard and reset it in
  supersede. **Then do the root-cause fix (Theme 2):** stop hand-maintaining the
  field list — derive the "any command active?" check and the reset from one
  canonical inventory so this can't drift again.

#### P1 · HIGH · CONFIRMED — polyline mirror does not negate segment bulges (arcs mirror the wrong way)
- **Where:** `geom.rs:801-807` (`Geom::Polyline` mirror arm).
- **Defect:** each vertex position is reflected but `bulge` is copied unchanged.
  Reflection reverses arc winding, so bulges must be negated — the sibling `Wall`
  arm does exactly this (`bulge: -w.bulge`, `:821`, with a comment).
- **Repro:** mirror a polyline with a bulged (arc) segment across a vertical
  axis → the arc curves the wrong way. Silent, no error.
- **Instruction:** in the Polyline mirror arm, negate the mapped bulge
  (`bulge: -v.bulge`), matching the Wall arm.

#### P2 · HIGH · CONFIRMED — stale/oversized spatial grid → out-of-bounds panic at the snap call site
- **Where:** `spatial.rs:165-171` (`query_bbox` returns indices up to
  `n_entities-1` from the build-time count) + `snap.rs:238-249, 276-311`
  (`find_all_snaps` indexes `&dobjects[cand_ents[i]]` with no bounds check).
- **Defect:** `find_snap` takes `dobjects` and `grid` as independent args. If a
  delete/edit shrinks `dobjects` while `index_dirty` is set but `ensure_index()`
  hasn't rerun, returned candidate indices can exceed `dobjects.len()` → panic.
- **Repro:** build grid from N, delete the last few (live `len < n_entities`),
  call `find_snap` before rebuild with a query hitting the ≥80% fast path → index
  panic. (Empty-grid/empty-input are clean — already guarded.)
- **Instruction:** filter candidate indices `< dobjects.len()` in `find_all_snaps`
  (both the INT loop and the main loop) as the cheap defensive fix; better, make
  the grid/doc coupling non-optional so a stale grid can't be handed in.

#### G3 · MEDIUM · CONFIRMED — `f64::clamp` panic on a near-zero-sweep arc / ellipse-arc split
- **Where:** `trim.rs:601` (`ang.clamp(EPS, a.sweep_angle - EPS)`), `:614`
  (`local.clamp(EPS, ea.sweep_param - EPS)`).
- **Defect:** `clamp` asserts `min <= max` (active in release). When
  `sweep_angle < 2·EPS`, the lower bound exceeds the upper → panic. The
  zero-radius guard doesn't cover a valid-radius, near-zero-*sweep* arc.
- **Repro:** `Arc{ radius: 5.0, sweep_angle: 1e-10 }.split_at(pick)` → panic
  `min <= max`. Same for an `EllipseArc` with `sweep_param ≈ 0`.
- **Instruction:** guard sweep against a minimum and return
  `Err("split: arc too small to split")` before clamping; never feed unordered
  bounds to `clamp`. (The `trim_at` clamps at `:264/:288` are safe — bounds
  ordered — leave them.)

#### A1 · HIGH · CONFIRMED — superseded/stale worker `Success` is materialized after the user cancels with Esc
- **Where:** Esc handler `app.rs:25128-25140` ⟷ `poll_hatch_worker` Success arm
  `:7257-7356`.
- **Defect:** Esc sets `op_cancel` and clears the hatch session but does **not**
  clear `self.hatch_worker`, and the poller applies any queued message with no
  currency check. If the worker already `send(Success)` before Esc, the next
  frame resurrects the cancelled boundary (pushes invisible boundary polylines
  into `self.doc`, re-enters the preview prompt).
- **Repro:** heavy pick-point trace finishes → within a frame or two the user
  presses Esc → next frame `poll_hatch_worker` applies the stale `Success`.
- **Instruction:** implement one **generation/epoch guard** (see A2) and have the
  Esc handler set `self.hatch_worker = None` so an undrained result cannot apply.

#### A2 · HIGH · CONFIRMED — `poll_hatch_worker` mutates the live doc with no validity/epoch token
- **Where:** `app.rs:7270-7356`.
- **Defect:** on `Success` it materializes onto `worker.active_layer` regardless
  of whether the spawning session is still active, the active layer changed, or
  the user moved to another command.
- **Repro:** start a long pick-point trace → switch active layer / start another
  command → on completion the loops land on the stale layer and inject into the
  current selection, corrupting the new work.
- **Instruction:** capture a session token at spawn (monotonic generation id +
  command id + active-layer + pick-armed state); store it on `HatchWorker` and in
  the result envelope; in the poller **discard any result whose generation ≠ the
  current expected generation** (log only). This single mechanism fixes A1 and A2.

#### GP4 · MEDIUM · CONFIRMED — GPU paint callback panics (hard crash) if shaders can't compile or the renderer mutex is poisoned; no CPU fallback
- **Where:** `gpu.rs:363-384` (`create_buffer().unwrap()`), `:393/:403`
  (`panic!` on compile/link), `app.rs:29343` (`renderer.lock().unwrap()`).
- **Defect:** shaders are `#version 330 core`. On a GLES/ANGLE context (common
  Windows fallback) or GL < 3.3, compile fails → `panic!` inside the GL-thread
  callback → app abort, and one panic while holding the mutex poisons it so every
  later frame's `lock().unwrap()` also panics. No revert to CPU.
- **Repro:** run on hardware/driver that hands eframe a GLES2/ANGLE context,
  switch to GPU mode → crash on the first GPU frame.
- **Instruction:** make `ensure_init`/`compile` fallible (return `Result`, log,
  set a "GPU unavailable" flag); on failure auto-revert `render_mode` to CPU and
  surface a status notice. Provide a GLES-compatible shader variant / version
  preamble. Replace `lock().unwrap()` with poison-tolerant access
  (`unwrap_or_else(|e| e.into_inner())`).

### P1 — correctness / robustness / perf

#### G1 · HIGH · CONFIRMED — Newton residual uses a fixed absolute `1e-6`; ellipse intersections silently fail at large coordinates
- **Where:** `math.rs:84` (`if !converged || f(t).abs() > 1e-6 { continue; }`).
- **Defect:** callers pass a *squared-distance* residual whose magnitude scales
  with coordinate², so at large coordinates the rounding of `f` exceeds `1e-6`
  and every genuine root is rejected.
- **Repro:** a ~100k-unit circle ∩ similarly sized ellipse (architectural mm at
  100 m): `f` ≈ 1e10, cancellation ≈ 4e-6 > 1e-6 → returns `[]`; TRIM/FILLET/snap
  against ellipses at that scale silently do nothing.
- **Instruction:** make the residual tolerance relative — pass a caller-supplied
  tolerance or normalize `f` by a characteristic magnitude (`r²`, `a·b`). The
  parameter-space step test (`step.abs() < 1e-12`) is scale-free; leave it.

#### G2 · MEDIUM · CONFIRMED — `intersect_circle_circle` uses absolute `EPS` for tangent/containment (the bug already fixed for line–circle)
- **Where:** `intersect.rs:236, 239, 249`.
- **Defect:** `d > r1+r2+EPS`, `d < |r1−r2|−EPS`, `h < EPS` all use `EPS=1e-9`
  absolute; a TTR-constructed tangency carries rounding ≈ `r·1e-13`, so `h` comes
  out ≈ 1e-6 → two nearly-coincident points instead of one tangent point.
- **Repro:** two r=60 circles at centre distance ≈120±1e-11 from a TTR solve →
  2 hits ~5e-6 apart instead of the single tangent. Propagates through
  `intersect_arc_circle`/`intersect_arc_arc`.
- **Instruction:** replace the absolute gate with a radius-relative tolerance
  (mirror `tol = 1e-6 * r.max(1.0)` already adopted in `intersect_line_circle`)
  on the far/inside/tangent comparisons and the `h` collapse.

#### G4 · MEDIUM · CONFIRMED — fillet accept-tolerances are hardcoded absolute; large-radius fillets get rejected
- **Where:** `fillet.rs:218-219` (`((tp1-center).len()-r).abs() > 1e-6`), also
  `:145`, `:154/:156`, `:164/:168`; un-normalized dirs into `line_line` at `:178`.
- **Defect:** the tangent-point accept test and the loci intersections use fixed
  thresholds independent of `r` / segment length; at large radius or coordinate,
  a valid solution fails and `solve_fillet` returns `None`. `piece_intersect`
  passes un-normalized directions so the `1e-12` denom cutoff scales with length
  (short segments → false "no corner").
- **Instruction:** scale the tangency/accept tolerances by `r` and the
  loci cutoffs by operand magnitude; normalize direction vectors before the
  `line_line` denom test in `piece_intersect`.

#### GP1 · HIGH · CONFIRMED — any selection change nukes and rebuilds the whole hatch cache (reintroduces the freeze the cache exists to prevent)
- **Where:** invalidation `app.rs:28674`
  (`if std::mem::take(&mut self.gpu_dirty) { self.hatch_cache.clear(); }`);
  over-eager producers e.g. `:3323` (deselect), `:7655-7656` (select).
- **Defect:** selection/deselection sets `gpu_dirty`, which clears the entire
  hatch cache, forcing full re-generation of every visible hatch — though hatch
  geometry is colourless and selection colour is applied at draw time, so nothing
  changed. This is the exact freeze `GPU_RENDER_UPDATE.md §5.1` set out to fix,
  now re-triggered by interaction.
- **Repro:** dense-hatch drawing, GPU mode, box-select / Esc-deselect repeatedly
  → stutter under `HATCH_GEN_WORK_BUDGET` each toggle.
- **Instruction:** decouple selection/highlight invalidation from hatch-geometry
  invalidation. Add a dedicated **geometry-only** hatch dirty signal; only clear
  `hatch_cache` on mutations that change hatch **boundary geometry**; stop setting
  `gpu_dirty` for pure selection changes (GPU colour is resolved per-frame).
- **[farzad cross-ref — coordinate the fixes]:** farzad Perf #1/#2 want to *widen*
  `gpu_dirty` usage to gate the whole geometry loop and add per-frame instance
  caching (a perf win). This finding wants to *narrow* what invalidates the hatch
  cache. **These must be designed together:** any perf caching farzad proposes is
  the very thing that reintroduces stale-render bugs (see also GP9 —
  `index_dirty`-only edits). Caching without correct geometry-vs-selection dirty
  separation trades a perf problem for a correctness problem. This is the
  single most important cross-report constraint; it is Phase 3 of
  `CODING_INSTRUCTION_PATH.md`.

#### P5 · MEDIUM · CONFIRMED(zero)/PLAUSIBLE(neg) — `scaled()` has no zero/negative-factor guard
- **Where:** `geom.rs:674-699`.
- **Defect:** `f_abs = factor.abs()` for radii but raw `factor` for positions,
  with no guard on `0` or `< 0`. `factor==0` collapses to `pivot` (zero-radius
  degenerate entities enter the doc); the Scale flow computes
  `factor = target_dist/ref_dist`, so a coincident reference click gives
  `0`/`NaN`/`inf`. Negative factor is a point-reflection, but `Arc`/`EllipseArc`
  keep `start_angle`/`start_param` unchanged → arc on the wrong side.
- **Instruction:** reject `|factor| < EPS` at the Scale command boundary (return
  an error, like offset/wall do); for negative factor either forbid it or rotate
  arc start angles by π to match the point-reflection.

#### P3 · MEDIUM · CONFIRMED — "Polar" array silently runs the rectangular array (matches OPEN_ISSUES)
- **Where:** dispatch `app.rs ~11958-11962`, `generate_array` `~20400`.
- **Defect:** there is no polar generator; `generate_array` only tiles a
  rectangular `cols×rows` grid, and the method dispatch runs `run_command("array")`
  for both methods (comment acknowledges it). Picking **Polar** yields a
  rectangular grid.
- **Repro:** select entity → Polar method → Generate → rectangular grid, not a
  ring. (Known: OPEN_ISSUES "Polar array geometry".)
- **Instruction:** implement the polar generator (`count` copies via
  `geom.rotated(center, i*step)`, `step = total_angle / count` for a full 360°
  ring or `/(count-1)` for a partial fan — watch that off-by-one), plus
  center/fill-angle/rotate-items options; **or** grey out the Polar method until
  built so it can't silently mislead. Log under the command-line exception in
  `KERNEL_EDITS.md` when built.

#### A8 · MEDIUM · CONFIRMED — `DbgRecorder.snapshots` grows unbounded and clones the whole `Document` on the UI thread
- **Where:** `dbg_recorder.rs:335-363` (`take_snapshot`), `:320-324` (ring cap
  applies to `events` only), `:348` (`doc.clone()`).
- **Defect:** `events` has a ring cap but `snapshots` has none; with
  `auto_snap_every=50` a long recording pushes a full `Document` clone every 50
  events forever, each on the UI thread. On the large docs this app targets
  (code cites up to ~9M dobjects), each snapshot is a multi-second UI freeze and
  the Vec balloons without bound.
- **Instruction:** cap `snapshots` with the same ring policy as `events`; gate
  auto-snapshot cadence by elapsed time and doc size; skip/defer snapshots above
  a dobject-count threshold so recording can't freeze the UI.

#### A3 · MEDIUM · PLAUSIBLE — worker panic is swallowed as a clean disconnect, with no fallback and a misleading message
- **Where:** `app.rs:7262-7268` (`Disconnected` arm); worker body `:7209-7242`
  (no `catch_unwind`).
- **Defect:** the worker sends exactly one message on every non-panic path, so a
  `Disconnected` can only mean a panic (e.g. out-of-range `endpoints[cur_seg]`).
  The poller logs "likely cancelled or panicked", clears the worker, and does
  **not** fall back to the cheap path — the hatch silently vanishes.
- **Instruction:** wrap the worker body in `catch_unwind` and send an explicit
  `Failure`/`Panicked` variant with the message; on the poller side treat
  `Disconnected`/panic as a hard failure that runs the same cheap-path fallback as
  `Failure`, logged distinctly from cancellation.

### P2 — edge cases / hygiene / lower-impact

**Geometry**
- **G5 · LOW · CONFIRMED —** `arc_chord_length` returns a huge bogus arc when
  chord ≈ arc length (`construct.rs:200`, guard fires only on `f(lo) < 0`; at
  `ratio==1`, `f(lo)==0` slips through → radius ≈ 1e10). *Instruction:* reject
  `f(lo) <= 0` (or bound the resulting θ/radius) → return `None`.
- **G6 · LOW · CONFIRMED —** concentric-arc join misses wrap-around across 0°
  (`join.rs:265-302`; 350°→370° and 10°→30° never merge). *Instruction:* reuse
  the gap-rotation strategy from `circular_union` (trim.rs) for both the chain
  test and the merge.
- **G7 · LOW · CONFIRMED —** `newton_roots_periodic` dedups within `1e-4` param
  distance, merging genuinely distinct roots, and 8 fixed seeds can miss a
  tangent (double) root (`math.rs:86-90`; seeds `intersect.rs:369,389`).
  *Instruction:* tighten dedup toward float precision (or dedup by world
  distance); increase/perturb seeds or add a tangency `f=f'=0` check.
- **G8 · LOW · PLAUSIBLE —** scale-dependent absolute `EPS` in `intersect_line_line`
  (`:168`) and `arc_three_points` (`construct.rs:89`) → false parallel/collinear
  at extreme scales. *Instruction:* compare the cross/sine against a relative
  tolerance built from operand lengths.
- **G9 · LOW · PLAUSIBLE —** `Ellipse::nearest_param` (`geom.rs:1365-1387`) can
  converge to a wrong local root (up to 4 stationary points, single seed), used
  to map trim/intersection hits to parameters (`trim.rs:284,344,612`,
  `intersect.rs:95`). *Instruction:* seed from multiple candidates (`t`, `t+π`)
  and keep the closest; consider a bracketed solve for on-curve hit mapping.

**Modify / parser**
- **P4 · MEDIUM · PLAUSIBLE —** EllipseArc mirror ignores the handedness flip
  (`geom.rs:790-797`); the `Arc` arm rebuilds `start_angle` from the other
  endpoint but the EllipseArc arm leaves `start_param`/`sweep_param` untouched
  while `major.perp()` (CCW) flips sign under reflection → wrong side swept.
  *Instruction:* mirror analogously to the Arc arm (reconstruct `start_param`
  from reflected endpoints and/or negate `sweep_param`); verify against the
  stored axis/ratio convention.
- **P6 · LOW/MED · CONFIRMED —** parser silently defaults malformed `hatch`
  scale/angle (`parser.rs:363-364`; `hatch ANSI31 2x 30` → scale 1.0, typo lost).
  *Instruction:* when `toks.get(2)/get(3)` is present but fails to parse, return
  `Err` instead of falling back (mirror the `.map_err` pattern used elsewhere).
  **This also violates AGENTS.md Rule 10 (never silently swallow failures).**
- **P7 · LOW · CONFIRMED —** `text` quote-stripping mishandles
  partial/multiple quotes (`parser.rs:475-479`; `text "a" "b"` → `a" "b`).
  *Instruction:* strip only a single fully-quoted token with no interior
  unescaped quote; otherwise pass through verbatim.
- **P8 · INFO —** `parse_pt` rejects `@relative` / `<angle` polar / feet-inch and
  is locale-`,`-bound *by design* and errors cleanly (no misparse). No action
  unless these are wanted as features; worth a doc note.

**Command engine**
- **C3 · LOW · PLAUSIBLE —** `partial_cmp().unwrap()` on coordinates panics on
  NaN/Inf (`app.rs:722-723, 783, 16872-16874`, incl. `convex_hull`). Reachable
  only if a non-finite coordinate is produced (zero/degenerate SCALE — see P5).
  *Instruction:* use `unwrap_or(Ordering::Equal)` / `total_cmp`, and/or reject
  non-finite coordinates at geometry-commit time. Fixing P5 removes the most
  likely NaN source.

**Async lifecycle hygiene** (all `app.rs` / `hatch_trace.rs`)
- **A4 · MEDIUM —** worker `JoinHandle` dropped/detached (`app.rs:7209`); a heavy
  O(N²) trace keeps burning a core after abandonment and isn't joined on exit.
  *Instruction:* retain the handle on `HatchWorker`, set cancel + bounded `join()`
  when replacing a worker or on teardown.
- **A5 · LOW —** `op_cancel` uses `Ordering::Relaxed` (`hatch_trace.rs:76`,
  `app.rs:7159/7218/25128`); adequate today (worker owns its snapshot) but
  violates the flag's own contract. *Instruction:* `Release` on set, `Acquire` on
  the worker load.
- **A6 · LOW · PLAUSIBLE —** single shared `op_cancel` slot can orphan an
  in-flight worker if another op reassigns it (`app.rs:7180-7181`).
  *Instruction:* give the hatch worker its own dedicated cancel `Arc` (it already
  holds `cancel`) and have Esc set that directly rather than a reassignable field.
- **A7 · LOW · PLAUSIBLE —** `op_cancel` reset only in the hatch spawn; a later
  generic sync op that reads it could start already-cancelled after an Esc.
  *Instruction:* reset the flag at the start of every cancellable op (or clear it
  once per frame after cancellation is consumed).
- **A9 · LOW/MED —** recorder ring eviction (`dbg_recorder.rs:322-324`)
  renumbers events but doesn't fix `DbgSnapshot.event_index` /
  `DocSnapshot.index_in_dump`, desyncing snapshot↔event alignment and the
  auto-snap cadence math. *Instruction:* subtract the drained count from stored
  indices (drop snapshots that go negative), or key events by monotonic id so
  eviction doesn't renumber survivors.

**GPU parity / edge** (all `app.rs` / `gpu.rs`)
- **GP2 · MEDIUM —** lineweight ignored for Circle/Arc/Ellipse on GPU (always
  ~1px hairline) while LINE honors it; CPU honors it uniformly (`gpu.rs:26-61`,
  `147/197/264`; `app.rs:29113`). *Instruction:* add a per-instance half-width
  attribute to those instance structs; replace the `fwidth`-only thickness with
  `max(world_half_w, screen_min)` like the LINE shader; widen the quad extrusion.
- **GP3 · MEDIUM —** wide connected lines/polylines show notched butt-cap corners
  on GPU; the CPU `paint_line_corner_fills` has no GPU equivalent
  (`app.rs:29204-29212`, `gpu.rs:318-331`; CPU `:13267`). *Instruction:* emit
  corner-fill triangles into the FILL buffer at shared vertices, or emit wide
  connected polylines as a mitered triangle strip.
- **GP5 · MEDIUM —** solid-hatch hole "even-odd" over-draws the hardcoded canvas
  colour `rgb(18,22,28)` (`app.rs:29298-29299` GPU, `:28910` CPU, bg `:8001`),
  so a hole over another fill punches a dark rectangle instead of revealing it;
  also fragile to theming. *Instruction:* use real even-odd (stencil, or
  triangulate-with-holes so holes aren't emitted); at minimum source the colour
  from the canvas-bg variable and disable the trick when the hatch overlaps other
  fills.
- **GP6 · LOW/MED —** z-order: egui-fallback objects (BlockRef/Text/Dimension/
  curved-or-wide polyline) render under all native GPU geometry because the single
  `PaintCallback` is added once after the loop (`app.rs:29319` vs `:29350`).
  *Instruction:* interleave callbacks to preserve document order, or document the
  layering limit.
- **GP7 · LOW —** wall centerline draws solid on GPU, dashed on CPU
  (`app.rs:29264-29273`, documented). *Instruction:* run the centerline through
  `dash_world_segments` with its linetype before the LINE pipeline.
- **GP8 · LOW · PLAUSIBLE —** full-circle arc can drop a sub-pixel sliver from f32
  sweep rounding vs the shader's exact `< 6.2831853` threshold
  (`app.rs:29160/29166`, `gpu.rs:202`). *Instruction:* use an epsilon-below-TAU
  "treat as full circle" test on the CPU side and pass a normalized flag.
- **GP9 · PLAUSIBLE (audit) —** a hatch-boundary mutation that sets only
  `index_dirty` (not `gpu_dirty`) would serve a stale cached fill (`app.rs:28674`).
  *Instruction:* audit every op that can alter a hatch or its boundary dobjects
  (grip-edit, stretch, move, associativity) to set the hatch-geometry dirty
  signal from Finding GP1.

---

## 3. KERNEL_EDITS audit (Entries 001–025)

The log is disciplined — each entry has area, rationale, risk, and status, and
the command-line-exception rule is being honored. Spot-check results:

- **Supersede thread (001→002→003→004) is incomplete — CONFIRMED by C1/C2.** The
  entries themselves worried about "the field list"; the review confirms
  `block_def_state` and `insert_state` were never added. **Recommendation:** stop
  extending the list by hand (Theme 2) and cover it with a regression test that
  starts each command, fires a superseding command, and asserts idle.
- **#003 flagged `pedit` as still not superseding.** The command-engine review
  found `pedit_state`/`zoom_state`/`cmd_flow` intercept above the parser and
  return early, so they **cannot leak** — the "missing supersede" is a *design
  inconsistency, not a bug*. Fine to leave; note it so it isn't re-investigated.
- **#010 menu-bypass gap is real.** Rails/palette route through `execute()` (which
  calls supersede), but **menus call `run_command` directly**, so a Draw-menu ▸ Arc
  while PLINE is active still switches sub-mode instead of cancelling. *Instruction:*
  route menu dispatch through the same supersede entry point (or call
  `supersede_active_command` at the top of the menu path).
- **#021 / #022 / #024 — invisible synthetic hatch-boundary polylines accumulate
  in the doc.** #022 made them unpickable and #024 leaves one on cancel
  ("harmless"). Combined with async A1/A2 (stale `Success` pushes more), this is a
  slow **document-pollution / save-bloat** leak. *Instruction:* treat traced
  boundaries as transient — don't persist them into `self.doc`, or tag and
  garbage-collect them on cancel/commit rather than relying on invisibility.
- **Test coverage is thin.** Only `circle_flow_tests`, `rect_tests`,
  `spline_flow_tests` exist. The two confirmed HIGH command-engine leaks (C1/C2)
  are exactly the class a `supersede` test matrix would have caught.
  *Recommendation:* add a supersede/Esc regression matrix over all command states.
- **Status hygiene:** most entries are "awaiting owner verification." Worth a pass
  to close out the ones the owner has since confirmed (011 is already verified).

---

## 4. AGENTS.md reconciliation

AGENTS.md is **substantially stale** — roughly a third of the rules describe the
`.so`-plugin / `wgpu_state.rs` architecture that the current single-binary
(`cad_kernel` + `cad_app`) tree does not use. Treat it as historical until
rewritten. **[farzad-confirmed + identified]:** farzad's performance report names
the architecture AGENTS.md was written for — **`auto_rasm`** (wgpu backend,
`wgpu_state.rs`, per-layer instance cache, ~8.4k-line app.rs). So rules
5/14/15/17/18/19 are not merely "stale" — they are `auto_rasm`'s *implemented*
optimizations, which RUST-AutoRASM (glow/OpenGL, single `gpu.rs`,
rebuild-every-frame) has not adopted. That reframes the perf work as a conscious
"port or diverge" decision, not a bug list.

| Rule | Verdict | Note |
|---|---|---|
| 1 (host links only `dobject`, `.so` FFI) | **STALE** | `cad_app` depends on `cad_kernel` directly; no FFI. |
| 2 (no dual render path, GPU only) | **STALE / VIOLATED by design** | Two real paths (`RenderMode::Cpu`/`::Gpu`); parity is a live concern (GP2/3/5/7). Rewrite the rule to "keep CPU/GPU at parity," not "GPU only." |
| 3 (remove dead code) | **Mostly holds** | #021 left the confirm-panel code inert/dead. Minor cleanup. |
| 4 (single flat save format) | Not reviewed | Out of scope this pass. |
| 5 (`sd.visible` in GPU instance builder / `wgpu_state.rs`) | **STALE file** | No `wgpu_state.rs`; it's `gpu.rs`. The *principle* held a real bug — #022 fixed a missing visibility check in selection hit-tests. Keep the principle, fix the reference. |
| 6 (`request_repaint` on canvas-affecting change) | Holds | — |
| 7 (no nightly features) | Holds | — |
| 8 (plugin tool-name uniqueness / `register_tool`) | **STALE** | No plugin registration; `command.rs` registry instead. |
| 9 (undo for every op) | Mostly holds | Hatch uses snapshot promotion (#021). **Verify when polar array (P3) lands.** |
| 10 (never silently swallow failures) | **VIOLATED — & the field doesn't exist** | **[farzad-confirmed, sharper]:** the rule's `self.status_msg` has **0 occurrences** in `cad_app/src` — the prescribed error channel was never built; errors go to `history`/`set_prompt`. Also violated by parser hatch defaults (P6) and worker panic mislogged as cancel (A3). Fix: add `status_msg` (or rewrite the rule to name the real channel) — this is a prerequisite for the "surface every failure" items. |
| 11 (hot-path perf / spatial hash) | Mostly holds | But GP1 is an interaction-triggered perf regression. |
| 12 (minimal layer conventions) | Holds | — |
| 13 (no O(N) render-block loops each frame) | Holds | Non-hatch GPU rebuild is intentional every-frame; CPU path gated. |
| 14/15/17 (per-layer instance cache, bind-group invalidation, `wgpu_state.rs`) | **STALE** | Describe a per-layer caching arch not present; `gpu.rs` rebuilds per frame + a single hatch cache. |
| 16 (snap R-tree 1× radius unless PER/TAN) | **Verified HOLDS** | **[re: farzad Perf #5 — rejected]:** farzad claimed the 20× radius is used for all snap kinds and inflates INT; I verified `snap.rs:227-240` computes the radius *inside* the per-kind loop, so only `requires_from()` kinds (PER/TAN) get 20× and INT already uses 1×. Rule 16 is satisfied — do not "fix" this; verify & close. (My P2 is a separate snap *correctness* bug.) |
| 18/19 (conditional sort/pass-build, skip frozen layers at pass-build) | **STALE** | Same defunct pass/cache arch. |
| 20 (all shape data in `app.rs`) | Holds | This *is* the monolith concern (§1). |
| 21 (`DObject` the only host-plugin interface) | **STALE** | Plugin framing no longer applies. |

**Recommendation:** rewrite AGENTS.md against the single-binary tree. Keep the
still-valid principles (3, 6, 7, 9, 10, 11, 13) and delete/replace the
plugin-arch and `wgpu_state.rs`-era rules (1, 5, 8, 14, 15, 17, 18, 19, 21).
Reframe Rule 2 as a **CPU↔GPU parity contract** (GP2/3/5/7 are its open debts).

---

## 5. What's solid (so it doesn't get "fixed")

The reviews explicitly cleared several suspicions — leave these alone:

- **Kernel:** all iterative loops are bounded (Newton 30, bisection 100, join
  passes shrink); `intersect_line_circle` filters its NaN tangent before use;
  `norm_angle`/`contains_angle` handle the 2π wrap; `to_axes`/`scaled_xy` guard
  divisions; `trim_at` clamps are correctly ordered; chamfer/offset degenerate
  cases all return `Err`.
- **Command engine:** `queued_op` is always paired with a selection and cleared by
  `cancel_selection`; PLINE/SPLINE double-commit is prevented (second
  `commit_active_draw` sees a drained buffer); the Esc handler is the
  comprehensive model supersede should match.
- **Async:** the worker takes a **moved deep-clone snapshot** — no shared-`self.doc`
  data race; each spawn makes its own channel and drops the old receiver (no
  cross-worker bleed); the hatch cancel flag *is* reset at spawn.
- **GPU:** camera-relative f32 transform folds the offset in f64 before the cast
  (precision sound); buffers reallocate to exact size each frame (no unbounded
  growth, no index overflow); ellipse rotation and arc-winding compares are
  correct; the hatch cache is bounded/lazy (the only problem is GP1's
  over-invalidation).

---

## 6. Prioritized recommendations

**P0 — do first (crashes, corruption, hijack):**
1. **C1 + C2** — add `block_def_state`/`insert_state` to supersede *and* single-source
   the reset (Theme 2). Highest user-visible correctness win, small change.
2. **A1 + A2** — one generation/epoch guard in `poll_hatch_worker` + clear the
   worker on Esc. Closes the Background-Ops I-3 violation.
3. **P1** — negate polyline mirror bulges (one-line fix, stops silent corruption).
4. **P2** — bounds-filter snap candidate indices (stops a crash).
5. **G3** — guard the arc-split clamp (stops a panic).
6. **GP4** — make GPU init fallible + auto-fallback to CPU (stops a hard crash on
   common Windows GL contexts).

**P1 — robustness & the scaling theme:**
7. **G1/G2/G4/G8** — adopt a **kernel-wide relative-tolerance convention** (Theme 1)
   rather than patching sites one at a time; `intersect_line_circle` already shows
   the pattern. This is the single highest-leverage kernel change.
8. **GP1** — separate hatch-geometry dirty from selection dirty (removes the
   interaction freeze).
9. **P5, P3, A8, A3** — scale guard; polar array (or grey it out); cap recorder
   snapshots; worker-panic fallback.

**P2 — polish / parity / hygiene:** the remaining GP*, A4–A9, G5–G9, P4/P6/P7, C3.

**Cross-cutting (do once, prevents recurrence):**
- **Theme 1 — relative tolerances:** introduce a scale-aware tolerance helper and
  route the kernel's epsilon comparisons through it.
- **Theme 2 — single-source command-state reset:** derive "is any command active"
  and "cancel all command state" from one canonical field inventory; have Esc,
  `supersede_active_command`, **and menu dispatch** all use it. Cover with a
  regression test matrix.
- **Theme 3 — mirror/scale winding audit:** review every `Geom` arm of
  `mirrored`/`scaled` for arc/ellipse winding (P1 confirmed, P4/P5 pending).
- **Theme 4 — async epoch guard:** generation-token every backgrounded op's APPLY
  (already needed by the pattern; A1/A2 today, and it's the right home for GP9).
- **Theme 5 — CPU↔GPU parity contract:** track GP2/3/5/7 as the explicit debt of
  running two render paths; fold into a rewritten AGENTS.md Rule 2.

---

*Handoff note to the coding agent: everything above is descriptive + located; no
code was changed and nothing was staged. Command-line/tool-state fixes (C1, C2,
P3, menu-bypass) fall under the command-line exception — **log them in
`KERNEL_EDITS.md`** when applied. Ask the mentor if any finding's scope or intent
is unclear.*
