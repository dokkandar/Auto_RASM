# Coding-agent prompt — B24: dirty-tracking foundation (GP1 hatch-cache thrash + GP9)

`cad_app/src/app.rs`. The perf cluster's FOUNDATION — the gate for all caching.
Render hot path; the caching-caveat governs it. (Kernel mentor, review-only.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: the hatch-fill cache is invalidated by **selection** changes, not just
> geometry changes — so clicking/box-selecting/deselecting on a dense-hatch drawing
> re-generates every visible hatch and stutters (the exact freeze the cache exists
> to prevent). Fix the invalidation. This is the FOUNDATION for the perf cluster;
> get the dirty model right and the later caching (B25) is safe. Anchor by symbol.
>
> **Read first:** `kernel mentor MD/KERNEL_REVIEW_FINDINGS.md` (GP1, GP9) and the
> "caching-caveat" theme (caching MUST land with correct invalidation or it trades a
> perf bug for a stale-render bug).
>
> **Root cause (verified):** at app.rs:30237,
> `if std::mem::take(&mut self.gpu_dirty) { self.hatch_cache.clear(); }` — but
> `gpu_dirty` is set by BOTH selection (highlight colour changed) AND geometry
> mutations. Geometry mutations also set `index_dirty` (the spatial index stales);
> **selection sets `gpu_dirty` WITHOUT `index_dirty`.** Hatch fill geometry only
> depends on the boundary DOBJECTS' geometry — so it should invalidate on the SAME
> trigger as the spatial index (a doc geometry change), NOT on selection.
>
> **THE INVARIANT (this is the spec):** the `hatch_cache` must be cleared **only when
> doc geometry changes** (a dobject that is or bounds a hatch was added / deleted /
> moved / edited), and **never on a pure selection/highlight/camera change.**
>
> **Implement whichever of these fits the code best (your call — state which):**
> - **Option A (dedicated flag):** add `hatch_geom_dirty: bool`; set it in lockstep
>   with `index_dirty = true` (the geometry-changed convention). Best done by adding
>   a helper `fn mark_geom_dirty(&mut self)` that sets `index_dirty = true; gpu_dirty
>   = true; hatch_geom_dirty = true; self.intersections.clear();` and routing the
>   geometry-mutation sites (the recurring `intersections.clear(); index_dirty =
>   true; gpu_dirty = true;` trio) through it. Then 30237 becomes
>   `if std::mem::take(&mut self.hatch_geom_dirty) { self.hatch_cache.clear(); }`.
> - **Option B (piggyback on the index, fewest touch-points):** the hatch cache and
>   the spatial index share the exact same trigger (geometry changed = `index_dirty`).
>   Clear the hatch cache where the index is rebuilt — e.g. in `ensure_index`, when it
>   sees `index_dirty` true and rebuilds, also `self.hatch_cache.clear()` — and
>   REMOVE the `take(gpu_dirty)` clear at 30237. Verify `ensure_index` runs before the
>   hatch-cache rebuild (30238+) in the frame so the sequence is
>   change→clear→regenerate.
> Either way: **selection must stop clearing the hatch cache**, and every
> hatch/boundary geometry mutation must still clear it (GP9 — no stale fill).
>
> **Keep `gpu_dirty` doing its job** — selection still needs to trigger a repaint /
> (future) instance-highlight update, so do NOT stop selection from marking the
> frame dirty for RENDER; only stop it from clearing the HATCH cache. (Note: the
> app currently repaints unconditionally at ~26471, so a missed repaint won't freeze
> anything today — but don't rely on that; keep selection's render-dirty signal.)
>
> **Preserve:** the per-frame hatch-generation budget (`hatch_building`, ~30235) and
> its keep-alive repaint (`if hatch_building > 0 { ctx.request_repaint() }`, 30259);
> the APX skip (30236). Don't touch those.
>
> **OUT OF SCOPE — DEFER to B25 (do NOT do here):** instance-buffer caching (farzad
> #1 — the every-frame `glBufferData` rebuild) and gating the unconditional
> `request_repaint` (farzad #2). Those build ON this dirty model. B24 is JUST the
> correct hatch-invalidation split; that alone kills the selection stutter.
>
> **Tests (`cad_app`) — these pin the invariant:**
> - **GP1:** build a doc with a hatch, populate `hatch_cache` (call the build path
>   or insert a dummy entry), then simulate a **selection change** (set
>   `self.selected`/`self.selection` + whatever selection sets) and run the
>   invalidation step → assert `hatch_cache` is **NOT** cleared / still populated.
> - **GP9:** with a populated `hatch_cache`, perform a **geometry mutation** (move/
>   edit a dobject — set the geom-dirty signal via `mark_geom_dirty`/`index_dirty`)
>   → assert the cache **IS** cleared on the next invalidation step.
> If the frame-level invalidation is hard to unit-test directly, test the flag
> logic: selection path leaves `hatch_geom_dirty` false; a geometry mutation sets it.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_app        # new invariant tests pass; suite green
> ```
> Runtime (owner): open/make a drawing with several dense hatches; box-select /
> click / Esc-deselect repeatedly → **no stutter** (hatches don't re-generate);
> then move/edit a hatch boundary → the fill updates correctly (no stale fill).
>
> **Housekeeping:** add a `KERNEL_EDITS.md` entry (render/tool-state invalidation).
> Commit locally only — **do NOT push** unless the owner says so; `dokkandar` is
> **fetch-only**. Report back: which option (A/B) you took and why, the geometry-
> mutation consolidation (if A), confirmation selection no longer clears the cache
> AND boundary edits still do, and the test results. If routing all geometry
> mutations through a helper touches more sites than expected or you're unsure a
> site is geometry-vs-selection, STOP and ask the kernel mentor — a missed
> geometry site = stale hatch (GP9); a wrongly-included selection site = the thrash
> we're fixing.
>
> *(Mentor note: verified — 30237 clears hatch_cache on `gpu_dirty` (set by selection
> + geometry); geometry also sets `index_dirty`, selection does not. The fix ties
> hatch invalidation to the geometry signal. This is the perf FOUNDATION; instance
> caching + repaint gating (farzad #1/#2) are B25 and depend on this being correct.)*
