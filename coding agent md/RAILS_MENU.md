# RAILS — as-built design + handoff (Draw · Modify · Canvas rails)

> **One file per menu-family.** Living, as-built spec for the icon **rails**.
> Covers three rails that share machinery: the **Draw rail** and **Modify rail**
> (left `SidePanel`s, one shared engine) and the **Canvas rails** (Zoom +
> Dimension, top dock). Single hand-off artifact for the UI mentor — update THIS
> file on any rail change. Design authority: `mentor MD/DRAW_RAIL_MENTOR.md`,
> `MODIFY_RAIL_MENTOR.md`, `CANVAS_RAIL_MENTOR.md` (mentor-owned, read-only).

- **Status:** shipped + owner-verified.
- **Code:** `cad_app/src/app.rs` — Draw+Modify share `render_tool_rail(ctx,
  is_draw)` (~17533); `render_draw_rail`/`render_modify_rail` are one-line
  wrappers. Add-picker `tool_rail_add_picker` (~17871). Canvas rails
  `canvas_rails` (~10137) / `render_canvas_rail` (~10216). Shared painters
  `paint_rail_shadow` (~30742), `paint_rail_grip` (~30649). Flyouts
  `flyout_methods` (~17973), `flyout_single_line` (~18021).
- **Shared tokens:** `SPECS_TRAY_H = 30` (header/tray height), `RAIL_ICON_STROKE
  = 0.75`, `RAIL_BORDER #46525E`, `GLYPH_BOX_METHOD 18`, `GLYPH_BOX_DRAW 24`.

---

## 1. DRAW RAIL (left SidePanel)
- **Placement:** `SidePanel::left("draw_rail_v")`, full height, non-resizable,
  fill `#1A2430`, 1px `#34414B` border. Column width **48**. Rendered first
  (leftmost), Modify next.
- **Header** (`SPECS_TRAY_H` 30, fill `#34414B`, depth = 5-step soft drop shadow,
  no title/hairline): **no `+` button** (removed — Add now lives in the grip
  menu); grip right (5 bars 5×1.5px, 5px edge inset) → **click (or right-click)
  opens the 3-row grip menu**: **Close rail**, **Add glyph** (→ opens the add
  picker), **Reset** (→ default order). `render_rail_grip_menu`. All three glyphs
  are the **owner's SVGs rasterised by resvg** and tinted at blit
  (`layer_glyphs::SVG_CLOSE` / `SVG_GLYPHPICK` / `SVG_RESET`, keys
  `close`/`gpick`/`reset` in `ensure_layer_glyph_textures`) — same pipeline as the
  Layer-menu glyphs, NOT hand-drawn. The glyph-picker SVG's embedded JPG reference
  is dropped; art cropped to its bbox with white fills for tinting. **Sizes
  (owner):** Close cell 16×0.85, Add-glyph 16×1.15, Reset 16. The Draw/Modify AND
  the Zoom/Dimension canvas rails all use this one menu (`render_rail_grip_menu`).
- **Glyph vertical spacing = 6px** — glyphs draw at r12 (24px) inside 30px bands
  (`BAND_H`), i.e. exactly **6px between adjacent glyph icons** (owner rule).
- **Glyph bands:** `48×30` each, stroke 0.75, ink `#C2CAD2`. **Hover-only** fill
  `#2A3744` + **2px cyan left bar**; no persistent active band. Cyan pick-nodes
  = r1.5 accent dots.
- **Tool order (14, `DRAW_RAIL_DEFAULT`):** pointer, line, pline, circle, arc,
  rectangle, polygon, ellipse, ellipsearc, spline, point, wall, hatch, text —
  matches mentor §3.
- **Method triangle:** accent corner-fold (`sz 5.4`, inset 4/2px), present when
  the command has `rail_flyout_items` **or** is `point`. On Draw, only **circle**
  and **arc** carry method lists; **point** carries a triangle that opens the
  **point-style + Size% picker** (owner addition). Method-aware glyph keeps the
  rail cyan accent after a pick (`draw_method_glyph(.., accent, 1.3)`) — fixes
  the "grey after pick" bug.
- **Interactions:** left-click body → run; click triangle → method flyout /
  point picker; **right-click → `Remove <Name>`** (danger-red text-only);
  **drag ↕ → 2px cyan insertion line** + lifted glyph, applied on release.
- **Name-tip:** hover → single-line flyout, rendered **INVERTED (light-gray bg,
  dark text), anchored BELOW the glyph**.
- **Overflow:** 1 vs 2 columns from last frame's body height (`rows_fit =
  (body_h−24)/30`), split evenly.
- **Add picker** (`tool_rail_add_picker`, source `DRAW_RAIL_DEFAULT`): 5-col
  grid, `44×46` r5 cells, hover-only `#222B34` backfill, shortened names
  (Select / Ell.arc / Rect), on-rail tools greyed/locked, click removed → append
  to bottom (picker stays open), Reset = accent text-only.

### Draw deltas vs DRAW_RAIL_MENTOR
- **Method coverage smaller than implied:** only circle + arc have method lists;
  ellipse/rectangle/polygon etc. carry no triangle.
- **Point triangle repurposed** to open the point-style + Size% picker (owner
  addition, not in the Draw mentor).
