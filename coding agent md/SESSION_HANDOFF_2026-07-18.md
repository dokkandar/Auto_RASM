# RUST-AutoRASM — Session Handoff · 2026-07-18

**Purpose.** This session is being retired into a **MENTOR** role; a fresh
**CODING agent** picks up from here. This file is the complete carry-over state:
what shipped, what's pushed vs local, what's queued, the standing rules, and the
measured perf facts. Read it top-to-bottom before starting.

Repo: `D:\HSI_cad_Rust-AutoRASM` · Branch: `windows-ui-session-2026-06-20`.

---

## 0. Git state (as of this handoff)

- **HEAD:** `1c6f328`. **origin is at `cbad96a`** — HEAD is **4 commits ahead,
  UNPUSHED**.
- **Remotes:** `origin` = `HSI-Lighting/RUST-AutoRASM` (push OK when owner says).
  `dokkandar` = `dokkandar/Auto_RASM` — **FETCH-ONLY, never push.** `factory` =
  `dokkandar/simLUX` (the 3D_Factory upstream) — **fetch-only**, push URL disabled.

**The 4 local-unpushed commits** (all verified green, owner-tested):
```
1c6f328 zoom: adaptive fit-to-drawing floor (verified solved by owner)
b914ceb recorder: log mouse-wheel ZOOM steps with viewport dobject count
311d822 perf(kernel): squared-form parallel/collinear test — drop the sqrts (FIX 4)
1c100b3 perf(kernel): nearest_param best-of-4 seeds + one Newton (FIX 5 regression)
```

**Pushed this session** (origin `5e18667..cbad96a`): the 3D_Factory port, the
hatch-widening commit, B16 numerics + its FIX-4 correction, G6 arc-join + its
correction, and the supporting docs. See `git log 5e18667..cbad96a`.

### ⚠️ OPEN DECISION — the owner has NOT closed this
Early in the session the owner said, re: the B16/G6 perf regressions: *"if not
getting fix we roll back to morning status and try to do carefully."* The two
regressions were then found and fixed (below), and the owner **verified** the
click-pick and the zoom are fast/correct again. But the owner never explicitly
said "keep it" vs "roll back", and the 4 fixes above are **still unpushed**.
**First thing to confirm with the owner:** push the 4 follow-ups, or roll back
B16/G6? Don't assume.

---

## 1. What shipped this session (chronological, with the "why")

1. **Perf #3/#6** (`92a5cdf`, pushed) — two hot paths now iterate the spatial-index
   candidates, not all N: `paint_line_corner_fills(candidates)` and the
   `picking_source` hover routed through `nearest_entity_under`. Perf #8 (per-shape
   bbox recheck) VERIFIED & REJECTED — it's the only viewport filter on
   `query_bbox`'s ≥80%-coverage fast path. KERNEL_EDITS #041.

2. **Hatch rotate/scale/mirror widening** (`d084fce`, pushed) — extended
   `eb4e36c`'s `transform_targets_with_hatch_boundaries` to the in-place
   rotate/scale/mirror branches. **NOTE: this is SUPERSEDED — the parked hatch
   rework (§3.1) reverts it as its Commit 1.** KERNEL_EDITS #042.

