# Coding-agent prompt — WP6.5: hatch selection-highlight fix

Paste the block below to the RUST-AutoRASM coding agent. Small, standalone,
app-layer, one file. (Authored by the kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: fix **WP6.5** — a hatch selected via window/crossing (or any multi-select
> into the basket) renders WITHOUT its selection highlight, even though it is
> selected (Del deletes it). Pointer-click select highlights it correctly. This is
> a pre-existing render/pick-parity gap surfaced by owner testing of the hatch-copy
> merge; it is NOT a merge regression.
>
> **Read first:** `kernel mentor MD/CODING_INSTRUCTION_PATH.md` → **WP6.5** (full
> diagnosis). **Anchor by nearby code, not line numbers** (app.rs drifts).
>
> **Root cause:** in the central paint loop in `cad_app/src/app.rs`, the basket
> branch — the `if` whose condition begins
> `if in_selection || is_fillet_first || is_chamfer_first || is_offset_src {` —
> renders each member with `draw_dobject` + `draw_dobject_dashed` and then
> `continue`s. A `Geom::Hatch` has no stroke outline, so those draw nothing useful,
> and the branch skips the dedicated hatch renderer `render_hatch_fill(...)` a few
> lines below (the block guarded by `if let Geom::Hatch(h) = &e.geom {`). Only the
> single-pick path — the `let color = if self.selected == Some(i) { … }` just above
> that hatch block — routes a hatch to `render_hatch_fill` in the orange highlight
> colour. `add_window_selection` sets `self.selected = None` and only pushes to
> `self.selection`, so a window-selected hatch never reaches the highlight path.
> (Del works because it reads `self.selection`.)
>
> **Fix — two minimal edits, both in that paint loop:**
> 1. On the basket-branch condition
>    (`if in_selection || is_fillet_first || is_chamfer_first || is_offset_src {`),
>    add `&& !matches!(e.geom, Geom::Hatch(_))` so a basket hatch falls THROUGH
>    instead of hitting the no-op dashed overlay. (Confirm the loop variable is
>    `e` / index `i` — match the surrounding code.)
> 2. On the highlight-colour test `let color = if self.selected == Some(i) {`,
>    change the condition to `if self.selected == Some(i) || in_selection {` so the
>    fall-through hatch is drawn by `render_hatch_fill` in the highlight colour.
>
> Do NOT touch the non-hatch basket path (they must keep the pulsing dashed
> overlay) or the pointer-select path (already correct). Optional nicety (skip
> unless trivial): give the highlighted hatch fill a pulse tint for parity — not
> required for the fix.
>
> **Build + verify:**
> ```
> cargo build --release     # 0 errors
> ```
> - Window/crossing-select a hatch (alone, and a copied one) → it now renders in
>   the selection-highlight colour.
> - Pointer-click select a hatch → still highlights (unchanged).
> - Del still removes a window-selected hatch.
> - A normal, unselected hatch still fills in its own colour (no regression).
>
> **Housekeeping:** add a `KERNEL_EDITS.md` entry (selection/render behaviour).
> Commit locally only — **do NOT push** to `origin`, and the `dokkandar` remote is
> **fetch-only, never push to it**. Report back: the two edits made, build result,
> and the four verify outcomes. If the loop variable names or branch structure
> differ from the above, re-anchor and ask the kernel mentor before guessing.

---

*Mentor note: static-verified diagnosis (app.rs:29940 basket branch vs
app.rs:29957/29972 hatch-fill path vs app.rs:7834 `self.selected = None`); the fix
preserves pointer-select and non-hatch basket rendering. Runtime highlight is
GUI-driven — owner confirms visually after the build.*
