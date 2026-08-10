# MENU SYSTEM — as-built design + handoff (top menus · flyouts · command palette)

> **One file per menu-family.** Living, as-built spec for the **menu system**:
> the top category dropdowns, the generalized flyout/submenu mechanism, and the
> command palette (the method-access surface). Single hand-off artifact for the
> UI mentor — update THIS file on any change. Design authority:
> `mentor MD/MENU_DROPDOWN_MENTOR.md` + `METHOD_ACCESS_MENTOR.md` (mentor-owned,
> read-only). The old `coding agent md/TOP_MENU_GUIDE.md` is superseded for UI.

- **Status:** shipped + owner-verified.
- **Code:** `cad_app/src/app.rs` — bar `egui::menu::bar` (~35062) in the top
  panel; `custom_menu` (~29918); **the one row painter** `paint_menu_row`
  (~29808); hug/arrow geometry `menu_hug_geometry` (~29876); generalized flyout
  `open_flyout`/`flyout_items`/`flyout_activate`/`render_menu_flyouts`
  (~30027/30047/30159/30220); command palette `render_command_palette` (~16437).
  Icon swap point `icon_for` (~29957). Row metrics consts (~29658).

---

## 1. Top menu bar
- **Order:** File · Edit · Draw · Modify · View · Formative · Utilities · Tools ·
  Help. The **Specs rail** draws on the same category row after Help.
- Every category goes through `custom_menu` → egui `menu_button`, but **rows are
  fully custom-painted** by `paint_menu_row` (not native egui buttons).
- **Row metrics (named consts):** hover band **26**, icon box **20** (`ROW_H−6`),
  left pad **12**, icon→name **14**, name→code **6**, arrow gap **32**, arrow
  width **10**.
- **Hover:** full-width `SURFACE_2` fill across `ui.max_rect().x_range()`, with
  `set_width(w)` pinning the frame to the hug width. Interaction is a real
  frameless `egui::Button` so egui keeps the menu open through click/release.
- **Row parts:** `(CODE)` in Mono cyan (`data_code` / `PP_ACCENT`); shortcuts in
  `hint` (Geist sans) right-aligned to the 12 pad; hints in muted body; `▸` =
  convex polygon on the shared `arrow_x` column. Icons come **only** from
  `icon_for(key)` / `MenuIcon` (single swap point).

### Menu contents (notable wiring)
- **File:** New→`clear`; Open `.rsm/.dxf`; Save (label shows active file); Save As
  `.dxf`/`.rsm`; **Import ▸**; **Plot…**→`plot`; **Plot Style Table…**→
  `plotstyle`; New parametric sketch; Exit.
- **Edit:** Undo/Redo/Copy/Paste/Group/Add to Group/Ungroup/Select All/Deselect
  All/Erase/Match Properties + **Settings…**. Shortcuts: Copy `Ctrl+C`, Paste
  `Ctrl+V`, Group `Ctrl+G`, Select All `Shift+A`, Deselect All `Ctrl+D`.
- **Draw:** Circle/Arc are **method rows** (body runs the remembered method, `▸`
  opens `FlyMenu::Method` on hover); Wall shows `Wall (t = thickness)` as a muted
  hint; **Insert Block ▸**.
- **Modify:** Fillet is the method row; Array opens the Array panel; Divide…/
  Measure… present; others route through `execute("modify.*")`.
- **View:** Zoom Extents/All/Window/Previous + Reset View (each a `ZoomIcon`).
- **Formative:** Layers…/Pens… panel toggles; **Dimension ▸**, **Styles ▸**
  (nests DimStylePick/WallStylePick).
- **Utilities:** Distance→`dist`, List→`list`.
- **Tools:** section headings (Palettes / Command rails / Inquiry) + checkbox
  toggle rows; Command palette… (`Ctrl+Shift+P`); **Specs rail ▸**, **Debug
  tools ▸**, Session Recorder, Run P-Test.
- **Help:** Command help→`help`; About.

## 2. Generalized flyout / submenu
- Rendered independently at the **top level** by `render_menu_flyouts` as a stack
  of `Area`s at `Order::Foreground`, each at `anchor.right()+2, anchor.top()` —
  so it survives egui auto-closing the parent dropdown.
- Content rebuilt fresh each frame from `flyout_items` (pure-data `FlyItem`),
  painted with the **same `paint_menu_row`** + hug geometry, radius 4.
