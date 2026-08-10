# Coding-agent prompt — B18: chamfer degeneracy + first-click validation (farzad §4)

`cad_kernel/src/fillet.rs` (ChamferOut/chamfer_geoms) + `cad_app/src/app.rs`
(caller + first-click). **Scope is SMALLER than farzad's §4** — the mentor verified
two of his four items are already handled (see below). Tool-state (app side) →
**[LOG]**. (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: fix chamfer's degenerate zero-distance case, and validate the first pick.
> **The mentor already verified the current code**, so scope is narrower than
> farzad Bugs §4 — do exactly this, no more:
>
> **STALE — confirm & close, NO code change:**
> - "Chamfer doesn't support Walls" — **already handled.** `fillet_geoms` (fillet.rs:437)
>   and `chamfer_geoms` (fillet.rs:477) BOTH resolve pieces via `geom_piece_ctx`,
>   whose error (~:382) states "Walls use the Line path." So chamfer + fillet have
>   identical entity support incl. Wall. Just confirm in your report; do not touch.
> - "chamfer_lines lacks collinear check" — **not the live path + handled.**
>   `chamfer_geoms` uses `walk_from_corner`/`piece_intersect`, not `chamfer_lines`
>   (395, a legacy helper that anyway has a parallel/`cross<EPS` gate at ~:408);
>   collinear geoms hit "chamfer: objects do not meet" (~:491). Confirm; don't touch.
>
> **FIX 1 (real, confirmed) — d1=d2=0 produces a zero-length bridge.** In
> `chamfer_geoms` (fillet.rs:498-502): when both distances are ~0, `walk_from_corner`
> returns the corner for both, so `tp1 == tp2 == corner` and
> `bridge: Geom::Line(Line { a: tp1, b: tp2 })` is a **zero-length line** pushed into
> the doc. Fillet handles the analogous `r=0` correctly by producing `arc: None`
> (fillet.rs:458). Mirror that:
> - Change `ChamferOut.bridge` from `Geom` to **`Option<Geom>`**.
> - In `chamfer_geoms`, set `bridge: None` when `d1 < EPS && d2 < EPS` (or,
>   equivalently, when `(tp1 - tp2).len() < EPS`). The `g1_new`/`g2_new` still trim
>   both objects to meet at the sharp corner — so d1=d2=0 chamfer = a clean sharp
>   corner, exactly like fillet r=0, just no bridge line.
> - Update ALL `ChamferOut.bridge` consumers (grep it) — the app appliers
>   (`apply_chamfer_general` ~app.rs:19500, `apply_chamfer_corner`,
>   `apply_chamfer_poly_all`, `apply_chamfer_lines`) must **only push a `Some`
>   bridge**; skip when `None`. (kernel change = no KERNEL_EDITS; the app-applier
>   edits are tool-state → they go in the KERNEL_EDITS entry.)
>
> **FIX 2 (verify, then fix only if broken) — first-click entity validation.**
> farzad says the fillet/chamfer FIRST canvas click advances state
> (`WaitingForFirst → WaitingForSecond`) for ANY entity type, so an invalid target
> (Text/Spline/Dimension/…) only errors on the SECOND click. **First verify** the
> current canvas-click handler for `FilletState::WaitingForFirst` /
> `ChamferState::WaitingForFirst`: does it validate the clicked geom is a
> filletable/chamferable type (Line/Arc/Polyline/Wall) before advancing? If it
> already validates → report it as a non-issue, no change. If it does NOT → add a
> first-click type check that rejects invalid types with a status message and stays
> in `WaitingForFirst` (don't advance). Keep the check consistent with what
> `geom_piece_ctx` accepts. *(This is tool-state → [LOG].)*
>
> **Tests:**
> - **Kernel (`cad_io`/`cad_kernel`):** `chamfer_geoms` with `d1=d2=0` on two
>   meeting lines → `bridge == None` and both `g1_new`/`g2_new` meet at the corner
>   (no zero-length line). A normal `d1=d2=5` chamfer still returns `Some(bridge)`.
> - **App:** if you touched first-click validation, a small test that a
>   WaitingForFirst click on an invalid geom type does NOT advance to WaitingForSecond.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_kernel     # chamfer degeneracy test passes
> cargo test -p cad_app        # suite green
> ```
> Runtime (owner): chamfer two lines with distances 0/0 → clean sharp corner, no
> stray zero-length segment; first-click a Text/Spline in chamfer → rejected
> immediately (if FIX 2 applied).
>
> **Housekeeping:** add a `KERNEL_EDITS.md` entry for the app-side tool-state edits
> (bridge-consumer + any first-click change) — the pure-kernel `ChamferOut`/
> `chamfer_geoms` change needs none. Commit locally only — **do NOT push** unless the
> owner says so; `dokkandar` is **fetch-only**. Report back: the `ChamferOut.bridge →
> Option` change + all consumers updated, whether first-click validation was already
> present or needed adding, and confirmation that the two STALE items are indeed
> already handled. If the d1=d2=0 semantics (sharp corner vs error) seem wrong for
> the app's UX, ask the kernel mentor.
>
> *(Mentor note: verified — Wall + collinear are already handled via the unified
> `geom_piece_ctx`/`chamfer_geoms` refactor; only d1=d2=0 (zero-length bridge,
> fillet.rs:501) is a live bug. Fix mirrors `FilletOut.arc: Option`. First-click
> validation is verify-then-fix. Don't implement farzad's stale Wall/collinear items.)*
