# Coding-agent prompt — WP0.1 + C1 + C2 + menu-bypass (command-hijack fix)

Paste the block below to the RUST-AutoRASM coding agent. App-layer, one file
(`cad_app/src/app.rs`), command-line/tool-state → **[LOG]**. (Authored by the
kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: fix the **command-hijack** class — starting a new command while BLOCK or
> INSERT is mid-pick lets the next canvas click get hijacked into a block/insert;
> and a **menu** command while a tool is active gets swallowed as that tool's
> sub-command instead of cancelling it. Plus a regression test so the state list
> can't silently drift again.
>
> **Read first:** `kernel mentor MD/CODING_INSTRUCTION_PATH.md` → **WP0.1, WP1.1
> (C1), WP1.2 (C2)**. **Anchor by symbol, not line number** (app.rs drifts; the
> lines below are current-as-of-review hints).
>
> **Background (verified in the current tree):** `supersede_active_command`
> (~app.rs:3531) has an `active` guard (~3535-3555) and a reset block (~3565-3620)
> that BOTH omit `block_def_state` and `insert_state`. So when BLOCK is parked in
> `BlockDefState::WaitingForBase` or INSERT in `InsertState::WaitingForPoint` (tool
> `None`, all other states `Off`), supersede sees `active == false`, early-returns,
> and the parked state survives — the next click (handled at ~29134 for block /
> ~29143 for insert, ahead of the draw branch) runs the block/insert instead of the
> new command. The Esc handler (~26027-26034) already resets both — it is the model.
>
> **Edits (all in `cad_app/src/app.rs`):**
>
> **1. C1 — `block_def_state` in supersede.**
> - Add `|| self.block_def_state != BlockDefState::Off` to the `active` guard
>   (~3535-3555).
> - In the reset block, set `self.block_def_state = BlockDefState::Off;` (mirror the
>   Esc handler at ~26027; an optional `history.push("  block creation cancelled")`
>   is fine but not required).
>
> **2. C2 — `insert_state` in supersede.**
> - Add `|| self.insert_state != InsertState::Off` to the `active` guard.
> - In the reset block, set `self.insert_state = InsertState::Off;` (mirror Esc at
>   ~26031). Reset the WHOLE `InsertState` to `Off` (the `WaitingForAngle` sub-state
>   is intercepted elsewhere, but `WaitingForPoint` is the one that leaks).
>
> **3. Menu-bypass (#010).** Menu command actions call `run_command` directly
> (`FlyAct::Run(cmd) => self.run_command(&cmd)` ~23542, and `FlyAct::Insert` ~23544),
> whereas `execute` (rails/palette, ~12128) calls `self.supersede_active_command()`
> FIRST (~12135). `run_command`'s own supersede (~5077) runs AFTER the active tool's
> sub-command interceptor, so a menu ▸ Arc while PLINE is active is swallowed as
> pline's arc sub-mode. Fix: in the menu dispatch (`FlyAct::Run` / `FlyAct::Insert`
> handlers), call `self.supersede_active_command();` BEFORE `run_command`, mirroring
> `execute`. (Routing menus through `execute` is an acceptable alternative IF it
> preserves menu semantics — verify menu items still dispatch correctly; the
> minimal supersede-first call is the safe default.)
>
> **4. WP0.1 — anti-drift regression test (the real guarantee).** Add a
> `#[cfg(test)]` test that, for EACH command-owning state, puts the app in that
> active state and asserts `supersede_active_command()` returns it to idle. Cover at
> minimum: a draw tool (`Tool::Line`), a modify state (e.g. `offset_state`),
> `block_def_state = WaitingForBase`, `insert_state = WaitingForPoint`, and an
> active `select_mode`. This locks the field list — a future `*_state` that someone
> forgets to add to supersede will fail this test. (A full "single canonical
> inventory" refactor is NOT required and is explicitly out of scope for this batch
> — see the boundary note.)
>
> **Boundary — do NOT over-unify.** `supersede_active_command` deliberately does
> LESS than the Esc handler: it must NOT tear down dialogs / hatch panels / block
> editor / open files, and must NOT emit the per-op history spam (KERNEL_EDITS #002).
> Keep that distinction. Also keep supersede's early-return-when-nothing-active
> (so a bare pickfirst `select`→`move` selection is preserved) and its
> `commit_active_draw()` (so an in-progress PLINE/SPLINE draft is committed, not
> discarded). Your edits only ADD block/insert to the guard+reset — don't touch
> those invariants.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_app        # new supersede test passes
> ```
> Runtime repros (owner will also eyeball):
> - **C1:** `block myblk` → select objects → Enter ("click BASE point") → type
>   `line` → click canvas ⇒ a LINE starts; no block is created.
> - **C2:** `insert <name>` → (prompt "click insertion point") → type `line` →
>   click ⇒ a LINE draws; no block is inserted.
> - **Menu:** start PLINE, draw a couple of vertices → Draw-menu ▸ Arc ⇒ PLINE is
>   cancelled (its draft committed as an OPEN polyline, like Esc) and the standalone
>   ARC command starts — NOT pline's arc sub-mode.
> - **Regression:** `select`→`move` with a pickfirst selection still keeps the
>   selection (supersede early-returns); an in-progress PLINE draft is preserved
>   when switching commands.
>
> **Housekeeping:** add a `KERNEL_EDITS.md` entry (command-line/tool-state). Commit
> locally only — **do NOT push** to `origin`; `dokkandar` is **fetch-only, never
> push to it**. Report back: the edits made, build + test results, and the four
> repro outcomes. If the guard/reset structure or `FlyAct` variants differ from the
> above, re-anchor and ask the kernel mentor before guessing.

---

*Mentor note: statically verified — supersede's guard (app.rs:3535-3555) and reset
(3565-3620) both omit block/insert; Esc (26027-26034) is the reference; menu
dispatch (FlyAct::Run ~23542) bypasses the execute-path supersede (12135). Fix is
additive; the boundary note protects the #002 supersede-vs-Esc distinction.*