- **Submenus nest** (a flyout row with `submenu` opens a child on `▸`-hover).
  Close is travel-tolerant: **0.30s grace** (`MENU_FLYOUT_CLOSE_DELAY`) after the
  pointer leaves all frames. A sticky variant (`open_flyout_sticky`) drives
  right-click context menus (e.g. command-bar grip).
- `FlyMenu` variants: Method, Insert, Import, Dimension, Styles, DimStylePick,
  WallStylePick, Debug, SpecsRail, CommandBar.

## 3. Command palette (method-access surface)
- `render_command_palette`: opened via **`Ctrl+Shift+P`** or Tools ▸ Command
  palette. Floating `HEADER_STANDARD` band (drag handle), full-round 24 search
  pill, sticky divider, scrolled list (6px bottom inset).
- Method-bearing commands emit a **base entry** (method-aware glyph, `(CODE)` =
  current method) + an **inline methods group** (variants indented so the method
  glyph sits under the base name). Current method row = full cyan; base = primary
  + cyan code; non-current variant = `TEXT_MUTED`; disabled = greyed.
- Keyboard cursor = `SURFACE_2` fill + **2px cyan left bar**, independent of the
  current-method cyan text.
- **One shared method source:** `rail_flyout_items` + `current_method_key/short`;
  dispatch via `execute(id)` (base) or `dispatch_method(cmd, key)` (variant) —
  parser/`run_command` untouched.

## 4. Known deltas vs mentor specs (for reconciliation)

### vs MENU_DROPDOWN_MENTOR.md
1. **Hover sliver (§3, parked) likely still ships.** Code applies the parked-and-
   insufficient fix (`max_rect().x_range()` + `set_width`); no code addresses the
   outer `Area`/`Frame` `inner_margin`/`stroke`/`rounding` layer the parked note
   said the remaining sliver lives in.
2. **§10 anchor+raise only partially applied.** Tools panel toggles + Session
   Recorder set `menu_launch_anchor` + `raise_windows`, but **Formative →
   Layers…/Pens…** just flip the open flags with **no anchor/raise** — the exact
   "opens backward, appears behind" case §10 targeted.
3. **§8 toggle-with-no-checkbox:** `Toggle Grips` is a persistent toggle but
   renders `MenuIcon::None` (no checkbox), contrary to §8 (toggles always show
   the stroked box OFF / cyan check ON). Other Tools toggles use `MenuIcon::Check`.
4. **Menu set additions:** `Settings…` added to Edit; `Divide…/Measure…` added to
   Modify — not enumerated in the mentor lists. Dimension/Wall/Styles folded into
   Formative + Draw (matches mentor intent).
5. **Spec self-inconsistency:** arrow-column gap ships as `MENU_ARROW_GAP = 32`
   (matches §1/§2); §6 exit-criteria says "+6 column." Ship value is **32**.

### vs METHOD_ACCESS_MENTOR.md
6. **Rail flyout NOT unified with the menu flyout (spec follow-up still open).**
   Menu+palette use `paint_menu_row` (band 26, tokens, hover-open); the **rails**
   still use the legacy `flyout_methods` (row height **24**, **hardcoded hex**
   colours `0x2A3744`/`0x222B34`…, `FontId::proportional(12)` not `typ::body`,
   **click-toggle** not hover). Radius (4) + glyph scale (~0.85) match; height,
   colour source, font, trigger do not.
7. **Naming intent partly met:** `dispatch_method` exists + is shared (good), but
   the shared list source is still named `rail_flyout_items` (rail-flavoured) —
   §1 asked to rename to a surface-neutral name.
8. **Palette variant dim-tier to verify:** §3 wants non-current rows `#97A3AD`;
   code uses `TEXT_MUTED` for variant name+code — confirm the token equals
   `#97A3AD` before claiming exact conformance.

## 5. Deferred / open
- Resolve the parked hover-sliver at the outer frame layer (§3).
- Route Formative Layers…/Pens… through the anchor+raise choke point (§10).
- Give `Toggle Grips` a real checkbox glyph (§8).
- Unify the rail flyout onto `paint_menu_row` / tokens (§2.1) and rename
  `rail_flyout_items` to a surface-neutral name (§1).
- Confirm `TEXT_MUTED` vs `#97A3AD` for palette variants.
