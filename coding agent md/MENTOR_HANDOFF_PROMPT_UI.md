# UI-mentor handoff prompt — 2026-08-04 (COMPLETE handoff: all un-reconciled menus)

Paste the block below into the **UI mentor** session (owner of `mentor MD/`). It
hands over the single consolidated reconciliation doc + the full set of per-menu
as-built MDs, and asks the mentor to **reconcile their `mentor MD/` specs to the
shipped reality** — not to re-open the designs. Two owner-facing questions were
already **resolved by the owner** (rail name-tip, Specs-rail Phase 2) and are
baked into the ask. Kernel/IO touches belong to the kernel/arch mentor — see
`MENTOR_HANDOFF_PROMPT.md`.

---

You are the UI-design mentor for RUST-AutoRASM (you own the `mentor MD/`
`*_MENTOR.md` docs). The coding-agent session has assembled a **complete
reconciliation hand-off** for every menu that was built from your specs but never
sent back for reconciliation. Everything below is **built + owner-verified UI** on
branch `windows-ui-session-2026-06-20`, in **local commits, intentionally
UNPUSHED** (owner verifies before any push; `dokkandar`/`factory` are fetch-only).
Treat each menu as **final/done, not a proposal** — please **reconcile your
`mentor MD/` docs to it**, not the other way around.

**Read first — the master doc:**
- **`coding agent md/UI_MENTOR_HANDOFF_2026-08-04.md`** — one document indexing
  every menu, its as-built `*_MENU.md`, its `*_MENTOR.md` spec, and a concise
  **per-menu delta list**. Start here; it links out to the detail.

**The per-menu as-built MDs (ground truth for each menu — the delta detail lives
here):**
- `LAYER_MENU.md`, `INSPECTOR_MENU.md`, `HATCH_MENU.md`, `RAILS_MENU.md`
  (Draw/Modify/Canvas), `MENUS_MENU.md` (dropdowns + method-access + palette),
  `SPECS_RAIL_MENU.md`, `POINT_STYLE_MENU.md`, `PLOTSTYLE_EDITOR_MENU.md`,
  `PLOT_MENU.md`, `ARRAY_MENU.md`, `DIVMEASURE_MENU.md`.

**Process rule to adopt (owner-set 2026-08-03):**
> **One MD per menu.** Every menu/dialog has ONE living **as-built** MD in
> `coding agent md/` (`<MENU>_MENU.md`). The coding agent updates that same file
> on any change; it is your hand-off artifact. Please bless this convention.

## What we'd like from you
1. **Reconcile** each `*_MENTOR.md` to its `*_MENU.md`. The handoff doc's §2–§10
   list the concrete deltas per menu (Layer width/new-not-current/lineweight-0/
   greyed-lock/snowflake; Inspector muted-token + Line/Circle-only geometry;
   Hatch dropped-checkbox + removed-confirm-panel; rail tool-set additions;
   menu-system anchor/raise + hover-sliver + un-unified rail flyout; Plot-Style
   editor still on stock egui widgets; Plot dialog 724px two-column). Divergences
   are the design now — adopt the owner-driven ones.
2. **Adopt** the two coding-agent-originated dialogs that have **no** mentor spec
   — `ARRAY_MENU.md` and `DIVMEASURE_MENU.md` — into `mentor MD/` (handoff §11).
3. **Codify the 24px `pp_box` field standard** in `DIALOG_STANDARD_MENTOR` (§3
   already says height 24 — please pin the shipped primitive **names** + the
   rule): every dialog field = **`pp_box`** (24px, surface-0, radius 4, unclipped
   1px border → accent on hover, 8px pad, 13px body, `pp_arrow`); numeric =
   **`pp_num_field`** (frameless Mono 12); checkbox = cyan square + white check.
   Never hand-roll a taller box; never mix egui `ComboBox` (both were real drift
   bugs). **The Plot Style editor still violates this** and is the open exception
   scheduled for a sweep.

## Two owner decisions to reconcile INTO your specs (already settled 2026-08-04)
- **Draw/Modify rail name-tip = a tooltip BELOW the glyph** (inverted light
  tooltip, anchored under the band). This is the owner's final call — your
  2026-07-12 "keep the dark tip, right-anchored; inversion dropped" note is
  **superseded**. Reconcile `DRAW_RAIL_MENTOR` + `MODIFY_RAIL_MENTOR` to it.
- **Specs-rail, no selection: Linetype/Pen set the current-spec defaults, NOT the
  active layer.** Owner: *"reject editing the layer; only new-draw dobjects adopt
  the current specs."* The boxes will write `current_linetype`/`current_lineweight`
  (mirroring the Color box's `current_color`). This **agrees with your
  `SPEC_RAIL_MENTOR §11` Phase-2 intent** — keep §11, and note the
  active-layer-editing as-built is a scheduled fix, not the target design.

## Not for you this batch (kernel/arch mentor)
The 12-prop `PlotStyle` kernel model, `plot_width_mm`, `cad_plot::plot`, RSM v12
section, `.pst` I/O, and the `plot`/`plotstyle` parser commands (KERNEL_EDITS
#071/#072). Those go to the kernel/arch mentor via `MENTOR_HANDOFF_PROMPT.md`.

## Optional polish pass (welcome, not required)
The layouts are owner-approved, but flag any spacing / label / hierarchy you'd
refine — especially before the plot C-1b preview work and the Plot-Style-editor
`pp_box` sweep.
