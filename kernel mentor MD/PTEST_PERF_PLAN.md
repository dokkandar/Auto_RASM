# P-Test-driven performance improvement plan

**Owner:** coding agent · **Started:** 2026-07-20 · **Method:** measure with the
P-Test (Tools ▸ Run P-Test) → fix the biggest number → re-measure. Every phase is
gated on a measured before/after, not a guess. Complements the mentor's
`EXECUTION_QUEUE.md` (B24/B25/U1/LOD live there; this doc sequences them by
P-Test evidence).

---

## Where the time actually goes (measured, 1.5M / GPU, build `e742045`)

| Step | Time | Status |
|---|---|---|
| build (array + `ensure_index`) | 420 ms | ok |
| **window-select 465k** (`add_window_selection`) | **79 ms** | ✅ FIXED (was 18,644 ms — O(N²) dedup, entry 047) |
| move1 / move2 (`apply_move` incl `snapshot_doc`) | 126 / 130 ms | ok-ish (undo clone ~70-100 ms each) |
| `doc_extents` + `zoom_fit` (O(N) scan) | 83 ms | minor |
| **render: dwell w/ 465k highlighted** | **~0.37 fps (2.7 s/frame × 15)** | ⛔ THE WALL |
| **render: 1.5M at extents** | **~1.2 fps** | ⛔ THE WALL |

**Verdict:** all *operations* now total ~840 ms. The ~48 s a full P-Test run takes
is ~98% **pure render throughput**. The plan is a RENDER plan.

---

## Phase 0 — MEASURE the render frame  ✅ DONE (build `72ffabe`)

**Measured (dwell avg/frame @1.5M GPU):** instance-build **122.8 ms** + gpu
upload/draw-submit **23.7 ms**. select held at **73 ms** (fix stuck).
**Verdict:**
- CPU side: **build ≫ upload** → **B25-core** (skip build on stable frames +
  cache buffer) removes **~146 ms/frame** of CPU waste. Do it (mentor-cleared).
- **Caveat / 2nd finding:** dwell frames actually ran **~1–2.8 s each**; the
  timers see only ~146 ms. The rest is **GPU draw *execution*** of ~2.3M
  instances (`draw_arrays` is async → CPU timer blind to it). That points at
  **LOD (Phase 3) as co-critical** for the heavy dwell frames — B25 alone won't
  fix the GPU draw volume.
- *Optional P0.1:* a `gl.finish()`-gated timer (P-Test-only flag) would pin the
  exact GPU-execution ms; the inference above is strong enough to proceed.

**Sequence from here:** B25-core (CPU rebuild+upload) → LOD (GPU draw volume) →
Phase 2 highlight-cull → Phase 5 bbox.

---

### (original Phase 0 spec)

We fixed select by profiling it. Do the same for the frame before touching the
render path — don't guess which of cull / build / upload / draw / highlight is
the cost.

- **P0.1** Port the 3D_Factory "🐢 SLOW FRAME breakdown" (`27d0ba5`) + "🗂 INDEX
  REBUILD timing" (`72aca9a`) — per-frame sub-timers: cull (`query_bbox`),
  instance-build loop, **GPU upload (`gpu.rs::buffer_data_u8_slice`)**, draw,
  selection-highlight. Reimplement by hand (unrelated history).
- **P0.2** P-Test: log **raw `dt` ms/frame** for the extents-dwell and
  highlight-dwell phases instead of the smoothed `fps_smooth` (which reported a
  misleading "20 fps" for a 0.37 fps reality). Add these as `⏱ P-Test[render …]`
  markers so v1→vN is comparable.
- **Deliverable:** a per-frame breakdown showing exactly how the 2.7 s/frame and
  830 ms/frame split across build vs upload vs draw vs highlight.

## Phase 1 — Instance caching (biggest win) · = B25 / WP3.2

- **Hypothesis (to confirm in P0):** `gpu.rs:588/610` re-uploads all ~2.75M
  instances (750k circ/arc + 2M line-seg) via `glBufferData(DYNAMIC_DRAW)` every
  frame, even when nothing changed.
- **Fix:** cache instance buffers keyed by pipeline (then `(pipeline, layer)`);
  skip the build loop on stable frames; `glBufferSubData` for partial updates.
  **Gate on the WP3.1 geometry-dirty signal (B24, already landed)** so a stale
  cache can never render.
- **Target:** extents 1.2 fps → 15–30 fps; idle frames issue **zero**
  `glBufferData`.
- ⚠ **Fenced by parked H0** — needs the decision below.

## Phase 2 — Selection-highlight render

- **Hypothesis:** drawing 465k highlighted overlays each frame (separate
  instances) is the extra ~2 s/frame over the no-selection extents cost. Confirm
  in P0 whether it's highlight-instance rebuild, an un-cached second upload, or a
  membership check not covered by `sel_mask` (O(1) is-selected).
- **Fix:** cache highlight instances; **viewport-cull highlights** (only draw the
  selected dobjects actually on screen, not all 465k); ensure `sel_mask` O(1)
  covers this path.
- **Target:** editing a huge selection at working zoom becomes interactive.

## Phase 3 — LOD / tiling for zoomed-out 1.5M

- At extents "drawn 1500000" — every dobject drawn. `sub-px-skip` culls some, but
  below a pixel-per-cell threshold we should draw density/points/tiles, not full
  geometry.
- **Target:** smooth pan/zoom at any zoom level, independent of total N.

## Phase 4 — Undo delta · = U1

- `snapshot_doc` clones the whole 300 MB Document per edit (~70–100 ms). Replace
  with deltas. Must preserve farzad §2 invariants (`rollback_doc` / `underlay_sig`
  ABA / I-3). Per the FACTORY ruling, **sequenced after H0**.
- **Target:** move hitch 70–100 ms → ~0.

## Phase 5 — Cheap cleanups

- Cache the document bbox (incremental on edit) → kills the 83 ms `doc_extents`
  O(N) scan on every zoom-extents.

---

## The gating decision (owner)

**B25 (Phase 1) and U1 (Phase 4) are both fenced by the parked H0 hatch rework.**
The P-Test now proves render (B25's domain) is the single biggest source of the
remaining slowness. Options:
1. **Un-park H0**, do it, then B25/U1 in the intended order.
2. **Mentor ruling to do B25 (and P0) ahead of H0** — fastest path to a faster
   1.5M, since P0/B25 touch the render/GPU path, not hatch geometry.
3. Leave both parked, do only the unfenced Phase 0 + Phase 2 + Phase 5 for now.

*Recommendation: run Phase 0 immediately (unfenced — pure instrumentation), which
also produces the evidence to justify the B25-vs-H0 sequencing decision.*

---

## Baselines to beat (P-Test v1, build `e742045`)

- select 465k: **79 ms** ✅ · move: **~130 ms** · extents scan: **83 ms**
- extents render (1.5M): **~1.2 fps** · highlight-dwell render (465k): **~0.37 fps**
- Re-run the P-Test after each phase; record vN with its build hash here.
