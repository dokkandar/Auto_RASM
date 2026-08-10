# Coding-agent prompt — branch cleanup (panic hook + doc tracking)

Small housekeeping pass before the next feature batch. (Authored by the kernel
mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`) on
> branch `windows-ui-session-2026-06-20`. Quick cleanup before the command-hijack
> batch.
>
> **1. Remove the temporary panic hook from `cad_app/src/main.rs`.** You added it
> while chasing the earlier hang; it only logs `panic_log.txt` on a panic, and a
> hang never panics, so it serves no purpose now. Delete the hook and any imports /
> helpers that existed only for it (`std::panic`, `std::fs`, the log-writing
> closure) so `main.rs` is back to the plain eframe launch with no unused-import
> warnings. If crash logging is ever wanted, it belongs in `dbg_recorder`, not an
> ad-hoc `main.rs` hook — do NOT re-add it here.
>
> **2. Git-track the `kernel mentor MD/` folder.** The kernel mentor's review trail
> — `CODING_INSTRUCTION_PATH.md` (the roadmap you work FROM), `KERNEL_REVIEW_FINDINGS.md`,
> `FARZAD_REPORTS_EVALUATION.md`, `DOKKANDAR_MERGE_SPEC.md`, and the `*_PROMPT.md`
> handoffs — currently lives only in the working tree, so it would be lost on a
> fresh clone or a branch merge. Add and commit the whole `kernel mentor MD/` folder
> so it persists alongside `coding agent md/`. Check for a `.gitignore` rule that
> might be excluding it and adjust if needed. **Do not edit the contents** of any
> file in that folder — it is the mentor's; only `git add` it as-is.
>
> **3. Ignore runtime crash artifacts.** Add `crashlog.txt` and `panic_log.txt` to
> `.gitignore` (runtime artifacts, must never be committed). Leave the existing
> untracked `crashlog.txt` and the `farzad/` folder alone (do not commit them).
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors, no new warnings from the main.rs change
> git status                   # kernel mentor MD/ now tracked; crashlog.txt/panic_log.txt ignored
> ```
>
> **Commit + push:** one small cleanup commit (owner has authorized pushing this
> branch to **origin**). **Do NOT push to `dokkandar` (fetch-only).** Refresh
> `PROJECT_REVIEW.md` per the standing after-push rule and include it in the push.
> No `KERNEL_EDITS.md` entry needed (this touches neither the parser nor
> tool-state). Report back: what was removed from `main.rs`, that `kernel mentor MD/`
> is now tracked, and the build/status results.

---

*Mentor note: I did not author `main.rs` and cannot verify the hook's exact shape —
remove it and any now-unused imports it introduced. The `kernel mentor MD/` files
are mine; add them verbatim, don't edit.*
