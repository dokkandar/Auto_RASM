# Coding-agent prompt — B16b: concentric arc-join wrap-around (G6)

`cad_kernel` only (`join.rs`, sharing `trim.rs`'s helper). **Algorithmic, not
numerical** — no scale-tolerance work, split out of B16 for that reason. Kernel geometry
→ **[LOG]**. (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: two concentric-arc join helpers can't see a chain/merge that crosses the 0°/360°
> seam. G6. The fix is **not** a new algorithm — the repo already has the correct
> technique in `trim.rs::circular_union` (gap-rotation). Share it. Anchor by symbol.
>
> **The bug.** Both helpers normalise each arc's start into `[0, τ)`, sort by start, and
> sweep low→high — which treats the 0° seam as a hard wall:
> - `arcs_form_a_chain` (join.rs:265) — sorts spans, then `if spans[i].0 > hi + JOIN_EPS
>   { return false }`. An arc starting at 350° looks like a huge gap after one ending at
>   30°, so a chain that wraps across 0° is declared "not a chain."
> - `merge_concentric_arcs` (join.rs:285) — same sort, then `start = spans[0].0`,
>   `end = max(ends)`, `sweep = end − start`. Across the seam this spans the **wrong
>   way** (the long way round, or a bogus range).
>
> **Verified failing case (the finding's):** arc A = start 350°, sweep 20° (covers
> 350°→10° across the seam); arc B = start 10°, sweep 20° (covers 10°→30°). They form a
> contiguous 350°→30° chain, but sorted by normalised start [B(10,30), A(350,370)] the
> code sees B's end 30° then A's start 350° → a 320° "gap" → not a chain, no merge.
>
> **The fix — reuse `circular_union`, don't reinvent.** `trim.rs::circular_union`
> (trim.rs:817) already solves exactly this: it finds a point **inside a gap**, rotates
> the origin there so nothing wraps, merges in the rotated domain, rotates back. It takes
> `(start, LENGTH)` intervals — which is exactly an arc's `(start_angle.rem_euclid(τ),
> sweep_angle)` — and returns `(Vec<(start,len)> merged, bool full_circle)`.
>
> 1. **Promote it to a shared home.** It's currently a private `fn` in `trim.rs`
>    (callers at trim.rs:777/794). Move it to `math.rs` as `pub(crate) fn circular_union`
>    (it's a general angular-interval utility, references nothing trim-specific), and
>    update trim's two call sites to the new path. *(Alternative if you prefer minimal
>    movement: mark it `pub(crate)` in place and call `crate::trim::circular_union` from
>    join. Mentor rec: move to `math.rs` — join depending on trim internals is worse than
>    both depending on a shared util. Your call; say which you did.)*
>
> 2. **⚠️ THE TRAP — you MUST handle this or you introduce a new bug.** `circular_union`
>    has an early shortcut: `if total >= tau - eps { return (empty, true) }` — "if the
>    sweeps sum to a full turn, it's a full circle." **That is only valid for DISJOINT
>    intervals** (trim's inputs are pieces of a split — disjoint by construction). **Join's
>    concentric arcs can OVERLAP** (two user arcs on the same circle, e.g. 0°→200° and
>    100°→300°, total 400° > τ but covering only 300°). With overlapping inputs that
>    shortcut **falsely reports a full circle.**
>    - **Fix: drop the `total >= tau` early-return** and rely on the gap-detection path
>      (`if !found { return (empty, true) }`), which is correct for overlapping AND
>      disjoint inputs — no gap anywhere ⇒ genuinely full circle.
>    - This is **safe for trim**: its intervals are disjoint, so `sum ≥ τ ⟺ no gap ⟺
>      full`, and the gap path returns the identical answer. **Verify trim's tests stay
>      green** — that's the guard. If dropping the shortcut changes any trim result,
>      STOP and tell the mentor (it would mean an input I didn't expect).
>
> 3. **Rewrite the two join helpers to route through it:**
>    - `arcs_form_a_chain(arcs)` → build `(start.rem_euclid(τ), sweep)` intervals, call
>      `circular_union`. Return **true iff** it yields a **single** merged interval, **or**
>      `full_circle == true`. Two-or-more merged intervals ⇒ genuine gap ⇒ not a chain ⇒
>      false. (This is a strict superset of today's behaviour: every non-wrapping chain it
>      accepted still collapses to one interval.)
>    - `merge_concentric_arcs(arcs)` → same intervals + `circular_union`. On
>      `full_circle`, return an `Arc` with `sweep_angle = τ`. On a single interval
>      `(s, len)`, return `Arc { center: arcs[0].center, radius: arcs[0].radius,
>      start_angle: s, sweep_angle: len }` (concentric ⇒ arcs[0]'s centre/radius are
>      shared, as today). More than one interval shouldn't reach here (merge is only
>      called after `arcs_form_a_chain` — but if it does, return `None` rather than
>      fabricate a span).
>
> **eps note:** `JOIN_EPS` (join.rs:166) and `circular_union`'s internal `eps` are both
> `1e-6` today, so sharing doesn't shift the touching threshold. If you expose the eps as
> a param, default it to keep both call paths at `1e-6` — don't silently retighten trim.
>
> **Tests (`cad_kernel`):**
> - **The wrap chain (the fix):** A(350°,20°) + B(10°,20°) → `arcs_form_a_chain` true,
>   `merge_concentric_arcs` → start 350°, sweep 40° (covering 350°→30°). Fails-before:
>   on the current code it's false / mis-merged.
> - **Full circle:** two half-arcs (0°,180°)+(180°,180°) → chain true, merged sweep = τ.
> - **⚠️ Overlap-not-full-circle (guards the trap):** (0°,200°)+(100°,200°) → total 400°
>   but covers only 300° → merged sweep **300°, NOT a full circle**. This is the test that
>   fails if you keep the `total >= tau` shortcut. Do not omit it.
> - **Real gap → not a chain (negative):** (0°,30°)+(90°,30°) → `arcs_form_a_chain`
>   false, no merge (two disjoint intervals).
> - **Non-wrap regression:** (0°,30°)+(30°,30°) → still a chain, merged sweep 60° (proves
>   the rewrite didn't break the case that already worked).
>
> **Build + verify:**
> ```
> cargo build --release
> cargo test --workspace           # trim + join both ripple — do NOT scope to one file
> cargo test --workspace --release
> ```
> Runtime (owner): draw two concentric arcs that meet across the top (e.g. one ending
> just past 0°, one starting just before) and JOIN them → they merge into a single arc
> instead of silently refusing.
>
> **SCOPE FENCE:**
> - **Numerical tolerances are OUT.** This is a wrap/seam algorithm bug, not a
>   scale-tolerance one — do not touch `JOIN_EPS`'s value, `scaled_tol`, or the B16
>   residual work. Keep the change to the gap-rotation restructure.
> - **The `sort_by(...partial_cmp...unwrap())` NaN-panic** in these fns (and in
>   `circular_union`) is **OUT** — that's C3, tracked in B30. Don't fix it here; don't
>   let it block you (arc angles are finite in normal use).
> - **Elliptical-arc joins are OUT** — this is concentric circular arcs only, as today.
>
> **Housekeeping:** `KERNEL_EDITS.md` entry (kernel geometry — concentric arc-join
> wrap-around; `circular_union` promoted to shared + overlap-safe). Commit locally only —
> **do NOT push** unless the owner says so; `dokkandar` is **fetch-only**.
>
> **Report back:** where you homed `circular_union` (math.rs vs pub(crate)-in-place);
> confirmation you **dropped the `total >= tau` shortcut** and that trim's tests stayed
> green; how `arcs_form_a_chain` maps "single interval OR full" to its bool; and the test
> results, especially the overlap-not-full-circle guard.
>
> **STOP and ask the kernel mentor if:**
> - **Dropping the `total >= tau` shortcut changes any existing trim test.** That means
>   trim feeds `circular_union` an input I didn't account for — I want to see it before it
>   lands.
> - **Any concentric-arc caller relies on `merge_concentric_arcs` producing a specific
>   start angle** across the seam (there could be a downstream direction/winding
>   assumption on the merged arc). Flag it rather than guess.
> - **`circular_union` turns out to have a second disjoint-only assumption** beyond the
>   `total >= tau` shortcut once you read it fully.
>
> *(Mentor note: verified against the live tree — `arcs_form_a_chain` (join.rs:265) and
> `merge_concentric_arcs` (join.rs:285) both `rem_euclid` the start, sort by it, and
> sweep low→high with no origin rotation → blind to the 0° seam; the 350°+10° case is
> exactly as described. `circular_union` (trim.rs:817) already does gap-rotation on
> `(start,len)` intervals and returns `(merged, full_circle)`; it's private, called at
> trim.rs:777/794. Its `total >= tau - eps` early-return (trim.rs:822) is the disjoint-only
> assumption — correct for trim's split pieces, WRONG for join's possibly-overlapping
> arcs; the `!found` gap path (trim.rs:838) is the robust full-circle detector for both.
> `JOIN_EPS` = `circular_union.eps` = 1e-6, so sharing doesn't move the touching
> threshold. This is algorithmic — no scale tolerances involved, which is why it's B16b
> not B16.)*
