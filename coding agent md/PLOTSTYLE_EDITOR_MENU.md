# PLOT STYLE TABLE EDITOR — as-built design + handoff

> **One file per menu.** Living, as-built spec for the **Plot Style Table
> Editor** (the AutoCAD CTB-editor equivalent). The Plot **dialog** is documented
> separately in `PLOT_MENU.md`. Single hand-off artifact for the UI mentor —
> update THIS file on any editor change. Design authority: joint spec
> `kernel mentor MD/PRINT_PLOT_MENTOR.md §8` (+ §1a store-only fields).

- **Status:** shipped + owner-verified (multi-select, 3 tabs, persistence).
  **Known follow-up:** does NOT yet use the 24px `pp_box` field standard.
- **Code:** `cad_app/src/app.rs` — `render_plot_style_editor` (~14833),
  `plotstyle_form_body` (~14962), `plotstyle_table_body` (~15044),
  `plotstyle_general_body` (~15143), `render_plot_ladder_dialog` (~15178);
  selection `plotstyle_select`/`extend_to`/`select_all`/`list_keys`
  (~14777-14827); shared prop helpers `PlotProp` (~3793), `plotprop_editor`
  (~3869), `apply_plot_edit` (~3972), `plotstyle_common` (~3688). Command
  `Command::PlotStyle` (`plotstyle`/`pst`/`stylesmanager`). KERNEL_EDITS #071.

---

## 1. Entry points
- Command **`plotstyle`** / `pst` / `stylesmanager` (seeds `plotstyle_sel=[1]`).
- **File ▸ Plot Style Table…** (just below Plot…).
- Plot dialog's **[ Edit… ]** hook (pencil icon → opens the editor).

