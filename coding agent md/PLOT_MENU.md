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
> **Parent-linked positioning (owner 2026-08-05):** two rules —
> - **§2a — main Plot dialog:** opens at the **canvas centre, fully INSIDE the
>   canvas** (never over the category bar / rails). If the box is **taller than the
>   canvas its height is CAPPED to the canvas** (`max_height = canvas_h − 20`) and
>   the **body SCROLLS** (`Window::vscroll(true)`) — this is what keeps it off the
>   category bar (a too-tall box used to overflow upward, and the always-on-top
>   rail then showed through, reading as "transparent"). `clamp_center_in` uses the
>   **capped** height so the whole box fits. Draggable; remembers a dragged
>   position within the session.
> - **§2b — every sub-menu LOCKS to its PARENT's exact top-left (opens in the SAME
>   position as the current menu), not the canvas centre:** the **Plot Style
>   editor** + **Print-preview** lock to the **Plot dialog** (`plot_dialog_rect`);
>   **Edit Lineweights** locks to the **editor** (`plotstyle_editor_rect`). Because
>   parents are draggable, the child gets a **FRESH egui window Id on every open**
>   (`Id::new((base_id, open_seq))`, seq bumped once per open) so egui holds **no
>   remembered position** and `default_pos(parent.min)` (LEFT_TOP pivot) **always
>   wins**; within one open the Id is stable so the child stays freely draggable.
>   `place_child(win, base_id, seq, parent_rect, canvas)`. **NB — `Window::current_pos`
>   was tried first and does NOT override a stale remembered position (a reopened
>   editor kept its old spot); the fresh-Id approach is the fix.** Side effect:
>   transient egui widget state in the child (scroll offset, focus) resets per open
>   — fine; the tab (`plotstyle_tab`), selection, and description live in self/doc,
>   so they persist. With no parent (opened straight from a menu) the child centres
>   on the canvas. Open-transition detected by `prev_*_open` trackers; each dialog
>   captures its rendered rect (`plot_dialog_rect` / `plotstyle_editor_rect`) for
>   the next child in the stack. Menu-stack still means one shows at a time.
> - **Not yet parent-linked (shared components, follow-up):** the `.pst` Save/Load
>   file dialog (generic `render_file_dialog`) and the ACI colour picker (its own
>   next-to-swatch rule) still centre on the canvas — flag if they should follow §2b.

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
  (`canvas_locked |= plot_win_pick != 0`) so it does NOT select dobjects; **only
  the red plot rubber-band shows** — the normal blue/green selection marquee is
  suppressed while `plot_win_pick != 0` (was drawing both). Drag-release commits
  `plot_window` + sets area = Window + unparks the dialog. (Re-running `plot` and
  Esc both reset `plot_win_pick` so it can never stay parked.) **Only geometry
  INSIDE the window is plotted** — `cad_plot` clips every primitive to the window
  rect (Liang-Barsky strokes, Sutherland-Hodgman fills). **☑ Fit to paper** shows a live `1 <unit> = N units` readout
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
- **PREVIEW · A4 · W×H mm** — `plot_preview_paint(.., full=false)`: the sheet, the
  printable margin, and a **single red footprint rectangle** = the plotted area's
  proportion + position on the paper (placed like the real plot; **nothing
  rendered inside** — this pane is the paper-layout indicator, not the content
  preview). Width label horizontal under the sheet; **height label rotated 90°
  (reads bottom-to-top) with a `mm` suffix** (`epaint::TextShape` `angle`).
- **ORIENTATION** — big Portrait / Landscape buttons (accent when selected).
- ☐ Upside-down (C-2). **COPIES** −/1/+ greyed (C-2).
- **PAPER SIZE** — A4…A0 / Letter dropdown; **each entry shows its mm dimensions**
  (`A4    210 × 297 mm`).
- **Preview** button → opens the **Print-preview window** (`render_plot_preview_
  window`): `plot_preview_paint(.., full=true)` renders the **real plotted output**
  — geometry with pens, **linetype dashes**, and the window clip — exactly as it
  will print, with a **Confirm — Plot** button (→ the Save+write+open flow) and
  Close. The button lives in **AREA & SCALE next to "Pick window <"** (owner rule);
  for Extents/Display it sits on the row below What-to-plot. (The small pane in
  the RIGHT column is only the paper-layout footprint.)

