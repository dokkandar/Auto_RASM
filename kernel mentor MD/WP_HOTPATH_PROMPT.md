# Coding-agent prompt — B26: kill the CPU O(N) hot loops (farzad Perf #3/#6, reject #8)

`cad_app/src/app.rs`. Low-risk perf: use the spatial candidates already computed.
**No caching, no stale-render risk.** (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: two hot paths iterate **every dobject in the document** on every frame even
> though the spatial index already narrowed the set. Fix them by using the
> candidates. Farzad Perf #3/#6. **One of his items (#8) is wrong — verify & reject
> it, do NOT implement.** Anchor by symbol.
>
> **FIX 1 (Perf #3) — `paint_line_corner_fills` scans all N every CPU frame.**
> `fn paint_line_corner_fills(&self, painter, rect)` (~app.rs:13980) does
> `for e in &self.doc.dobjects` (~:13986) — the WHOLE doc — then filters to wide,
> visible Lines. It's called from the CPU render path (~:30773), where the
> viewport `candidates` from the spatial query are already in scope.
> **Fix:** give it a `candidates: &[usize]` parameter and iterate those
> (`for &i in candidates { let Some(e) = self.doc.dobjects.get(i) else { continue };
> … }`), keeping every existing filter (visible / layer renders / `Geom::Line` /
> `w > 2.0`) and the corner-bucketing logic **unchanged**. Pass the same candidate
> slice the surrounding render block already uses. Behaviour must be identical —
> only the iteration set shrinks from N to viewport-visible.
>
> **FIX 2 (Perf #6) — pick-hover preview is an O(N) scan, and it ignores visibility.**
> The `picking_source` hover-preview block (~:31278-31295) does
> `for (i, e) in self.doc.dobjects.iter().enumerate() { let d =
> e.distance_to_point(world); … }` — a full-doc scan on **every hover frame** — and
> it does NOT skip `!style.visible` dobjects, so it can highlight something the
> render loop never drew (a render/pick parity violation, same class as
> KERNEL_EDITS #022).
> **Fix:** replace the whole manual loop with the existing canonical hit-test
> `self.nearest_entity_under(world, tol_world)` (~:20618) — it already (a) narrows
> via `index.query_near`, (b) skips invisible dobjects, and (c) has the hatch-fill
> fallback. Then draw the highlight for the returned index as today. This is both
> the perf fix AND a correctness fix (hover preview stops highlighting hidden
> dobjects), and it removes duplicated hit-test logic.
> *(Note: `nearest_entity_under` takes `&self`; keep the call where the borrow works
> — capture the index first, then draw.)*
>
> **VERIFY & REJECT (Perf #8) — do NOT remove the per-shape bbox recheck.**
> Farzad calls the per-shape viewport bbox test after `query_bbox` "redundant."
> **It is not.** `UniformGrid::query_bbox` returns **cell-level** candidates (an
> entity is bucketed into every cell its bbox touches; cells are typically larger
> than objects, so candidates include false positives), and its **≥80%-coverage fast
> path returns ALL entities** — in which case the per-shape bbox test is the ONLY
> viewport filter. Removing it would draw every dobject in the document: a serious
> perf REGRESSION, the opposite of the intent. **Confirm this in your report and
> close the item — change nothing.** (Same pattern as his Perf #5, already
> verified-and-closed.)
>
> **Tests (`cad_app`):**
> - FIX 1: a doc with wide lines inside and outside the viewport → with a candidate
>   slice containing only the in-view ones, the corner-fill map is built from just
>   those (assert the out-of-view line contributes no corner bucket). If the painter
>   makes that awkward, at minimum assert the function no longer touches
>   non-candidate dobjects (e.g. factor the map-building into a testable helper).
> - FIX 2: assert the hover-preview path picks the same index `nearest_entity_under`
>   returns, and that a **hidden** dobject under the cursor is NOT highlighted
>   (the parity fix).
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_app        # new tests pass; suite green
> ```
> Runtime (owner): on a large drawing, CPU mode stays smooth while panning with many
> wide lines; pick-mode hover (trim/extend source pick) is responsive and never
> highlights a hidden dobject.
>
> **Housekeeping:** add a `KERNEL_EDITS.md` entry (FIX 2 touches the pick/tool-state
> hover path; FIX 1 is render-only but log both together). Commit locally only —
> **do NOT push** unless the owner says so; `dokkandar` is **fetch-only**. Report
> back: the candidate threading for FIX 1, that FIX 2 now routes through
> `nearest_entity_under` (incl. the visibility parity fix), your confirmation that
> Perf #8 is correctly rejected, and the test results. If the `candidates` slice
> isn't in scope at the `paint_line_corner_fills` call site, or the borrow for FIX 2
> fights you, STOP and ask the kernel mentor rather than restructuring the render
> block.
>
> *(Mentor note: verified — 13986 loops all dobjects; 31284 is a full-doc scan that
> also skips the visibility check (latent #022-class parity bug), and
> `nearest_entity_under` (20618) already does the indexed+visible+hatch-fallback
> version. Perf #8 is WRONG: query_bbox is cell-coarse and its ≥80% fast path
> returns everything, so the bbox recheck is a necessary narrowing filter — rejecting
> it, like Perf #5.)*
