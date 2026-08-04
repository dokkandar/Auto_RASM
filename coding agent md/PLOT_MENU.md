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
- **Flow (owner-set):** press **Plot** → the **Save dialog** opens (choose the
  folder + file name, Format = **PDF (\*.pdf)**) → the PDF is written → it **opens
  in the OS default viewer**. There is no standalone Browse button.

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
  + muted hint "choose folder + name on Plot" (the folder/file name is chosen in
  the Save dialog that opens when you press **Plot** — no standalone Browse).
- **AREA & SCALE**: **What to plot** `Extents / Window / Display`; when Window →
  a **Pick window <** button parks the dialog and the user **drags a rubber-band**
  on the canvas (`plot_win_pick`). During the pick the canvas is **locked**
  (`canvas_locked |= plot_win_pick != 0`) so it does NOT select dobjects; a red
  rubber-band previews the region, drag-release commits `plot_window` + sets area
  = Window + unparks the dialog. The window shows as a **red rect in the preview
  pane**. (Re-running `plot` and Esc both reset `plot_win_pick` so it can never
  stay parked.) **☑ Fit to paper** shows a live `1 <unit> = N units` readout
  (`plot_fit_units_per_mm × unit`); unchecked → editable ratio. **Unit selector
  (mm / inch, default mm)** — a dropdown on the paper side of the scale
  (`plot_unit_inch`); it drives the Fit readout, the ratio's paper side
  (`PlotScale::Ratio.paper_mm`), and the X/Y offset units (× 25.4 when inch).
  **☐ Center the plot** + X/Y offset boxes (in the chosen unit; greyed when
  centred).
- **PEN & QUALITY**: **Plot style** = the doc's `PlotStyleTable` (popup with
  "Load .pst…") + pencil icon → opens the Plot Style Table editor. **Quality /
  DPI / Shade plot** greyed (N/A for vector PDF).
- **OPTIONS** (2-col): ☑ Object lineweights, ☑ Plot styles, ☑/☐ Scale
  lineweights (default off = physical-mm ruling); Transparency / Plot stamp /
  Plot in background greyed (C-2).

## 5. RIGHT column
- **PREVIEW · A4 · W×H mm** — `plot_preview_paint`: the sheet, the printable
  margin, and a **LIVE render of the actual geometry**. It builds the REAL plot
  scene (`cad_plot::build_scene` with the SAME `plot_config` run_plot uses) and
  draws every `Prim` (Stroke / Fill / Tris) into the sheet — so the pane shows
  exactly what will print, honouring area / scale / centre / offset / unit / plot
  styles. Stroke widths are floored to ~0.6px so hairlines stay visible. Width
  label horizontal under the sheet; **height label rotated 90° (reads
  bottom-to-top) with a `mm` suffix** (`epaint::TextShape` `angle`). *(The
  separate greyed "Preview" button is gone — the pane is always live.)*
- **ORIENTATION** — big Portrait / Landscape buttons (accent when selected).
- ☐ Upside-down (C-2). **COPIES** −/1/+ greyed (C-2).
- **PAPER SIZE** — A4…A0 / Letter dropdown; **each entry shows its mm dimensions**
  (`A4    210 × 297 mm`).
- **Preview** button greyed (C-1b).

## 6. Footer
Cyan **Apply to layout** link (C-2, no-op) · **Cancel** · accent **Plot**.

## 7. Plot action (`plot_config` + `run_plot`)
`plot_config(output)` builds the `PlotConfig` from the dialog (paper/orientation/
area/scale/offset/lw_scale/margins) and is **shared by `run_plot` AND the live
preview** so they can't diverge. "Scale lineweights" off → `lw_scale = 1.0`
(physical mm); on → `paper_mm/model` for Ratio. "Plot object lineweights" off →
hairline. Table = `doc.plot_styles` if "Plot with plot styles", else a default
table. The chosen **unit** (mm/inch) sets `Ratio.paper_mm` (1.0 / 25.4) and
multiplies the X/Y offset. `run_plot` calls `cad_plot::plot(&doc, table, &cfg)`;
on success it reports the path + size + skipped-dim count **and opens the PDF in
the OS default viewer** (`open_in_viewer`: `explorer` / `open` / `xdg-open`). **On
a write error where the target PDF is open in another program / read-only**
(`PlotError::Io`, kind `PermissionDenied` or OS error 32/5) it prints a short,
actionable line instead of the raw OS error.

> **Empty-PDF fix (cad_plot `emit.rs`):** a plot width of 0 (the common case when
> layers default to lineweight 0 / "Default") used to emit PDF thickness 0, which
> many viewers render invisibly → a blank-looking plot. The stroke is now floored
> to **`MIN_STROKE_MM = 0.13`** (≈ AutoCAD's thinnest real pen) so geometry always
> shows. The scene-level `width_mm` is unchanged (physical-mm invariant intact).

> **Command-bar note (all commands):** the history log now truncates each line to
> the bar width on ONE line (elided with `…`, `TextWrapMode::Truncate`) so a long
> reject line (e.g. a plot write error) can never overrun the box or wrap to
> multiple lines. Lives in `command_bar_body`.

## 8. Deferred / open
- Dimensions are skipped by `cad_plot` (reported in the plot summary) — close in
  a later pass.
- ✅ C-1b live preview render — DONE (the pane renders the real scene, §5).
- The preview rebuilds the scene each paint frame; fine for normal drawings, but
  cache it (keyed on the dialog params + a doc revision) if it ever lags on very
  large / text-heavy docs.
- C-2: system printer target, page-setup presets, copies, upside-down.
