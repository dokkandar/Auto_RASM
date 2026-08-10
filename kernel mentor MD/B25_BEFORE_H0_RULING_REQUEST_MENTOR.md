# Ruling request — do P0 (render profiling) + B25 (instance caching) AHEAD of parked H0

**From:** coding agent · **Date:** 2026-07-20 · **Type:** sequencing ruling
**Decision needed:** may we run the render-frame profiling (P0) and **B25
instance caching (WP3.2)** while **H0 (hatch baked-boundary rework) stays
parked**, given the fence in `EXECUTION_QUEUE.md` lists B25 among H0's blocked
items?

---

## 1. Why this is on the table now — measured evidence

The built-in **P-Test** (Tools ▸ Run P-Test) now emits per-step `Instant`
timings. On 1.5M dobjects / GPU (build `e742045`):

- **Operations are no longer the problem.** build 420 ms · window-select 465k
  **79 ms** (was 18,644 ms — O(N²) dedup fixed, KERNEL_EDITS #047) · move1/move2
  126/130 ms · doc_extents 83 ms → **~840 ms total**.
- **The wall is render throughput:** the extents view renders **~1.2 fps**, and a
  15-frame dwell with 465k highlighted took **40.8 s = ~0.37 fps (2.7 s/frame)**.
  ~98% of a full P-Test run is now pure per-frame render cost.

B25's whole purpose (stop re-uploading ~2.75M instances every frame) is exactly
this bottleneck. The evidence says B25 is now the highest-value remaining work.

## 2. Why B25 was fenced by H0 (my understanding — please correct)

The fence exists because H0 changes **hatch geometry ownership**: today
`Geom::Hatch` has no geometry of its own; H0 bakes `loops: Vec<Vec<Vec2>>` into
the hatch (RSM v7→v8). Instance caching that captured hatch fill instances built
the *old* way would need reworking once hatches own baked loops — so "cache
first, re-bake later" risked double work.

## 3. Why I believe B25 can safely precede H0

1. **H0 is owner-deferred as "purely hatch/fill, do later" (2026-07-18).** The
   P-Test scene contains **no hatches** (line/circle/arc/ellipse/point/polyline
   only), so B25's win is measured entirely on non-hatch geometry.
2. **B25's mechanism is H0-agnostic.** Instance caching is keyed by pipeline
   (then `(pipeline, layer)`) and **gated on the WP3.1 geometry-dirty signal
   (B24, already landed)**. When H0 later changes a hatch's baked loops it raises
   the geometry-dirty signal → the cache invalidates and rebuilds → correct by
   construction. The *caching/invalidation machinery* does not depend on how
   hatch geometry is stored.
3. **What H0 would touch afterward is bounded:** only the hatch *fill* instance
   producer (how a hatch emits its triangles/instances), not the cache keys, the
   dirty-gating, or the line/circle/arc/ellipse instance paths B25 optimizes.
   That is additive follow-up, not a redo of B25.

## 4. Scope of the requested work (no kernel type changes)

- **P0 (unfenced, request to start immediately):** per-frame sub-timers —
  cull (`query_bbox`) / instance-build loop / **GPU upload
  (`gpu.rs::buffer_data_u8_slice` :588/610)** / draw / highlight — reimplemented
  from 3D_Factory `27d0ba5`/`72aca9a`; P-Test switched to raw `dt` ms/frame.
  Pure instrumentation, no behaviour change.
- **B25:** cache instance buffers keyed by pipeline→layer; skip the build loop on
  stable frames; `glBufferSubData` for partial updates; gate on B24's
  geometry-dirty. Files: `gpu.rs`, the `app.rs` instance-build loop (~:28900–29169).
  **No `cad_kernel` type/pick-path change.**

## 5. Risk / what redoes if H0 lands after

- If H0 later reshapes hatch fill emission, the hatch-fill instance producer gets
  re-pointed at the baked loops and the cache invalidation for hatches is
  re-verified — a localized follow-up, **not** a re-do of the line/arc/ellipse
  caching or the dirty-gating.
- P0 carries zero such risk.

## 6. Recommendation / ask

- **Green-light P0 now** (unfenced instrumentation) so the exact cull/build/
  upload/draw/highlight split is measured before B25 is scoped.
- **Rule on B25-before-H0** using §3. If approved, B25 proceeds gated on B24's
  dirty signal and land-verified via the P-Test (target: extents 1.2 → 15–30 fps).
- If declined, the alternative is un-parking H0 first (owner call), which delays
  the measured #1 render win behind hatch work the owner already deferred.

Full plan: `coding agent md/PTEST_PERF_PLAN.md`.
