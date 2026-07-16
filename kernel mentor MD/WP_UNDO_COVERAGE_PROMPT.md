# Coding-agent prompt — B12 / WP2.2: undo coverage (layer ops + parametric redo + offset internal-undo)

`cad_app/src/app.rs`. Three independent sub-fixes, all farzad §2. Tool-state/undo →
**[LOG]**. (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: three undo-correctness fixes (farzad Bugs §2). Anchor by symbol. Reuse the
> established model: `snapshot_doc()` (~:15320) = "push pre-op doc onto undo_stack +
> clear redo," `do_undo()` (~:15350). `UNDO_STACK_CAP` bounds both stacks.
>
> **Read first:** `kernel mentor MD/CODING_INSTRUCTION_PATH.md` → WP2.2.
>
> ---
> **FIX A — Layer operations have no undo.** In `render_layer_panel` (~:11245) the
> doc-mutating layer actions call no `snapshot_doc()`, so they're permanent:
> - **Add** layer (~:11268 `self.doc.layers.add(...)`),
> - **Delete** layer (~:11286 `self.doc.layers.remove(...)` + the dobject-layer
>   remap loop that follows),
> - **Rename** (the deferred `rename_commit` apply after the row loop),
> - **Visible / Freeze / Lock** toggles (the 👁/❄/🔒 columns), and layer **color /
>   linetype** changes (the deferred `color_change` / linetype apply).
> **Fix:** call `self.snapshot_doc()` immediately BEFORE each of these mutations
> (once per user action). Rule: snapshot before any layer-table structural or
> property change. Do NOT snapshot on a pure **active-layer selection** change (that
> just moves the "current" pointer — not an undoable edit). For the deferred
> apply-after-loop mutations (rename/color/linetype), snapshot right before the
> apply, guarded so it only fires when a change is actually pending (don't snapshot
> every frame the panel draws).
>
> ---
> **FIX B — Offset internal-undo (`u`) breaks redo + leaves selection.** The offset
> `u`/`undo` sub-command (~:4864) does `self.doc = self.undo_stack.pop()` WITHOUT
> pushing `redo_stack`, so redo is impossible after it, and it doesn't clear the
> selection. **Fix** (mirror what `do_undo` does): before `self.doc = prev`, push
> the current doc to redo with the cap:
> ```rust
> if self.redo_stack.len() >= UNDO_STACK_CAP { self.redo_stack.remove(0); }
> self.redo_stack.push(self.doc.clone());
> ```
> and after restoring, clear the selection (`self.selection.clear(); self.selected =
> None;`). **Verify** the offset flow still returns to "Select object" and can offset
> again after a `u` — if clearing the selection breaks re-picking the same source,
> keep the redo-push (the definite fix) and flag the selection question to the mentor.
>
> ---
> **FIX C — Parametric solve nukes redo on every solve (even no-ops/conflicts).**
> In the `if do_solve {` block (~:35987) the code takes `before = self.doc.clone()`
> then **unconditionally** `self.snapshot_doc()` (~:35991) — which clears redo — and
> on a conflicting just-added constraint it does `self.doc = before;
> self.undo_stack.pop();` (~:36003-36004), which removes the undo entry but does NOT
> restore the already-cleared redo. So a no-op solve or a rejected constraint
> permanently destroys redo history. **Fix — make the snapshot CONDITIONAL on an
> actual geometry change, taken AFTER the solve using the saved `before`:**
> - REMOVE the unconditional `self.snapshot_doc()` at ~:35991 and the
>   `self.undo_stack.pop()` at ~:36004.
> - Keep `let before = self.doc.clone();` and run the solve.
> - **Conflict path** (`just_added` over-defines): `self.doc = before;` (no snapshot
>   was taken → redo untouched, nothing to pop).
> - **Success path:** compute whether geometry changed —
>   `crate::param_editor::geom_signature(&self.doc) != crate::param_editor::geom_signature(&before)`
>   — and ONLY if changed, take the undo snapshot of the PRE-solve state (mirror
>   `snapshot_doc`'s cap + redo-clear, but push `before`, not the current doc):
>   ```rust
>   if self.undo_stack.len() >= UNDO_STACK_CAP { self.undo_stack.remove(0); }
>   self.undo_stack.push(before);
>   self.redo_stack.clear();
>   ```
> Net: a solve that changes nothing (or is rejected) leaves redo intact; a solve
> that moves geometry is one undoable step. (Check whether `before` is still needed
> later in the block — it's consumed by the push; clone if a later line reads it.)
>
> ---
> **Tests (`cad_app`):**
> - **A:** add a layer → `do_undo()` restores the prior layer table (layer gone);
>   rename/visibility toggle → `do_undo()` reverts it. (Drive the doc-layer mutation
>   + snapshot directly if the egui panel isn't unit-testable.)
> - **B:** apply an offset, then the offset-`u` path → assert `redo_stack` is
>   non-empty afterward (redo is now possible) and selection cleared.
> - **C:** with a non-empty `redo_stack` (do an op then `do_undo` to populate redo),
>   run a **no-op** parametric solve (geometry already satisfied) → assert
>   `redo_stack` is UNCHANGED (not cleared); then a solve that MOVES geometry →
>   assert it pushed one undo entry and cleared redo.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_app        # new tests pass; suite green
> ```
> Runtime (owner): add/rename/toggle a layer then Ctrl+Z reverts it; offset then `u`
> then Ctrl+Y redoes; a redundant parametric solve keeps redo available.
>
> **Housekeeping:** add a `KERNEL_EDITS.md` entry (tool-state/undo). Commit locally
> only — **do NOT push** unless the owner says so; `dokkandar` is **fetch-only**.
> Report back per sub-fix (A/B/C): where snapshots were placed, the offset
> selection-clear decision, the parametric conditional-snapshot restructure, and the
> test results. If any sub-fix's structure differs from the above or FIX A's panel
> has more mutation sites than listed, re-anchor and ask the kernel mentor —
> over/under-snapshotting is the failure mode (same as B11).

---

*Mentor note: verified — offset `u` (4864-4876) pops undo without redo-push/selection-
clear; layer add/delete (11268/11286) + rename/toggles in render_layer_panel don't
snapshot; parametric `do_solve` (35987) snapshots unconditionally (35991) and the
conflict path pops undo (36004) without restoring the redo it already cleared. FIX C
is the subtlest — the snapshot must move to AFTER the solve, conditional on
geom_signature change, pushing the pre-solve `before`.*