- **Name-tip = tooltip BELOW the glyph — ✅ owner-confirmed final (2026-08-04).**
  Shipped is the **inverted light tooltip below** the glyph. The mentor's
  2026-07-12 note ("keep the dark surface-3 tip, right-anchored; inversion
  dropped") is **superseded** — owner confirmed the tooltip-below-the-glyph is
  the design. Mentor reconciles `DRAW_/MODIFY_RAIL_MENTOR` to the as-built.
- Method-triangle 10% smaller + shifted 2px left (owner tweak).

## 2. MODIFY RAIL (left SidePanel)
- **Same engine/metrics as Draw** (`render_tool_rail`, `salt="modify"`) — header,
  48×30 bands, hover cyan left bar, shadow, overflow, name-tip, Remove, drag-
  reorder, add-picker are pixel-parity by construction. Persistence key `ModRlO`.
- **Glyphs** via `draw_cmd_glyph` keyed by `GlyphKind` (cyan marks the operation).
- **Tool order (25, `MODIFY_CMDS`):** Move, Copy, Rotate, Scale, Mirror, Stretch,
  Align, Trim, Extend, Fillet, Chamfer, Offset, Join, Break, Lengthen, Reverse,
  **Divide**, **Measure**, Array, Match properties, Change layer, Erase, Make
  block, Insert block, Explode.
- **Method-bearing tools:** **Array** → Rectangular (R) / Polar (P) / Path (Pa);
  **Fillet** → Fillet (F) / Polyline (PL) / Multiple (×N). Array's rail glyph is
  method-aware (grid / ring / S-curve, source cell·centre·first-node in cyan).

### Modify deltas vs MODIFY_RAIL_MENTOR
- **25 tools shipped vs 23 specified** — **Divide** and **Measure** added between
  Reverse and Array (default-visible via `by_category(Modify)`).
- **Array Path method shipped, not deferred** (mentor said Rectangular + Polar,
  "Path deferred"). Also Polar coded as **"P"/label "Polar"** vs the spec's
  `PO`/`Polar (PO)`.
- **Fillet method list (F/PL/×N)** is an owner-defined addition (spec only said
  "Fillet gets the triangle").
- **Lengthen** dispatches `"lengthen 1"` (preset arg baked into the id).
- Name-tip inversion — same divergence as Draw (inherited from the shared
  engine).

## 3. CANVAS RAILS (Zoom + Dimension — TOP dock)
> ⚠ **Correction to the backlog framing:** these are a horizontal **top** dock
> (`TopBottomPanel::top("canvas_rails")`), NOT left-side rails. Only Draw/Modify
> are left panels.
- **Placement:** reserved top panel, `exact_height 30`, fill = canvas bg
  `#12161C`, zero item-spacing so rails butt flush; spans only the centre column
  (after left rails + Inspector) → flush-left with the canvas.
- **Per rail** (`render_canvas_rail`): tray fill `#34414B` square + 1px
  `RAIL_BORDER`; `icon_w 30`, `grip_w 16`, `grip_edge 5`, `pad 5`, `gap 4`;
  `tray_w` hugs the icons. Bottom+right shadow on every rail (right shadow = seam
  separator between adjacent rails).
- **Icons:** 20×20, tone `#C2CAD2` → `TEXT_PRIMARY` on hover. **Hover = rounded
  `#3D4B57` fill + 2px cyan bar along the cell BOTTOM edge** (the draw-rail's
  vertical bar rotated horizontal).
- **Interactions:** click → run; right-click icon → "Close" (removes just that
  icon); **grip click → the same styled 3-row menu as the Draw rail** (Close rail /
  Add glyph / Reset). **Add glyph** opens a **canvas add-picker**
  (`render_canvas_add_picker`) — a row of the rail's full icon set, present ones
  greyed, click a missing one to add it back in default order; Reset restores the
  default set. (Replaced the old plain right-click context menu.) **Whole-rail
  drag-reorder** (no per-icon reorder).
- **Zoom rail (6):** Extents, All, Window, Previous, Selected, Reset — lens
  accent cyan, no flyouts.
- **Dimension rail (7):** Auto, Horizontal, Vertical, Aligned, Radius, Diameter,
  DimStyle — type icons run smart `dim` with a `DimForce`; DimStyle opens the
  manager. No flyouts, no parameter widgets.

### Canvas deltas vs CANVAS_RAIL_MENTOR
- Largely conformant: 6 zoom icons (incl. Zoom All) + 7 flat dim icons match §6.
- **Subcategory `▸` arrows never implemented** — no rail has a flyout; the `▸`
  capability the spec allows is absent (a future rail needing one requires new
  code).
- **Hover adds a rounded `#3D4B57` cell fill** beyond the spec's underline-only
  hover.
- These are **top-docked, not left** (see correction above).

## 4. Deferred / open
- Resolve the **name-tip inversion** contradiction (Draw/Modify) with the owner.
- Decide whether Divide/Measure belong on the Modify rail by default (they ship
  there).
- Per-path glyph-geometry parity (`draw_cmd_glyph` ~33319, `draw_draw_glyph`
  ~30337) vs the mentor's §4/§5 traced-path specs was NOT audited — flag if the
  mentor wants pixel parity. Owner asset SVGs (eraser/match-property/selection)
  are on the owner's machine, glyphs currently hand-traced.
- Canvas-rail `▸` flyout capability if a future rail needs subcategories.
