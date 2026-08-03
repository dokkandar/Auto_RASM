# UI-mentor handoff prompt — 2026-08-03 (PRINT/PLOT UI: Plot Style editor + Plot dialog, SHIPPED local)

Paste the block below into the **UI mentor** session (owner of `mentor MD/`). It
frames this batch as **built + owner-verified UI** (local commits, not yet pushed —
owner verifies before any push; dokkandar/factory fetch-only) and asks the UI
mentor to **reconcile the `mentor MD/` design docs to it** — not to re-open the
designs. The kernel/IO touches (kernel `plotstyle` model, RSM v12, parser
commands) belong to the kernel/arch mentor, not you — see `MENTOR_HANDOFF_PROMPT.md`.

---

You are the UI-design mentor for RUST-AutoRASM (you own the `mentor MD/`
`*_MENTOR.md` docs). The coding-agent session has **built and owner-verified** the
PRINT/PLOT UI below on branch `windows-ui-session-2026-06-20` (**local commits
`825c8d7..6f47d5b`, intentionally UNPUSHED**). Treat it as **final/done, not a
proposal** — reconcile your `mentor MD/` docs to the shipped reality.

**Read first (coding-agent side = source of truth for what shipped):**
- **NEW per-menu as-built docs** — `coding agent md/PLOT_MENU.md`,
  `LAYER_MENU.md`, `ARRAY_MENU.md`, `DIVMEASURE_MENU.md`. These are the ground
  truth for each menu's shipped design.
- `coding agent md/PROJECT_REVIEW.md` — top banner `2026-08-03 — SESSION END`.
- Joint spec with the kernel mentor: `kernel mentor MD/PRINT_PLOT_MENTOR.md`
  `§5` (Plot dialog) + `§8` (editor). The Layer/Text/Hatch dialogs already have
  `*_MENTOR.md`.

**New process rule you should adopt (owner-set 2026-08-03):**
> **One MD per menu.** Every menu/dialog now has ONE living as-built MD in
> `coding agent md/` (`<MENU>_MENU.md`). The coding agent updates that same file
> on any change; it is the hand-off artifact for you. Please review each and
> fold anything design-worthy into your `mentor MD/` authority.

---

## Shipped UI — now the ground truth

### 1. Plot Style Table Editor (CTB) — code `render_plot_style_editor`
Standalone floating window on DIALOG_STANDARD chrome (header band + owner
Close-× glyph, like the Layer Manager). **Three tabs: General · Table View ·
Form View.**
- **Form View** — left 255-color list (ACI swatches, **multi-select**: click /
  Shift = add-range / Ctrl = toggle / Alt = deselect; Ctrl+A = all; Shift+End /
  Home = extend); right = the **12 CTB properties** panel; edits apply to every
  selected color; mixed = `*Varies*`; **store-only** fields (§1a: Dither / Pen# /
  Virtual pen / Adaptive / Fill) tagged.
- **Table View** — rows = the 12 properties, cols = 255 colors (virtualized
  horizontal grid); pinned per-row editor sets the property across the selected
  column range.
- **Shared editor** — the 12 per-property controls are ONE helper
  (`plotprop_editor`) used by BOTH views so they can't drift.
- **General** — name / type / editable Description / global-LT-scale + percent.
- **Edit Lineweights** — edits the mm ladder (list + Edit + Sort + mm/inch).
- Opened by `plotstyle` / `pst` command and **File ▸ Plot Style Table…**.

### 2. Plot dialog — `PLOT_MENU.md` (owner-approved mockup, iterated to match)
Standalone floating window, DIALOG_STANDARD chrome, header **"Plot"** + Close-×.
**Fixed 724px width, two columns** split by a vertical hairline. Opened by
`plot` / `print` / **Ctrl+P** and **File ▸ Plot…**.
- **UPPERCASE section headers** (DESTINATION / AREA & SCALE / PEN & QUALITY /
  OPTIONS / PREVIEW / ORIENTATION / COPIES / PAPER SIZE), each with a **hairline
  separation line above**.
- **RIGHT = paper preview** (`plot_preview_paint`): the sheet with its mm
  dimensions, printable margin, drawing-extents footprint, and the picked window
  in red; big Portrait/Landscape buttons; paper-size dropdown.
- Greyed-but-present (honest "not yet"): Printer settings, Preset, Quality/DPI,
  Shade plot, Transparency, Plot stamp, Plot in background, Upside-down, Copies,
  Preview button, Apply-to-layout. Live: area / scale / offset / table / options.

### 3. ★ Field-box standard = Inspector parity (please codify in `DIALOG_STANDARD_MENTOR`)
The owner flagged that dialog dropdowns must match the **Inspector's** field box.
The Plot dialog now uses the SAME primitives everywhere:
- **`pp_box`** — **24px tall** (`PP_ROW_H = theme::space::CONTROL_H`), radius 4
  (`radius::SM`), surface-0 fill, 1px border (→ ACCENT on hover), **8px pad**
  (`INPUT_PAD`), **`body()` 13px** text, `pp_arrow` chevron.
- **`pp_num_field`** — the numeric variant (frameless **mono-12** DragValue).
- **Rule to document:** every dialog field/dropdown uses `pp_box`/`pp_num_field`
  (24px). Do NOT hand-roll a taller box (the first Plot pass shipped 32px and was
  rejected) and do NOT mix egui `ComboBox` (inconsistent shape). Checkboxes =
  cyan filled square + white check.

### 4. Plot "Window" area pick = rubber-band, NOT a selection
Picking the plot Window **drags a red rubber-band** on the canvas; the canvas is
locked so it does **not** select dobjects; drag-release commits the region
(shown red in the preview pane) and reopens the parked dialog. (Owner-reported:
the old version selected objects and left the dialog stuck.)

---

## What we'd like from you
1. **Reconcile** `PRINT_PLOT_MENTOR.md §5` (Plot dialog) + `§8` (editor) to the
   shipped `PLOT_MENU.md` / editor — treat divergences as the design now.
2. **Codify the 24px `pp_box` field standard** in `DIALOG_STANDARD_MENTOR` (or
   wherever the shared dialog spec lives) so no future dialog drifts to a
   different box height/font again.
3. **Bless the "one MD per menu" convention** and skim `LAYER_MENU` /
   `ARRAY_MENU` / `DIVMEASURE_MENU` for anything to lift into `mentor MD/`.
4. Flag any spacing / label / hierarchy you'd change — the layout is owner-
   approved but your polish pass is welcome before the C-1b preview work.

**Not for you this batch (kernel/arch mentor):** the 12-prop `PlotStyle` kernel
model, `plot_width_mm`, `cad_plot::plot`, RSM v12 section, `.pst` I/O, and the
`plot`/`plotstyle` parser commands (logged in `KERNEL_EDITS.md` #071/#072).

---

## Verify (owner-facing, already done this session)
- `plotstyle` → editor opens; set Color 1 → 0.70mm + Black, Color 3 → 0.13mm;
  multi-select 1..7 → 0.25mm in one action; Table View bulk-set a row; Edit
  Lineweights adds a value; Save As `.pst` + reload identical; RSM round-trips.
- `plot` / Ctrl+P → two-column dialog; paper A4, Extents, Fit → **Plot** writes a
  PDF (red thick / green thin per pens; Fit vs 1:100 identical stroke mm);
  Window pick drags a rubber-band (no selection) and previews the region.
