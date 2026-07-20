# RENDER PERF — Round 1 summary (P-Test + GPU cache)

**Author:** coding agent · **Date:** 2026-07-20 · **Status:** milestone landed
(all local on `windows-ui-session-2026-06-20`, unpushed). Branch of the perf
plan `PTEST_PERF_PLAN.md`; mentor ruling `PTEST_RENDER_RULING_MENTOR.md`.

This is the round-1 record of the AutoRASM 1.5M-dobject performance work: the
in-app **P-Test** benchmark, what it measured, the fixes that shipped, and the
before/after numbers. Owner confirmed the move-preview is "improved to some
extent" — round 1 closed here; Step 2 (zoom/pan re-anchor) + LOD are next.

---

## 1. The P-Test (the measurement tool)

`Tools ▸ Run P-Test (1.5M)` — one click builds the canonical scene (6-dobject
demo cell → 500×500 rectangular array = **1,500,000 dobjects**, GPU mode) and
runs a scripted sequence, one step per frame, with the Session Recorder armed so
every run yields a comparable dump. Phases: zoom-out sweep → **extents dwell**
(all 1.5M in view) → zoom-in → **move-at-zoom** (real `add_window_selection` at
the owner's recorded coords ≈ 465k, static hold + drag sub-phases) → 2 moves
(owner base→dest, then previous-selection @50000,0) → `zoom_extents`. Emits
`⏱ P-Test[...]` timing Notes + a final summary Note to the log
(`%TEMP%\rust_cad_session.log`). **Run division of labour:** owner runs it,
agent reads the log (never drive the GUI for it).

Key P0/P0.1 instrumentation added: per-frame **instance-build** timer (UI thread)
and `GpuShapeRenderer.profile_finish` → a `gl.finish()` gate so the GPU number is
**real draw execution**, not just the async submit.

---

## 2. What the P-Test found

1. **`add_window_selection` was O(N²).** Per-hit `Vec::contains` dedup → selecting
   465k dobjects took **18,644 ms**. → fixed (KERNEL_EDITS #047).
2. **After that, ~98% of a run is per-frame render**, not edits. Move ~130 ms,
   `doc_extents` 83 ms, select 79 ms — all fine.
3. **The scary "~2,800 ms/frame" on the move-at-zoom was a `DYNAMIC_DRAW`
   buffer-reuse STALL**, NOT GPU execution. With `gl.finish()` pacing, the real
   render split is **instance-build 98 ms + gpu upload/draw 56 ms ≈ 154 ms/frame**
   — exactly B25's target. LOD is secondary; real GPU draw is small.
4. **Instances are camera-relative** (pan offset folded into instance coords for
   f32 precision far from origin) → **panning/zooming invalidates the whole
   instance buffer**. That's why a drag/zoom can't be cached by Step 1.
5. **The hover-snap highlight was baked into the cached instances** → every
   mouse-move rebuilt all 1.3M instances just to recolor one marker (why the
   move-preview didn't speed up at first).

---

## 3. Fixes that shipped (round 1)

| Commit | Change | Effect |
|---|---|---|
| `e742045` | **Select O(N²)→O(1) HashSet dedup** (`add_window_selection`) | 465k select **18,644 → ~72 ms** (~250×). KERNEL_EDITS #047. |
| `d9a8032` | P-Test per-step `ptest_log` timing instrumentation | pins where time goes |
| `72ffabe` | P0 render-frame profiling (build vs gpu split) | the diagnosis |
| `51f59d2` | P0.1 `gl.finish()` gate + move-preview drag phase + summary→log | real GPU time; honest split |
| `a8321da` | **B25 Step 1 — GPU instance-buffer cache** (reuse on static frames; `render_cached` draws the persisted VBOs with no rebuild/upload; gated on `gpu_geom_epoch` bumped in `ensure_index`, plus selection + view) | build **98→35 ms**, gpu **56→31 ms**, extents **23.6 → 39.8 fps** |
| `5f896b7` | **Decouple hover-snap from the cache** (drawn as a CPU-painter overlay; excluded from the cache signature) | mouse-move during a move-preview reuses the cached scene → owner-confirmed improvement |

Also: the P-Test harness itself (`a75878e`) + docs.

---

## 4. Before / after (P-Test @ 1.5M, GPU, `gl.finish` profiling on)

| metric | v1 (start) | round-1 end |
|---|---|---|
| window-select 465k | **18,644 ms** | **~72 ms** |
| render instance-build /frame | 98 ms | **35 ms** |
| render gpu upload+draw /frame | 56 ms | **31 ms** |
| extents fps (1.5M static) | 23.6 | **39.8** |
| hold-465k fps | 23.9 | 27.7 |
| DRAG-465k fps (view panning) | 7.0 | 8.1 *(Step 2 target)* |
| move (incl undo clone) | ~140 ms | ~140 ms *(U1, later)* |

**Net:** selection is no longer a multi-second freeze; static/idle rendering of
1.5M is ~40 fps (was re-rendering every frame); the interactive move-preview
improved. Zoom/pan of the full 1.5M and the drag case are still heavy — that's
Step 2 + LOD.

---

## 5. What's next (round 2)

- **B25 Step 2 — re-anchor.** Move the pan offset out of the instances into the
  **view matrix** with a coarse re-anchor (rebuild only when the camera crosses a
  coarse cell), so **pan + zoom + drag keep the cache** (fixes the 8 fps drag and
  the heavy zoom). Mind f32 precision at 250k coords.
- **Selection highlight as overlay** (like snap) so large-selection changes don't
  rebuild the bulk cache.
- **LOD / tiling** for the full-1.5M-in-view draw volume.
- **U1 undo delta** (after H0, low urgency) — the ~140 ms move clone.
- Doc-bbox cache → kills the 83 ms `doc_extents` scan.

Detail + fence status: `PTEST_PERF_PLAN.md`, `IMPLEMENTATION_PATH.md` (Track A).
