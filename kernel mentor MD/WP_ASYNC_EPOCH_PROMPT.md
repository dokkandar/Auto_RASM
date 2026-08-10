# Coding-agent prompt — B22: async hatch-worker cancel correctness (A1/A2/A3)

`cad_app/src/app.rs`. Data-integrity (superseded/cancelled worker result applied
to the doc). Tool-state → **[LOG]**. (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: the async hatch-trace worker can materialize a **cancelled or superseded**
> result into `self.doc`, violating the Background-Ops invariant "cancel = drop the
> result." Fix the cancel/supersede paths. Anchor by symbol.
>
> **Read first:** `kernel mentor MD/Background_Ops_Pattern.md` (invariant I-3:
> Cancel = drop the result) and `KERNEL_REVIEW_FINDINGS.md` (A1/A2/A3).
>
> **Verified current state:**
> - `HatchWorker` (app.rs:2907) holds `rx: mpsc::Receiver<HatchWorkerResult>`.
> - `poll_hatch_worker` (~:7368) drains `rx` each frame and, on `Success`,
>   materializes loops into `self.doc` — with **no check** that the hatch flow is
>   still active.
> - `hatch_worker = None` is set ONLY at spawn-replace (~:7271) and poll-disconnect
>   (~:7377). **The Esc handler (~:26384) and `supersede_active_command` do NOT
>   clear it.** Esc sets `op_cancel` (~:26384) but leaves the worker; supersede
>   touches neither.
>
> **FIX A1 — Esc must drop the worker.** In the Esc handler (~:26384, right where it
> does `self.op_cancel.store(true, Ordering::Relaxed)`), also set
> `self.hatch_worker = None;`. Dropping the receiver means a completed-but-undrained
> `Success` can never be applied after Esc. (This is the pattern's "drop the result.")
>
> **FIX A2 — a new command must cancel the in-flight trace.** In
> `supersede_active_command`, add: if a hatch worker is alive, cancel + drop it —
> ```rust
> if self.hatch_worker.is_some() {
>     self.op_cancel.store(true, Ordering::Relaxed);
>     self.hatch_worker = None;
> }
> ```
> so starting any new command ends the hatch trace like Esc does, instead of letting
> it surprise-materialize a hatch later. Put it near the other state resets (respect
> the early-return-when-idle guard — a hatch worker counts as "active," so if you add
> it to the guard, also reset it in the body; simplest is the standalone block above,
> placed after the early-return check).
>
> **FIX A3 — worker panic must fall back, not vanish.** The worker sends exactly one
> message on every non-panic path, so a `TryRecvError::Disconnected` means the worker
> **panicked**. Today (~:7373) it logs "likely cancelled or panicked" and does
> nothing. (1) Wrap the worker's thread body (the closure spawned in
> `spawn_hatch_worker_scoped`, ~:7314-7352) in `std::panic::catch_unwind`, and on a
> caught panic `tx.send(HatchWorkerResult::Failure { reason: <panic msg>, .. })`.
> (2) In `poll_hatch_worker`, treat `Disconnected` the same as `Failure` — run the
> **cheap-path fallback** the `Failure` arm already uses (auto-islands), and log it
> as a failure, distinctly from a user cancel.
>
> **Also:** fix the now-wrong doc-comment on `HatchWorker` (~:2900) that claims "Esc
> handler sets cancel and drops the worker" — after A1 it's finally true, so the
> comment can stay, but verify it matches.
>
> **Out of scope (defer to a B22b lifecycle follow-up — do NOT do here):** the
> worker `JoinHandle` isn't retained/joined (A4); `op_cancel` uses `Relaxed` where
> `Release`/`Acquire` is cleaner (A5); the shared-`op_cancel` orphan (A6); the
> recorder's unbounded snapshot clone / index desync (A8/A9). Those are hygiene, not
> data-integrity — leave them.
>
> **Tests (`cad_app`):**
> - **A2:** construct a dummy `HatchWorker` (an `mpsc::channel()` gives the `rx`),
>   set `self.hatch_worker = Some(...)`, call `supersede_active_command()`, assert
>   `self.hatch_worker.is_none()` and `op_cancel` is `true`. (The supersede-test
>   module from B2 is a good home.)
> - **A1:** the Esc path is inline in `update()` and hard to unit-test directly —
>   if you can factor the "cancel hatch flow" into a small helper both Esc and
>   supersede call, test that; otherwise assert via reasoning in your report and
>   the shared invariant.
> - **A3:** if feasible, a test that a worker returning `Disconnected`/`Failure`
>   triggers the cheap-path fallback; otherwise review-verified.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_app        # new tests pass; suite green
> ```
> Runtime (owner): start a pick-point hatch trace on a big region, then press Esc
> just as it finishes → NO hatch appears. Start a trace, then click a different
> command mid-trace → the hatch does NOT drop in later.
>
> **Housekeeping:** add a `KERNEL_EDITS.md` entry (tool-state / async cancel).
> Commit locally only — **do NOT push** unless the owner says so; `dokkandar` is
> **fetch-only**. Report back: the A1/A2 drop-points, the A3 catch_unwind + fallback,
> whether you extracted a shared cancel-hatch helper, and the test results. If a
> "cancel the hatch flow" helper would be cleaner than three edit sites, propose it.
>
> **Note:** a generation/epoch token is NOT needed — because we can *drop the
> receiver* on cancel (A1/A2), the poll simply returns early with no worker. The
> only residual is a same-frame race (Esc in the exact frame the result arrives),
> which is unavoidable and harmless (worst case: one already-applied hatch you then
> Ctrl+Z). Do not add a token.
>
> *(Constraint reminder: this is `cad_app` tool-state → needs the `KERNEL_EDITS.md`
> entry, unlike the recent cad_io work.)*

---

*Mentor note: verified — `hatch_worker=None` only at 7271/7377; Esc (26384) sets
op_cancel but not the worker; supersede sets neither. A1/A2 are live data-integrity
bugs (cancelled/superseded Success materialized). Fix = drop the receiver on
Esc+supersede (Background-Ops I-3), + A3 catch_unwind fallback. Lifecycle hygiene
(A4-A9) deferred to B22b.*
