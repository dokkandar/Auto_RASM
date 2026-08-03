# PLOT MENU — as-built design + handoff

> **One file per menu.** Living, as-built spec for the **Plot** dialog. Single
> hand-off artifact for the UI mentor — update THIS file on any Plot-dialog
> change. Design authority: `kernel mentor MD/PRINT_PLOT_MENTOR.md §5` + the
> owner-approved two-column mockup.

- **Status:** Section C-1 shipped; owner-approved layout (rebuilt to match the
  mockup faithfully). Follow-ups: C-1b (live preview render), C-2 (printer,
  presets, copies, upside-down). Known gap: dimensions are skipped in the plot.
- **Code:** `cad_app/src/app.rs::render_plot_dialog` (+ `run_plot`,
  `plot_fit_units_per_mm`, `plot_preview_paint`). Pipeline: `cad_plot::plot`.
  Command: `cad_kernel::Command::Plot` (`plot` / `print` / Ctrl+P). KERNEL_EDITS
  #072.

---

## 1. Entry points
- Command `plot` / `print`; **Ctrl+P** (Ctrl+Shift+P is the command palette).
- **File ▸ Plot…** menu row (next to Plot Style Table…).
- Read-only on the doc: no mutation, no undo. Just writes a PDF.

## 2. Window & chrome
- Standalone floating `egui::Window`, DIALOG_STANDARD chrome (same as the Layer
  menu / plotstyle editor): `title_bar(false)`, `SURFACE_1`/12px/`BORDER` frame,
  header band titled **"Plot"** + owner Close-× glyph.
- **Fixed 724px width, hugs content height** (`resizable(false)`).
- Two columns split by a vertical hairline divider.

## 3. Design language (must match across all fields)
- Section headers: **UPPERCASE**, `COLUMN_HEADER` colour, 11px strong, with a
  hairline **separation line above** each section (except the first).
- **One field-box style** for every dropdown = the Inspector's exact primitive
  `pp_box`: **24px tall** (`PP_ROW_H = CONTROL_H`), radius 4 (`radius::SM`),
  surface-0 fill, 1px border (→ `ACCENT` on hover), 8px pad (`INPUT_PAD`),
  `body()` 13px text, `pp_arrow` chevron; opens `egui::popup_below_widget`.
  Numeric fields use `pp_num_field` (frameless mono-12). MUST match the
  Inspector box height/font — do NOT hand-roll a taller box, and do NOT mix egui
  `ComboBox` (both were drift bugs).
- **Checkboxes** (`check` helper): 16px cyan filled square + white checkmark when
  on; muted outline when off; greyed for N/A.
- **Icon buttons** (`icon_btn`): 32px bordered square with a drawn glyph
  (sliders / save / pencil).
- Aligned **label column (70px)** + control column across every row.
- egui `Frame::show` inherits the parent layout — each column's content MUST be
  wrapped in `ui.vertical(...)` or it lays out horizontally and blows the width.

## 4. LEFT column
- **DESTINATION**: Printer `PDF (cad_plot)` (+ greyed sliders icon — printers =
  C-2); Preset `<None>` greyed (+ save icon, C-2); ☑ **Plot to file** (fixed on)
  + cyan **PDF options…** link → opens the output-path file dialog.
- **AREA & SCALE**: **What to plot** `Extents / Window / Display`; when Window →
  a **Pick window <** button parks the dialog and the user **drags a rubber-band**
  on the canvas (`plot_win_pick`). During the pick the canvas is **locked**
  (`canvas_locked |= plot_win_pick != 0`) so it does NOT select dobjects; a red
  rubber-band previews the region, drag-release commits `plot_window` + sets area
  = Window + unparks the dialog. The window shows as a **red rect in the preview
  pane**. (Re-running `plot` and Esc both reset `plot_win_pick` so it can never
  stay parked.) **☑ Fit to paper** shows a live
  `1 mm = N units` readout (`plot_fit_units_per_mm`); unchecked → editable 1:N.
  **☐ Center the plot** + X/Y mm boxes (greyed when centred).
- **PEN & QUALITY**: **Plot style** = the doc's `PlotStyleTable` (popup with
  "Load .pst…") + pencil icon → opens the Plot Style Table editor. **Quality /
  DPI / Shade plot** greyed (N/A for vector PDF).
- **OPTIONS** (2-col): ☑ Object lineweights, ☑ Plot styles, ☑/☐ Scale
  lineweights (default off = physical-mm ruling); Transparency / Plot stamp /
  Plot in background greyed (C-2).

## 5. RIGHT column
- **PREVIEW · A4 · W×H mm** — `plot_preview_paint`: the sheet (with mm dimension
  labels), the printable margin, the drawing-extents footprint, and the picked
  window (red). *C-1b:* render the actual geometry into the sheet.
- **ORIENTATION** — big Portrait / Landscape buttons (accent when selected).
- ☐ Upside-down (C-2). **COPIES** −/1/+ greyed (C-2).
- **PAPER SIZE** — A4…A0 / Letter dropdown.
- **Preview** button greyed (C-1b).

## 6. Footer
Cyan **Apply to layout** link (C-2, no-op) · **Cancel** · accent **Plot**.

## 7. Plot action (`run_plot`)
Builds `PlotConfig` from the dialog (paper/orientation/area/scale/offset/
margins). "Scale lineweights" off → `lw_scale = 1.0` (physical mm); on →
`paper_mm/model` for Ratio. "Plot object lineweights" off → hairline. Table =
`doc.plot_styles` if "Plot with plot styles", else a default table. Calls
`cad_plot::plot(&doc, table, &cfg)`; reports the written path + size + skipped-
dim count in history.

## 8. Deferred / open
- Dimensions are skipped by `cad_plot` (reported in the plot summary) — close in
  a later pass.
- C-1b: live preview render + paper thumbnail into the PREVIEW pane.
- C-2: system printer target, page-setup presets, copies, upside-down.
