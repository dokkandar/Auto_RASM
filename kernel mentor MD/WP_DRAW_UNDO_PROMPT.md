# Coding-agent prompt — B11 / WP1.9: per-command undo for drawing tools

`cad_app/src/app.rs`. Command-line/tool-state adjacent → **[LOG]**. (Kernel
mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: drawing tools currently commit with NO undo snapshot, so drawing several
> objects and pressing Ctrl+Z reverts ALL of them back to some earlier unrelated
> snapshot. Give each drawing operation its own undo entry. Farzad Bugs §2, P0.
>
> **Read first:** `kernel mentor MD/CODING_INSTRUCTION_PATH.md` → WP1.9. Anchor by
> symbol.
>
> **How undo works (verified):** `snapshot_doc()` (~app.rs:15320) clones the doc
> onto `undo_stack` and clears `redo_stack`; `do_undo()` (~:15350) pops it back.
> The convention (used by every modify op — e.g. `apply_offset` ~:18070,
> `apply_join` ~:19526) is: **call `snapshot_doc()` ONCE at the START of an
> operation, before mutating.** Drawing tools skip this — `add_dobject` (~:19932,
> the interactive draw commit) does NOT snapshot. That is the whole bug.
>
> **DESIGN — per-command undo (AutoCAD-like). Snapshot ONCE per drawing operation,
> at its start. Do NOT snapshot inside `add_dobject`.** Why not in `add_dobject`:
> LINE commits each segment via a separate `add_dobject` call, so snapshotting there
> would give per-*segment* undo AND orphan snapshots against the mid-draw "U"
> (`command_internal_undo`, ~:3364, which edits pre-commit state, not `undo_stack`).
> Placement rules:
> - **Single-object draws** (circle / rectangle / arc / ellipse / ellipse-arc /
>   point / text / dimension / spline / polyline / insert-block): call
>   `snapshot_doc()` immediately BEFORE the `add_dobject(...)` that commits the
>   finished object. (These are the `add_dobject` call sites around ~:20666-21024,
>   ~:17144, ~:17741/17765, ~:4187, ~:5105, etc. — one snapshot per finished
>   object.)
> - **LINE (chained, multi-segment):** snapshot ONLY when a fresh chain STARTS —
>   the spot where `line_chain_start` is set on the first click
>   (`if self.tool == Tool::Line && self.pending.is_empty() { self.line_chain_start
>   = Some(click_world); }`, ~:29632). Snapshot there, and do NOT snapshot on the
>   subsequent per-segment `add_dobject` commits. Result: one Ctrl+Z undoes the
>   whole line; mid-draw "U" still steps back segments via `command_internal_undo`.
> - **Hatch: do NOT add a snapshot** — it already manages its own undo (the
>   `undo_stack.push` at ~:7235 / ~:9169 and the confirm-promote path, KERNEL_EDITS
>   #021). Leave `hatch_confirm_add_dobject` and the hatch worker alone.
>
> **To avoid touching ~20 call sites by hand, prefer a small helper:** add
> `fn add_dobject_undoable(&mut self, geom: Geom, origin: &str) { self.snapshot_doc();
> self.add_dobject(geom, origin); }` and switch the SINGLE-object draw commits to
> it. Keep plain `add_dobject` for: the LINE per-segment commits (LINE snapshots at
> chain-start instead), and anything hatch-related. This keeps the change auditable.
> (If a cleaner placement fits the code better, use it — the invariant is "exactly
> one snapshot per finished drawing operation, taken before the first mutation, and
> never during a LINE chain after its first segment.")
>
> **Coexistence to preserve (don't break these):**
> - Mid-draw "U" (`command_internal_undo`) must still step back pline/spline
>   vertices and circle-flow points — it's unchanged (pre-commit state only).
> - `supersede`/Esc keep committing an in-progress PLINE/SPLINE draft; that commit
>   should still be one undoable operation.
> - `snapshot_doc` clears `redo_stack` — correct; a fresh draw diverges history.
>
> **Tests (`cad_app`) — these PIN the granularity, which is the real spec:**
> - Draw 3 circles → 3 × Ctrl+Z removes them **one at a time** (doc goes 3→2→1→0).
> - Draw a **multi-segment LINE** (≥3 segments) → **one** Ctrl+Z removes the WHOLE
>   line (not one segment).
> - Draw a polyline (multi-vertex) → **one** Ctrl+Z removes it.
> - A draw after some modify ops: Ctrl+Z removes only the last drawn object, not the
>   modify result.
> Drive these through the same entry points the tools use (or the smallest testable
> commit path). If a full interactive path is hard to unit-test, test the helper +
> the LINE chain-start snapshot placement directly and say so.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_app        # new undo-granularity tests pass; suite green
> ```
> Runtime (owner will confirm): draw several shapes and a multi-segment line; Ctrl+Z
> removes one shape per press and the whole line in one press.
>
> **Housekeeping:** add a `KERNEL_EDITS.md` entry (tool-state / undo). Commit
> locally only — **do NOT push** unless the owner says so; `dokkandar` is
> **fetch-only**. Report back: where you placed the snapshots (single-object helper
> vs LINE chain-start), that hatch was left alone, and the granularity test results.
> If a draw path's structure makes the "one snapshot per operation" rule awkward,
> STOP and ask the kernel mentor rather than guessing — over/under-snapshotting is
> the failure mode here.
>
> **Note (design choice, default chosen):** per-command undo (one Ctrl+Z = the whole
> LINE) is the AutoCAD default and what this spec implements. If the owner later
> wants per-segment LINE undo, that's a small variant (snapshot per segment) — flag
> it, don't build both.

---

*Mentor note: verified the undo model (snapshot_doc 15320 / do_undo 15350), that
`add_dobject` (19932) doesn't snapshot, that LINE sets `line_chain_start` on the
first click (~29632) and commits segments via per-click `add_dobject`, and that
`command_internal_undo` (3364) is pre-commit only. The snapshot-at-operation-start
design gives per-command undo and coexists with the internal "U". Hatch already
snapshots (7235/9169) — must not be double-counted.*