3. **3D_Factory upstream port** (recorder + perf). Their commits DON'T cherry-pick
   (unrelated history, 3D-laden diff context — all 7 probed, all conflicted), so
   every piece was **reimplemented by hand**:
   - `5e80114` **sel_mask** — O(1) `is-selected?` in the draw loop (was O(n²)).
   - `64c789d` **handle-collision fix** — `reserve_handles_above` bumps
     `HANDLE_COUNTER` past loaded handles in `read_rsm`. (Prereq for the hatch
     rework's v≤7 re-bake.)
   - `8ba21ba` recorder: the five modifier states (move/copy/rotate/scale/mirror)
     — the feature 3D_Factory's own handoff mis-credited and would have dropped.
   - `e0d9f0d` recorder: per-command execution time (`⏱ … ⚠ SLOW`).
   - `d3327bf` recorder: snapshot geometry capped at 20 dobjects (killed a
     full-Document clone + a per-frame selection clone).
   - `50dce48` recorder: "# Count dobjects ONLY" toggle (dumps stay pasteable at
     1.5M). **This is on and is why heavy-task dumps are now usable.**
   - Evaluation: `coding agent md/UPSTREAM_FACTORY_EVALUATION.md`. Mentor-impact:
     `bcd70c6`. NOT taken: their cherry-pick procedure, incremental index (`~0` in
     practice), CSR rewrite (34% regression).

4. **B16 kernel numerics** (`bdd2319`, pushed; finishes B15) — 5 scale-relative
   tolerance fixes in `cad_kernel`, all with fails-before tests verified by
   reverting each:
   - FIX1 snap residuals → `1e-6·char²`, `char = a.max(from.dist(center))`.
   - FIX2 `newton_roots_periodic` gains a param-space `dedup_tol` + phase-shifted
     seeds (8→16).
   - FIX3 `arc_chord_length` `<=0` guard + θ-floor (no 1e10 bogus arc).
   - FIX4 relative parallel/collinear test.
   - FIX5 `Ellipse::nearest_param` multi-seed (global not local foot).
   - `intersect_ellipse_ellipse` keeps its FIXED `1e-6` residual (dimensionless)
     but gained a real dedup. KERNEL_EDITS #044.
   - **Mentor correction** (`7d95e00`, pushed): FIX4 must use a bare relative
     `PARALLEL_SIN_EPS (1e-9) · |a| · |b|`, NOT `scaled_tol` — the latter's
     `.max(1.0)` floor made it absolute for sub-unit operands (a regression).

5. **G6 concentric arc-join across the 0°/360° seam** (`c4c6372`, pushed) —
   `circular_union` PROMOTED from `trim.rs` to `math.rs` (`pub(crate)`), shared by
   `join` + `trim`; the join helpers route through it. Dropped the `total >= τ`
   shortcut (falsely reports "full circle" for OVERLAPPING join arcs). KERNEL_EDITS
   #045.
   - **Mentor correction** (`cbad96a`, pushed): the gap-finder must use a RUNNING
     `cover_end = cover_end.max(a[i].0 + a[i].1)`, not per-interval end — nested
     concentric arcs otherwise get a false gap and JOIN refuses. My earlier "no
     second disjoint-only assumption" claim was WRONG; the mentor caught it.

6. **Perf regression firefight** (local, unpushed — see §0):
   - `1c100b3` **nearest_param** — FIX5's four full Newtons were **756 ns** on the
     pick hot path (`nearest_entity_under` loops `distance_to_point` over the
     zoom-scaled candidate set). Replaced with best-of-4-seeds-by-raw-distance +
     ONE Newton = **256 ns** (baseline single-seed was 184 ns). Owner confirmed
     clicks are instant again.
   - `311d822` **squared-form intersect** — FIX4's `d1.len()*d2.len()` added 2
     sqrts per line-line intersect (window-select narrow phase). Compare squared
     quantities (`len_sq`, no sqrt) — identical math. KERNEL_EDITS #046 covers both.

7. **Wheel-zoom recorder** (`b914ceb`, local) — `DbgEvent::ZoomChange`: scale
   before→after (+dir/%) and viewport dobject count per wheel tick. The recorder
   had ZERO zoom instrumentation before; zoom was invisible in every dump.

8. **Adaptive zoom floor** (`1c6f328`, local, OWNER-VERIFIED SOLVED) — the fixed
   `0.01` min-scale pinned zoom-out on big drawings (recorded as
   `🔎 ZOOM wheel — 0.0100→0.0100 (+0.0%)`, only 11% of 1.5M on screen). New
   `UniformGrid::world_bounds()` (no scan) + `interactive_min_scale(rect)` lets
   the wheel/drag zoom out until the whole drawing fits (~10% border); takes the
   LOWER of fit-scale and 0.01 so small drawings are unchanged. The 4 explicit
   zoom-command floors dropped `0.01 → 1e-6` so "zoom extents" fits large drawings.

---

## 2. THE big queued task — Hatch baked-boundary rework (NOT started)

This is the next major coding job. It was fully specified and mentor-approved,
then the owner interrupted to deal with the perf/zoom issues above. **Nothing has
been written.**

- **Semantic:** AutoCAD non-associative HATCH. A hatch **bakes its boundary
  geometry at creation and owns it forever** (`loops: Vec<Vec<Vec2>>`). The
  original boundary polyline stays independent. Moving/editing/deleting the
  original does NOT change the fill. This is the opposite of today and fixes all
  four owner-reported symptoms (root cause: `Geom::Hatch` has no geometry of its
  own).
- **Docs to read first:**
  - `kernel mentor MD/HATCH_ARCHITECTURE_FINDINGS_FOR_MENTOR.md` (diagnosis)
  - `kernel mentor MD/HATCH_ARCHITECTURE_RULING_MENTOR.md` (**APPROVED**; Q1–Q4 +
    the 2026-07-18 Q4 update on reverting-post-push)
  - The full task prompt (the owner's last big message before the perf detour) —
    it has the exact symbol-by-symbol plan.
- **Shape:** **Commit 1** = `git revert eb4e36c d084fce` (forward revert on public
  history — both are pushed; NOT a reset/force-push) + delete
  `transform_targets_with_hatch_boundaries`. **Commit 2** = the type change
  (kernel + cad_io + cad_app, ONE compile-coherent commit — the compiler
  enumerating every constructor is the feature; no `Default`/back-compat ctor).
- **⚠️ THE §A1 TRAP:** `Hatch::distance_to_point` must return **edge distance**
  (NOT `0.0` for interior points), and `nearest_entity_under` must **skip
  `Geom::Hatch` in tier 1** — tier-2 fill fallback handles interior clicks. Encode
  edge-beats-fill STRUCTURALLY (tier order), never as a distance bias/epsilon.
- **Key facts:** reuse `cad_kernel::resolve_hatch_loops` as the bake path (don't
  write a new one); RSM v7→v8 with a **post-load** re-bake pass (a hatch at index
  3 can reference a boundary at index 7); rename `boundary_handles → source_handles`
  (provenance ONLY — hard invariant: never re-resolve for render/hit/transform).
- Owner wants **Commit 2 local-first + runtime verification before push.**
- Tracked as the top ⏸️ PARKED entry in `coding agent md/OPEN_ISSUES.md`.

---

## 3. Other queued / parked work

- **LOD / tiling for the 1.5M render cost** — the fundamental one. At full
  zoom-out every frame culls 100k–200k+ candidates (~4–7 fps). The adaptive zoom
  (§1.8) lets you *see* 1.5M; making that view *fast* is this separate item.
- **Undo clone (300 MB / ~95 ms per edit)** — `snapshot_doc` clones the whole
  `Document` on every mutating command (3D_Factory §5.3). Now the single largest
  per-edit cost in dumps. Redesign (deltas, not snapshots) — needs mentor scoping;
  couples to the hatch rework (baked geometry grows `Document`).
- **Remaining 3D_Factory diagnostics** not yet ported: `27d0ba5` (🐢 SLOW FRAME
  breakdown) and `72aca9a` (🗂 INDEX REBUILD timing). Reimplement by hand like the
  rest; they'd make the 1.5M frame cost directly visible.
- **B16 FIX2 seed count (8→16) on the SNAP path** — left as a possible perf lever
  if drawing/osnap ever reads slow; not touched without evidence (mentor-approved).
- **Hatch pickability open issue** — stays open; closed BY the hatch rework, not
  patched separately.
- Pre-existing backlog in `OPEN_ISSUES.md`: G6b (concentric arc-join wrap for the
  chain/merge — different, algorithmic), B20 (selection outline-only), B25, etc.

---

## 4. Standing rules & conventions (the "memos")

- **dokkandar is FETCH-ONLY. Never push to it.** Push only to `origin`, and only
  when the owner says. Default is commit-locally.
- **`factory` remote is fetch-only** (its push URL is disabled).
- **KERNEL_EDITS.md entry required** for any change to the command engine
  (parser / `run_command` / tool-state) AND for kernel type/pick-path changes.
  Newest entry on top. This session added #041–#046.
- **Two doc folders:** `coding agent md/` (this agent's — update after each push:
  PROJECT_REVIEW.md, OPEN_ISSUES.md, KERNEL_EDITS.md). `kernel mentor MD/` (the
  kernel mentor's — review-only reference; work from `CODING_INSTRUCTION_PATH.md`).
- **Kernel mentor is review-only.** Route type changes / ambiguous
  classifications to a findings-doc + ruling before coding (this is how B16, G6,
  and the hatch rework were handled).
- **UI design = mentor role only, no code** (a separate standing rule for UI work).
- **Terminology: "dobject" / "DObject", never "object"** in UI text.
- **Numerics conventions:** `scaled_tol(m) = 1e-6·max(m,1)` for length residuals;
  **squared-distance** residual → `1e-6·char²`; **dimensionless** residual → fixed
  `1e-6`; **parallel/collinear** (a cross of lengths) → `PARALLEL_SIN_EPS (1e-9)·
  |a|·|b|` RELATIVE, never `scaled_tol` (its `.max(1.0)` floor breaks sub-unit).
- **Test discipline: every fix needs a test that FAILS with the fix reverted**,
  at the scale/geometry that triggers it. Verify by actually reverting and
  re-running — vacuous tests were caught twice this session doing exactly this.
- **Value-entry rule:** any width/distance/radius/diameter prompt accepts a typed
  value AND a 2-point pick.
- After every push: refresh `PROJECT_REVIEW.md` and push the doc too.

---

## 5. Measured perf facts (this session, release build, demo ellipse / 1.5M)

- `Ellipse::nearest_param`: single-seed **184 ns**, 4-full-Newton (shipped B16, bad)
  **756 ns**, best-of-4+1-Newton (current fix) **256 ns**.
- `intersect_line_line`: ~55 ns (dominated by the result `Vec` alloc); the FIX4
  sqrts were ~2×15 ns, now removed via squared form.
- Undo `snapshot_doc`: **~300 MB, ~95 ms per mutating edit** (unchanged, not ours).
- 1.5M render at full zoom-out: **~5 fps** (~190 ms/frame culling ~1.5M
  candidates); ~15–20 fps zoomed in (few thousand in view).
- Adaptive zoom verified: zoom-out now reaches scale **0.0018** showing
  `viewport=1500000/1500000` (whole drawing), no more `+0.0%` stuck ticks.
- The recorder's **counts-only** toggle keeps heavy-task dumps ~175 bytes
  regardless of selection size — turn it ON before recording a 1.5M session.

---

## 6. First moves for the incoming coding agent

1. **Confirm the push/rollback decision** with the owner (§0) before anything else.
2. If keeping: `git push origin windows-ui-session-2026-06-20` (origin only),
   then refresh `PROJECT_REVIEW.md`.
3. Then the **hatch baked-boundary rework** (§2) is the queued major task —
   Commit 1 (revert) first, on its own, then Commit 2 local-first for owner
   runtime verification.
4. Keep the mentor (this retired session) in the loop for the §A1 pick trap and
   any `source_handles` re-resolution temptation — those are the two ways the
   hatch rework can silently rot.
