# Coding-agent prompt — B14: kill two kernel panics (P2 snap OOB + G3 arc-split clamp)

`cad_kernel/src/snap.rs` + `cad_kernel/src/trim.rs`. Two small crash fixes,
collision-free with the DXF/app.rs work. (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: fix two confirmed kernel **panics**. Both are in `cad_kernel`; nothing else
> is touched. Anchor by symbol (line hints may drift).
>
> **Read first:** `kernel mentor MD/CODING_INSTRUCTION_PATH.md` → P2 (WP1.4) and G3
> (WP1.5).
>
> **FIX 1 — P2: snap out-of-bounds panic** (`cad_kernel/src/snap.rs`, in
> `find_all_snaps`). Candidate indices come from `grid.query_near(...)` (~:236-240),
> which returns indices based on the grid's BUILD-TIME entity count. If the doc
> shrank (a delete) while the grid is stale, `cand_ents` can hold indices ≥
> `dobjects.len()`, and both `&dobjects[cand_ents[i]]` / `&dobjects[cand_ents[j]]`
> (the INT loop, ~:247-248) and `let e = &dobjects[ei]` (the main loop, ~:276-277)
> then panic. **One filter fixes both** — immediately after `cand_ents` is built
> (the `let cand_ents: Vec<usize> = match grid { … };` at ~:236-240), drop any
> stale index:
> ```rust
> cand_ents.retain(|&i| i < dobjects.len());
> ```
> (Make `cand_ents` `mut`. The existing `if cand_ents.is_empty() { continue; }`
> right below still applies after filtering.) Do NOT change `query_near` or the grid
> — this is the cheap, correct guard at the consumer.
>
> **FIX 2 — G3: `f64::clamp` panic on a near-zero-sweep split**
> (`cad_kernel/src/trim.rs`, in `split_at` ~:586). `f64::clamp(min, max)` panics
> when `min > max`. Two arms feed it unordered bounds when the sweep is tiny:
> - Arc arm (~:601): `let split = ang.clamp(EPS, a.sweep_angle - EPS);` — panics
>   when `a.sweep_angle < 2·EPS`. The arm guards `radius < EPS` (~:598) but not a
>   valid-radius, near-zero-**sweep** arc. Add BEFORE the clamp:
>   ```rust
>   if a.sweep_angle < 2.0 * EPS { return Err("split: arc too small to split"); }
>   ```
> - EllipseArc arm (~:614): `let split = local.clamp(EPS, ea.sweep_param - EPS);` —
>   same hazard. Add BEFORE the clamp:
>   ```rust
>   if ea.sweep_param < 2.0 * EPS { return Err("split: ellipse-arc too small to split"); }
>   ```
> Do NOT touch the Line arm clamp (~:592, `clamp(EPS, 1.0 - EPS)`) — its bounds are
> always ordered (EPS ≪ 1−EPS), it's safe.
>
> **Tests (`cad_kernel`):**
> - **G3:** `Arc { radius: 5.0, sweep_angle: 1e-10, .. }.split_at(some_point)` →
>   returns `Err`, does NOT panic. Same for an `EllipseArc` with `sweep_param ≈
>   1e-10`. Also add a sanity case: a normal arc (e.g. `sweep_angle = PI`) still
>   splits into two arcs whose sweeps sum to the original.
> - **P2:** build a `UniformGrid` from N dobjects clustered near the origin, then
>   call `find_all_snaps` (or `find_snap`) passing a **shorter** dobjects slice
>   (the first N−2), a cursor at the origin, and that grid — so `query_near`
>   returns candidate indices ≥ the short slice length. Assert it **returns without
>   panicking**. (If constructing the stale-grid case against the current API is
>   awkward, say so and instead assert the filtered behaviour directly — but a
>   no-panic test is strongly preferred; this panic is user-reachable via
>   delete-then-hover.)
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_kernel     # new tests pass; the 187+ suite stays green
> ```
>
> **Housekeeping:** commit locally only — **do NOT push** unless the owner says so;
> `dokkandar` is **fetch-only**. No `KERNEL_EDITS.md` entry (this is `cad_kernel`
> geometry, not the parser or tool-state). Report back: the two fixes, whether the
> P2 no-panic test was feasible, and the test results. If the arms/symbols differ
> from the above, re-anchor and ask the kernel mentor.

---

*Mentor note: verified in current source — snap.rs indexes `dobjects[cand_ents[..]]`
in the INT loop (247-248) and the main loop (276-277), both from a possibly-stale
`query_near`; one `retain` at the source (~240) covers both. trim.rs `split_at`
arc/ellipse-arc arms (601/614) clamp with `sweep − EPS` as the upper bound, which
underflows below `EPS` for tiny sweeps → panic; the Line arm (592) is safe.*
