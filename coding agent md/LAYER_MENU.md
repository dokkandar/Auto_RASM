# LAYER MENU — as-built design + handoff

> **One file per menu.** This is the living, as-built spec for the **Layer
> Manager** dialog. It is the single hand-off artifact for the UI mentor: any
> change to the Layer menu updates THIS file (don't spawn a second doc).
> Authoritative design source = `mentor MD/LAYER_DIALOG_MENTOR.md` (mentor-owned,
> read-only); this file records what actually shipped.

- **Status:** shipped + owner-verified (iterated across several rounds).
- **Code:** `cad_app/src/app.rs::render_layer_panel` (+ the Specs-rail sync in
  `specs_rail`). Glyphs: `cad_app/src/layer_glyphs.rs` (generated), built at
  runtime by `raster_layer_glyph` / `blit_layer_glyph`. Generator:
  `coding agent md/svg2snip.py` (owner SVGs → token-coloured snippets).
- **Kernel:** `cad_kernel/src/layer.rs` (`Layer`, `LayerTable`); colors
  `color.rs`; lineweight `lineweight.rs`; linetypes `linetype.rs`.

---

## 1. Entry points
- **View menu** panel toggle ("Layers"), and it opens by default at launch
  (`layer_panel_open = true`).
- Not a parser command (app-layer panel only).

## 2. Window & chrome (DIALOG_STANDARD)
- Standalone floating `egui::Window` (NOT the docked rail — a wide all-inline
  table won't fit the 264px dock column). `title_bar(false)`, custom frame:
  `SURFACE_1` fill, 12px rounding, `BORDER` stroke, zero inner margin.
- **Fixed width 672px, resizable height**, movable. Position saved via
  `apply_dock_pos("Layers", …)` + `raise_after_show`.
- **Opens fully INSIDE the canvas (owner 2026-08-05):** default position =
  centred in `canvas_screen_rect`, clamped so the whole box stays inside — never
  over the left rails / category bar (which draw on top, so an overlapping panel
  read as "transparent"). Startup frame (canvas rect not yet set) falls back to a
  safe inset `pos2(170,120)`. Height **capped to the canvas** (`max_height =
  canvas_h − 20`). Still draggable/resizable.
- **Default 360px height, RESIZABLE, guaranteed ≥12px bottom padding (owner
  2026-08-05):** window `default_size(672 × 360)`, `resizable(true)` (grab the
  bottom), `min_height 150`, `max_height = canvas`. The list **FILLS** the box
  and the window stays **freely resizable**.
- **★ Whole-row viewport (owner spec, ROOT-CAUSE FIX 2026-08-06):** the earlier bug
  was that the viewport was a multiple of the **22px row BAND**, but egui inserts
  `item_spacing.y` (~3px) between rows, so the true per-row **PITCH is 25px** — a
  viewport of `N×22` fell mid-row (rows sit at 25px) and **clipped the last row**.
  Fix — the row **PITCH is the single source of truth** and the viewport is an
  integer multiple of it:
  - `ROW_BAND = 22` (drawn row), `ROW_SEP = 3` (separator we draw ourselves via
    `add_space`), `ROW_PITCH = 25`. Egui's inter-row `item_spacing.y` is **zeroed**
    so the pitch is exactly `ROW_PITCH`.
  - `client = ui.available_height()`; `rows_fit = floor((client − 24) / ROW_PITCH)`;
    `viewport_h = rows_fit × ROW_PITCH`. `ScrollArea max_height = viewport_h` →
    always ends on a whole-row boundary, **never clips**.
  - **Bottom gap** = `client − viewport_h`, always **≥ 24px** by construction; it's
    filled with an explicit `add_space` so `chrome + viewport + gap = client` — this
    makes the content exactly fill the dialog so **egui keeps the resizable height
    instead of hugging the shorter viewport** (which would collapse the gap). Few
    layers → the gap is simply larger. More rows than fit → scroll bar (the only way
    to reach them).
  - Adapts to resize / DPI (egui is in DPI-independent points) and to row-height
    changes (edit `ROW_BAND`/`ROW_SEP` only; the maths follows). ⚠ Owner to confirm
    live resize on their machine (remote drag-testing was unreliable).
- **Opaque over the rails while dragging (owner 2026-08-05):** the rail / command-bar
  drop-shadows paint on a **`Order::Middle`** layer (so they fall onto the
  `Background` canvas) — that let them bleed over the panel when it was dragged onto
  a rail, looking "transparent". Fix: `ctx.move_to_top(resp.layer_id)` while the
  panel is **hovered/dragged**, raising it above those shadow layers. Verified in-app
  (panel body opaque over the left rail).
  - **★ `id = "layer_manager_panel_v2"`** — the Id was bumped once to **discard the
    stale persisted window size** from earlier builds (egui persists per-Id window
    geometry; the old size was overriding `default_size` and letting the panel grow
    to fit ALL rows with no scroll). Fresh Id → `default_size(360)` applies; user
    resizes persist under v2. Verified in-app (fixed 360 box, padding, resize grip).
- **Header band** (30px, `#34414B`/`BORDER`): title "Layers" left; **Close-×**
  right (owner `close- delete.svg` glyph via `blit_layer_glyph`, danger-tinted
  hover). No chevron, no grip.

## 3. Toolbar (borderless, hover-only)
Left-aligned with the Name column, 12px gaps:
- **New layer** — paper-stack glyph + amber sparkle badge. Adds a layer,
  **selects** it, but does **NOT** make it current (owner rule).
- **Set current** — paper-stack + cyan check badge. Activates the selected layer
  (disabled when nothing selected).
- **Delete** — paper-stack + red-× badge. Removes the selected layer; its
  dobjects reassign to layer 0 (disabled when nothing selected; layer 0 can't be
  deleted).
- **Current-layer name** — rendered centred in the toolbar band, thin/muted.
- **Search pill** — spans the Linetype-column left edge to the LWt-column right
  edge; magnifier glyph replaces the placeholder; filters rows by name substring.

## 4. Sticky column header + rows
Columns (left→right): current-check · **Name** · On · Frz · Lck · Plot · Color ·
Linetype · LWt. A hairline separates the header from the rows; 8px to the first
row.

Per-row (22px), all cells edit in place:
- **Current check** — cyan check glyph for the active layer; click any row's
  check slot → make current.
- **Name** — white (`TEXT_PRIMARY`) when on, muted when off. **Double-click to
  rename** (in-place `TextEdit`; Enter commits, Esc cancels). Layer 0 can't be
  renamed via the UI. Long names clip at ≥8px before the On glyph.
- **On / Frz / Lck / Plot** — owner-SVG toggle glyphs, **15% smaller than the
  cell**; click flips. On/Frz/Lck are rasterised owner SVGs; Plot is hand-drawn
  line-art (printer ink+sheet+LED vs muted hollow ring).
- **Color** — rounded swatch + ACI code / RGB; click → shared **ACI picker**
  (`AciPickRequest::Layer(id)`), name-on-hover.
- **Linetype** — dash sample (`paint_linetype_sample`); click → dropdown of the
  doc's linetypes; name-on-hover.
- **LWt** — real-thickness bar + mm value; click → dropdown (Default + the mm
  presets). `Default`/`ByLayer`/`ByBlock` render as **0.00** (owner: default
  width = 0), kept in sync with the Specs rail's Pen box.

## 5. Sorting, selection, type-ahead
- Rows sorted **alphabetically**, with the built-in base layer (id 0, "Base
  layer") **pinned on top**.
- Single selection (`layer_selected`) drives Set-current / Delete.
- **Type-ahead**: while the pointer is over the rows AND no field owns focus,
  a typed letter jumps to (selects + scrolls to) the first layer whose name
  starts with it. Suppressed during rename / when a widget has focus (else it
  steals the first keystroke — the "can't rename" bug).

## 6. New-layer defaults
`Color::Aci(7)`, linetype Continuous, lineweight **Custom(0.0)**, visible, not
frozen, not locked, plottable. Named "Layer{n}" (unique). Selected but not made
current.

## 7. Glyph system (owner SVGs)
- Source SVGs in `~/Desktop/autorasm logo/icons/`. `svg2snip.py` splits each
  by x-region into per-state, token-coloured snippets → `layer_glyphs.rs`
  consts. Rasterised at **device resolution** (`raster_layer_glyph`, dpi-aware)
  so they read as crisp vectors; blitted aspect-fit (`blit_layer_glyph`).
- **Lock** = closed padlock (right side of `lock-unlock rev1.svg`), coloured
  muted grey `#93A1AC` like the no-plot / unfreeze glyphs (owner request).
- **Freeze** = standalone snowflake (`freeze.svg`), cyan, sized to match the
  unfreeze glyph.
- egui's convex-fan path fill mangles concave shapes → we MUST rasterise via
  resvg, not `Shape::convex_polygon`.

## 8. Specs-rail sync
The category-bar **Specs rail** (`specs_rail`) Layer box uses the SAME owner
glyph textures; its Linetype + Line-width boxes, in the no-selection case,
read AND write the **active layer's own** `linetype`/`lineweight` (not
`doc.current_*`) so the rail and the Layer menu never diverge.

## 8b. Lock / Freeze semantics (canvas + selection + plot)
The kernel models both (`Layer.locked/frozen/visible/plottable`;
`LayerTable.renders` = visible && !frozen; `selectable` = !locked && renders;
`Document::is_selectable` = style.visible && selectable).
- **Lock** — objects **stay visible + printable** and **ARE selectable** (click to
  inspect their specs in the Inspector / Specs rail), but get **NO grips** and
  **can't be edited**. On the canvas they are **faded ~55% toward the background**
  (AutoCAD-style lock fade; `lock_fade` / `dobj_color32`; selection/snap
  highlights keep their colour). The fade is **canvas-only**; `cad_plot` prints
  locked layers at full strength.
- **Freeze** — **not visible** (`renders` false → skipped in every render loop),
  **not printed** (`cad_plot` gates on `is_visible`), **not selectable/editable**,
  **not regenerated**. Global (whole drawing).
- **Gating (2026-08-04):**
  - **Selection** — click (`nearest_entity_under`), window (`add_window_selection`),
    fence (`add_fence_selection`) filter on **`doc.is_visible(i)`** → hidden +
    frozen excluded, **locked included** (selectable for inspection).
  - **Grips / editing** — `editable_grip_targets()` = the selection minus any on a
    **locked** layer (`is_selectable`); used at every grip draw + hit-test site, so
    locked-layer objects show no grips and can't be grip-edited.

| Feature | Locked | Frozen |
|---|---|---|
| Visible (canvas) | Yes (faded) | No |
| Printable | **Yes** | No |
| **Selectable (inspect)** | **Yes** | No |
| Grips / editable | **No** | No |
| Regenerated / drawn | Yes | No |

## 9. Deferred / open
- Point size/style don't persist across app restarts (needs an env var).
- Ellipse `break` not implemented (circle is) — unrelated, tracked elsewhere.

## 10. Change log
- 2026-08-01/03: rebuild to the all-inline wide table; crisp resvg glyphs;
  Specs-rail sync; alpha sort + type-ahead; new-layer defaults; rename fix;
  new-layer-not-current; base-layer rename; width 0 sync; toggle glyphs 15%
  smaller; lock un-reversed + greyed; frozen snowflake. (Commits `4e710ea`,
  `43d3321`, `8e487fd`.)