## 2. Window & chrome
> **Layout + menu-stack (owner 2026-08-04):**
> - **Replaces the Plot dialog** (§5): opening the editor from the Plot dialog's
>   Edit pencil **hides the Plot dialog** (`plotstyle_return_to_plot`) and opens
>   the editor **in its place** (`plot_dialog_rect.min`); closing the editor
>   **reopens the Plot dialog**. No menu-on-menu.
> - **Sub-dialogs replace the editor** (§6): **Edit Lineweights** and **Load/Save
>   .pst** hide the editor (`plotstyle_return_after_sub`) and open over the footer
>   button; closing them reopens the editor. The ladder is now rendered from the
>   update loop (not inside the editor) so it survives the editor hide.
> - **Unified height** (§1, FINAL 2026-08-04): **FULLY FIXED** window size
>   (`fixed_size`, `movable`) — NO measurement/auto-fit. `body_h` is **computed**
>   from Table View's structure (12 property rows @24 + the "Set" corner + caption
>   + **24px** below Fill style); the window = header + tabs + body_h + footer,
>   identical for all 3 tabs and **independent of the Plot dialog**. (A prior
>   "measure the content and pad" version formed a feedback loop — the padding fed
>   back into the next frame's measurement and grew the window off-screen; a
>   monotonic max locked it huge. Do NOT measure content to size this window.)
>   Footer on every tab. Verified in-app: fixed ~330px body, no runaway.
> - **Movable** (§3): the editor is `movable(true)` with `default_pos` at the Plot
>   dialog's spot — it opens in the dialog's place but can be dragged (was
>   `fixed_rect`). The Edit Lineweights dialog is likewise movable.
> - **Edit Lineweights redesign** (§1): now uses the DIALOG_STANDARD **header band
>   + Close-× glyph** (was egui's title bar); footer = Add / Sort / **Save** (accent);
>   Cancel removed (× discards).
> - **Save changes** button (accent, §4) in the footer of all 3 tabs — edits apply
>   live, so it confirms + closes (→ Plot dialog).
> - **Color swatch clickable** (§2): click → ACI picker, opened **to the RIGHT of
>   the swatch** (`plotstyle_color_anchor` in ctx memory → `current_pos`).
> - ACI picker **collapse arrow removed** (§3, `collapsible(false)`).

- `egui::Window` `"plot_style_editor"`, `title_bar(false)`, custom frame
  `SURFACE_1`/12px/`BORDER`, default 600×520 (min 560 / max 720), resizable +
  movable, dock-position aware. Custom **30px header band** (`BORDER`) titled
  `"Plot Style Table Editor — {name}"` + hover-highlighted **Close ×** top-right.
- **Tab bar:** General · Table View · Form View. Default open tab = **Form View**.
- **Shared footer** (all tabs but General): muted store-only note + buttons
  **Edit Lineweights… · Load .pst… · Save As .pst…**.

## 3. Form View
- **Left (188px):** "Plot styles" list, scroll height **12 rows × 18px** (owner
  2026-08-05, was 9), all 255
  colors `[12px ACI swatch] Color {n}`; selected = `SURFACE_3`, hover
  `SURFACE_2`. Description multiline (`doc.plot_styles.description`). **Add/Delete
  Style disabled** ("Color-dependent table — the 255 colors are fixed").
- **Right:** "Properties ({n} selected)" — empty guard, else a 2-col grid over
  `PlotProp::ALL` via the shared `plotprop_editor`; store-only props get `" *"` +
  hover.

## 4. Multi-select model (list + table header)
- Plain click → replace (`sel=[n]`, anchor=n). **Shift** → extend inclusive
  anchor…n. **Ctrl/Cmd** → toggle. **Alt** → remove (de-select). **Ctrl+A** →
  all (1…255). **Shift+End** → extend to 255; **Shift+Home** → to 1 (gated on the
  list/grid being hovered).

## 5. Table View
- Rows = the 12 properties, columns = 255 colors. `row_h 24`, `header_h 24`,
  `col_w 52`.
- **Left (266px):** "Set → ({n} selected)" corner + one row per prop (104px
  truncated label + the **same shared `plotprop_editor`**); "—" when empty.
- **Right:** **virtualized** horizontal scroll; only columns in the viewport are
  painted. Each column = header cell (ACI swatch + number, selected = `SURFACE_3`)
  + 12 compact value cells (`plotprop_cell`: `Obj/Blk/0.25/On/Off/Auto/75%` +
  optional swatch), selected cells tinted `SURFACE_2`. Header click selects the
  column (with modifiers).

## 6. General tab
- 2-col grid: **Table name** (read-only), **Table type** ("Color-Dependent Plot
  Style Table"), **File** (placeholder "— (not yet saved…)"), editable
  **Description**, **Apply global scale factor** checkbox + **Scale factor**
  DragValue (1…10000 %, enabled only when checked).

## 7. Edit Lineweights ladder dialog
- Separate `egui::Window` "Edit Lineweights" (`plotstyle_ladder_open`), works on a
  copy. **mm/inch** unit toggle (stores mm, display converts). Scroll list of
  `[index] [DragValue 0…100] [✕]` (remove blocked at 1 remaining). **Add**
  (pushes 0.0) + **Sort**. **OK** commits (≥0, sorted, deduped within 1e-4, non-
  empty) → `lineweight_ladder`; **Cancel** discards.

## 8. The 12 properties (live vs store-only)
| # | Property | Control | Live / store-only |
|---|----------|---------|-------------------|
| 1 | Color | swatch + menu (Use object / Black / Select Color…) | **live** |
| 2 | Dither | on/off | **store-only \*** |
| 3 | Grayscale | on/off | live |
| 4 | Pen # | Auto / 1…32 | **store-only \*** |
| 5 | Virtual pen # | Auto / 1…255 | **store-only \*** |
| 6 | Screening | 0…100 % | live |
| 7 | Linetype | combo | live |
| 8 | Adaptive | on/off | **store-only \*** |
| 9 | Lineweight | combo (ladder mm) | live |
| 10 | Line end style | combo | live |
| 11 | Line join style | combo | live |
| 12 | Fill style | combo | **store-only \*** |

Store-only set = **Dither, Pen, VPen, Adaptive, Fill** (mentor §1a). Mixed
selection → `*Varies*` / blank with hover hint. Edits collect into a frame-local
`PlotStyleEdit`, flushed once via `apply_plot_edit`. Color "Select Color…" routes
through the ACI picker (`AciPickRequest::PlotStyleColor`) → `PlotColor::Aci`.

## 9. ★ Field-box spec — the known follow-up
- The editor does **NOT** use the app's `pp_box` / `pp_num_field` 24px standard.
  Property editors use **stock egui widgets**: `egui::ComboBox` (hard-coded 150px
  widths), `DragValue`, `menu_button` for Color, hand-painted 14px swatches. The
  Table View grid rows happen to be 24px but the cells are custom painter
  text/rects, not `pp_box`. **This is visually inconsistent with the Inspector
  and every dialog** — flagged for a sweep to the `pp_box` standard.

## 10. Known deltas vs PRINT_PLOT_MENTOR.md §8
1. **Field chrome** — default egui widgets, not `pp_box` (see §9). Known follow-up.
2. **Alt = de-select** modifier is an addition (§8 lists only Shift/Ctrl).
3. **Color dropdown** offers only Use object / Black / Select Color… — no inline
   "ACI quick set" presets (Red…) that §8.1 lists.
4. **RGB entry is indirect** — via the ACI picker (yields `PlotColor::Aci`), not a
   true RGB picker, though `PlotColor::Rgb` exists in the model.
5. **General "File" field** is a placeholder, not the real saved path (wiring
   lives in `plotstyle_pst_io`).
6. **Load .pst… in the editor footer** in addition to the Plot-dialog Load.
7. **Edit Lineweights** = Add + Sort + per-row remove + mm/inch (a superset of
   §8.4's "Edit / Sort / mm-inch"; values always inline-editable, plus Add).
8. **Table View grid height** derived from `area.height()-220`, floor 180 — on a
   shrunk window the left editor column (12×24) can exceed the grid.
9. Store-only note + per-label `" *"`/hover exceed the spec's single hint (a
   fidelity improvement).

## 11. Deferred / open
- **Sweep the editor fields to the 24px `pp_box`/`pp_num_field` standard** (§9) —
  the biggest consistency gap.
- Add inline ACI quick-set presets to the Color dropdown (§8.1); add a true RGB
  picker.
- Surface the real saved `.pst` path in the General tab.