## 5b. Preview window (`render_plot_preview_window`)
Standalone floating window (DIALOG_STANDARD chrome, "Print preview · <paper> ·
W×H mm" + Close-×). Large resizable preview box drawn by
`plot_preview_paint(full=true)` — the SAME `cad_plot::build_scene` the PDF uses,
so what you see is what prints (pens, dashed linetypes, window clip). Footer:
muted "This is exactly what will print." + **Close** + accent **Confirm — Plot**.
Confirm closes the window and runs the plot flow (choose file → write → open).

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

> **Lineweight accuracy / "0.00 == 0.25" survey (cad_plot `scene.rs`):** the
> kernel resolves `Lineweight::Default` (and ByLayer→a non-Custom layer) to
> `DEFAULT_LINEWEIGHT_MM = 0.25`, but the UI shows those as **0.00** — so a "0.00"
> object and an explicit **0.25** object plotted at the SAME 0.25 mm. Fixed in the
> plot's `width_mm`/`object_width_mm`: a **0.00 / Default width → a thin
> `DEFAULT_PLOT_MM = 0.1 mm`** line (owner rule), while explicit `Custom` widths
> print **exactly** (0.25 → 0.25, 0.50 → 0.50). Fixed-pen (`PlotWidth::Fixed`)
> still wins. So 0.00 (0.1 mm) and 0.25 are now clearly distinct. Local to
> cad_plot — the kernel `resolve_lineweight` / canvas are untouched (the
> underlying kernel `DEFAULT_LINEWEIGHT_MM=0.25` vs UI-0.00 mismatch is noted for
> the kernel mentor). Tests: `default_width_plots_thin_and_distinct_from_025`.
> **Emit floor** (`emit.rs`): `MIN_STROKE_MM = 0.05` — below the 0.1 default so it
> never lifts a real width; only keeps near-zero (hairline / scaled-down) strokes
> visible. PDF thickness = `mm × 72/25.4` pt (the `w` operator, points).

> **Linetype dashes (cad_plot `scene.rs` + `emit.rs`):** each `Prim::Stroke` now
> carries a `dash_mm` pattern resolved from the object's linetype (falling back to
> the layer's), in paper mm = world dash × plot-scale × the object's
> `linetype_scale`. `emit` sets a printpdf `LineDashPattern` per stroke (empty =
> solid, which also resets any prior dash); the preview uses `Shape::dashed_line`.
> So a dashed linetype prints/previews dashed (was solid).

> **Window clip (cad_plot `scene.rs`):** for `PlotArea::Window`, every primitive
> is clipped to the picked rectangle — strokes via Liang-Barsky (each inside run
> becomes its own open stroke), Solid fills via Sutherland-Hodgman, glyph
> triangles kept if fully inside. So only the parts INSIDE the window are plotted.
> Covered by `window_clips_geometry_to_the_rect` (cad_plot tests).

> **Command-bar note (all commands):** the history log now truncates each line to
> the bar width on ONE line (elided with `…`, `TextWrapMode::Truncate`) so a long
> reject line (e.g. a plot write error) can never overrun the box or wrap to
> multiple lines. Lives in `command_bar_body`.

## 8. Deferred / open
> **Smooth curves (cad_plot `scene.rs`):** circles / arcs / ellipses are flattened
> to line segments by `curve_segments`. The tolerance was too coarse (0.1 mm chord
> error, min 4 segs) → visibly **polygonal** circles/arcs. Tightened to
> **`CHORD_TOL_MM = 0.02`** plus a **`MIN_SEGS_PER_TURN = 96`** smoothness floor
> (scaled by the arc's sweep), so curves read as smooth in print at any scale
> (both the circle and the 1 mm arc). Applies to circle/arc/ellipse/elliptical-arc.
- Dimensions are skipped by `cad_plot` (reported in the plot summary) — close in
  a later pass.
- ✅ C-1b live preview render — DONE (the pane renders the real scene, §5).
- The preview rebuilds the scene each paint frame; fine for normal drawings, but
  cache it (keyed on the dialog params + a doc revision) if it ever lags on very
  large / text-heavy docs.
- C-2: system printer target, page-setup presets, copies, upside-down.
