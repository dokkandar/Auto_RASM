# DRAW RAIL — the vertical left tool rail (mentor spec)

Replaces the **existing** horizontal draw grid (glyphs + names in a panel) with a
**slim vertical icon rail** docked to the **left of the canvas**. Icon-only; the name
lives in a hover flyout. This is the draw analog of the Zoom/Dimension canvas rails.

Grounding: tray/grip conventions = `CANVAS_RAIL_MENTOR.md §0/§1`; the ONE flyout style +
sizing rule = `METHOD_ACCESS_MENTOR.md §2.1`; method access (arc/circle/…) = `METHOD_ACCESS`;
tokens = `THEME_SYSTEM §5` (icons §5.12, danger `#E5484D`, accent `#00E5FF`).

**Scope:** app-layer UI. The icon for each command comes from the single swappable
`icon_for(command_id)` source (`MENU_DROPDOWN §7`). Add/remove/reorder edits the rail's
**own layout state** (persisted); it does not touch the parser / `run_command` / tools.

---

## 1. Placement & tray

- **Docked, left-locked, FULL height.** The rail is a reserved vertical strip on the
  **left edge of the canvas**, spanning from **under the category/menu bar** down to the
  **top of the status bar** (the full canvas height between them). Same reserved-dock model
  as the canvas rails (`CANVAS_RAIL §0`) — no float, no drag-to-move.
- **Body fill = `surface-1 #1A2430`** (matches the command-bar body). **Square corners**
  (no radius). 1px `#34414B` border on the canvas-facing edge.
- **Width ≈ 48** (comfortable ~44 hit area + border). Glyphs centered.
- **Shadow — IDENTICAL to the canvas rails** (`CANVAS_RAIL §1`, `paint_rail_shadow`, same
  params as the Zoom/Dimension/View rails): a soft drop shadow on the **RIGHT edge, FULL rail
  height** (onto the canvas) **+** the **BOTTOM edge** of the rail. Not just under the header —
  the right shadow spans the whole rail, and the bottom edge casts one too.
- The horizontal Zoom/Dimension rails stay docked at the **canvas top**; the draw rail is
  the **vertical** one on the left. They meet at the top-left corner.

## 2. Header

A chrome strip at the **top** of the rail. **No title.**

- **Full rail width · height = the zoom rail height (`SPECS_TRAY_H`, ~32) — identical.**
  Fill **`#34414B`**, **square** (the zoom-rail tray look).
- **Header edge = SHADOW, not a stroke.** Under the header, cast the **same soft drop shadow**
  the Dimension rail uses onto the body below it — **remove the hard 1px `#46525E` stroke/border
  under the header** (that line is not on the Dimension rail). Depth comes from the shadow, not a
  hairline.
- **Left: `+` button** — opens the Add-glyph picker (§9). The `+` glyph is **semi-bold**
  (stroke ~2.1) and **~30% smaller than a default glyph** (≈10px span). **Press state** =
  darken bg + `scale(0.96)` (`THEME §5.4`).
- **Right: grip** — the standardized rail grip (**5 lines, 5×1.5px, 1.5 gap, `#1A2430`**,
  `grip_edge` from the edge; `CANVAS_RAIL §1`). **Visual only** (no move). **Right-click the
  grip → "Close rail"** (single-row flyout, **NORMAL text tone — NOT red**; closing is
  reversible so it is not destructive; danger red `#E5484D` is reserved for **Remove** §6).
  Clicking the row **fully HIDES the rail — it is removed from the workspace, NOT
  minimized/collapsed to a stub.** Reopen only from the View/Tools toggle. *(Bug: close
  currently minimizes — it must make the whole rail disappear.)*
- **Both header flyouts open UNDER the header** — the `+` Add-glyph picker and the grip
  "Close rail" flyout drop **below the header band** (anchored to the header's bottom edge),
  **not** top-aligned to their trigger. They're the only two anchored to the header; every
  **glyph**-triggered flyout still top-aligns to its glyph (§10).

## 3. Glyphs — the design language

- **Order (default), top → bottom:** Selection point · Line · Polyline · Circle · Arc ·
  Rectangle · Polygon · Ellipse · Elliptical arc · Spline · Point · Wall · Hatch · Text.
- **One thin uniform stroke** (~1.4px crisp, non-scaling), rounded caps, tone `#C2CAD2`.
  Nothing heavier/larger than its neighbours.
- **Cyan click-nodes** (`accent`): small filled dots at each glyph's **pick points**
  (Line/Polyline/Arc/Rect ends, Circle/Ellipse/Polygon centers, Wall centerline, …). The
  glyph shows the *verb*, not just the shape.
- **Optical sizing (global rule `THEME §5.12`):** every glyph fills the **same optical
  envelope**, not the same bounding box — round shapes touch the envelope, blocks sit a
  touch inside, a diagonal line stops at the envelope (never corner-to-corner).
- **Two intentional exceptions:**
  - **Selection point = a filled cursor** (light `#E6EAEE`, thin `#34414B` outline) — the
    only solid glyph; cursors read solid.
  - **Text = a serif bold "T"** (Georgia/Times-style serif, bold) — reads as a letter, not
    a shape. *(Owner picked serif over the sans "T".)*
- **New tools this spec:** **Wall** = capped double-line with two centerline pick-nodes
  (thickness reads instantly). **Elliptical arc** = faint full ellipse + the drawn arc
  portion bold + its two end-nodes.
- **Glyph band:** each glyph sits in a **~44 × 30** band. **Rail-glyph hover** = the band
  **`surface-3 #2A3744`** (`surface-2 #222B34` was too close to the `#1A2430` body — the
  hover fill **must be clearly distinct**; if `surface-3` still reads faint, go one step
  lighter) + a **2px cyan left bar** (this left-bar marker is UNIQUE to the rail
  glyph — the in-flyout row hover is a full-width band, no bar; see §10). **HOVER-ONLY** —
  the band + cyan bar appear only while hovered; the **active/selected command keeps NO
  persistent band** (owner change 2026-07, reconciled from the shipped build).

### 3.1 Glyph geometry — the single `icon_for` source, apply to ALL 14

The **new design must replace EVERY rail glyph**, not a few — reusing the old
`draw_draw_glyph` renderings for the rest is wrong. The distinguishing marks of the new
set: **one thin uniform stroke, cyan pick-nodes on every glyph, optical sizing, and these
exact constructions.**

Normalized glyph box: **centered at origin, optical envelope ≈ radius 12** (glyph fills
~85%). **Stroke = `RAIL_ICON_STROKE` 0.75px** (thin-crisp, **matches the Zoom/Dimension
canvas rails** — owner change 2026-07; applies to rail glyphs AND method-flyout construction
glyphs), non-scaling, round caps/joins, tone `#C2CAD2`. **Faint** construction = same stroke
at **opacity ~0.34**. **Node = filled `accent #00E5FF` disc, r ≈ 1.5** — the shared `dot`
closure is fixed-size, so Point's center node is r ≈ 1.5 too (not the larger 2.3 the mockup
showed). Nodes sit at the command's **pick points**.

- **Selection (filled cursor — NO nodes, NO stroke):** traced from the owner's
  **`selection.svg`** — a filled arrow **polygon**, **fill `#C2CAD2` (rail grey), NO stroke**.
  Use the **POLYGON** (4 points), **not** the SVG's path subpaths: `274.1,391.9 · 274.1,450.9 ·
  292.5,430.8 · 319.7,429.4` (centre `(296.9, 421.4)`). **UNIFORM scale — no aspect distortion**,
  and **~30% smaller** than the plain envelope auto-fit (it read oversized). Must sit fully
  inside its band. **Draw ZERO nodes** — no `dot()`; a plain filled polygon only. *(Replaces the
  earlier outlined `#E6EAEE` cursor — owner change; source `…/autorasm logo/selection.svg`.)*
- **Line:** segment (−9,9)→(9,−9). Nodes: (−9,9), (9,−9).
- **Polyline:** polyline (−11,6)(−4,−6)(3,3)(11,−8). Nodes at all four vertices.
- **Circle:** circle r11 + faint radius (0,0)→(11,0). Node: (0,0).
- **Arc:** `M−11,6 A12,12 0 0 1 11,6`. Nodes: (−11,6), (11,6).
- **Rectangle:** rect x−10 y−7.5 w20 h15 (r1.2). Nodes: (−10,−7.5), (10,7.5).
- **Polygon (hexagon):** (11.5,0)(5.75,9.96)(−5.75,9.96)(−11.5,0)(−5.75,−9.96)(5.75,−9.96).
  Node: (0,0).
- **Ellipse:** ellipse rx12.5 ry8 + faint axes to (12.5,0) and (0,8). Node: (0,0).
- **Elliptical arc:** faint full ellipse rx12 ry8 + bold arc `M−12,0 A12,8 0 0 1 7.7,−6.1`.
  Nodes: (−12,0), (7.7,−6.1), small center (0,0).
- **Spline:** `M−11,6 C−7,−9 −2,−9 0,0 C2,9 7,9 11,−6`. Nodes: (−11,6), (0,0), (11,−6).
- **Point:** faint crosshair (−11,0)→(11,0) and (0,−11)→(0,11). Node: (0,0) (r1.5, shared).
- **Wall:** two rails y=−3.5 and y=3.5 from x−11→11 + vertical end-caps at x=−11 and x=11.
  Nodes (centerline): (−11,0), (11,0).
- **Hatch:** rect x−10 y−8 w20 h16 (r1.2) + faint 45° lines inside: (1,−8)→(10,1) ·
  (−5,−8)→(10,7) · (−10,−7)→(5,8) · (−10,−2)→(0,8).
- **Text:** serif bold **T** (Georgia/Times-style). **Draw it at the letter's NATURAL
  proportions — do NOT scale height and width independently (no vertical stretch).**
  **Cap-height ≈ 17–18** (a touch smaller than the geometric glyphs — a solid letter reads
  larger than thin outlines), **centered with comfortable margin** inside the band. It
  currently looks stretched + oversized; fix by using uniform scale + the smaller cap-height.

**One caveat to confirm:** the cyan nodes are part of the canonical glyph, but this is the
**shared** `icon_for` source (menus + palette too). Decide: nodes everywhere, or node-less
(monochrome) in menus/palette where `METHOD_ACCESS §4` says glyphs are recessive. Default:
render nodes **only in the rail** (pass a context flag) so menus stay monochrome.

## 4. Method glyphs — corner triangle → method flyout

For **method-bearing** commands (circle, arc, … any command with creation methods):

- A **small accent corner-fold triangle** (`#00E5FF`, a **45°-rotated corner fold**,
  **~5.4px**) sits at the **bottom-right of the glyph's backfill band**, **inset a couple px
  from the backfill's right/bottom edges**, clear of the glyph (must NOT touch it). Non-method
  glyphs have **no** triangle. *(Reconciled to the shipped form 2026-07.)*
- **Click the triangle → the method flyout opens** (the split: see below).
- **Click the glyph body → runs the command** with its **remembered** method (one-click
  draw). Picking a method in the flyout sets it as the default and the triangle's command
  now draws that method (`METHOD_ACCESS §1`, method persistence).
- **This replaces hover-to-open on the RAIL** — the rail uses **triangle + click**; the
  menu keeps its hover ▸ (`METHOD_ACCESS §2`). One rule per surface.
- The method flyout uses the ONE flyout style (§10): each method row renders its
  **construction glyph** (CR/3P/2P/TTR, …) + `Full Name (CODE)` label, current method in
  **cyan**.
- **The method-aware glyph ON THE RAIL keeps the RAIL accent (cyan).** When the base glyph
  updates to the selected method's construction glyph, it is still a **rail** glyph, so it
  renders with its **cyan accent** (nodes/source/centre in `#00E5FF`), exactly like every
  other rail glyph — **NOT grey.** Accent is driven by **context** (rail = cyan;
  flyout/picker/menus = grey via the `dot`/`accent` flag), not by base-vs-method. *(Bug: after
  picking a method the rail glyph rendered grey — pass the RAIL accent when drawing it there.)*

## 5. Hover → name flyout

- Hovering any glyph shows a **single-row name flyout** (e.g. `Circle`) — the ONE flyout
  style (§10), **top-aligned to the glyph, 2px** to the right. This keeps the rail icon-only
  while preserving discoverability (the old grid's names). *(The light-tooltip inversion was
  proposed then dropped 2026-07-12 — owner: "no change." Name-tip stays the dark surface-3
  style, right-anchored.)*

## 6. Right-click → Remove

- **Right-click a glyph → a single-row flyout `Remove <Name>`** (e.g. `Remove Circle`),
  **text only (NO glyph), in danger red `#E5484D`**. Click → removes that glyph from the
  rail. Same flyout style + sizing (§10), equal padding.
- Removed tools return via the Add picker (§9).

## 7. Reorder

- **Drag a glyph ↕** to reorder. A **2px cyan insertion line** shows the drop slot; the
  dragged glyph lifts (shadow + cyan outline). Order persists.

## 8. Overflow — bottom gap ≥24 → two columns

- Keep a **minimum 24px gap** between the **last glyph** and the **rail bottom**.
- If a single column can't fit all glyphs with that 24px gap (rail too short for the
  count), the glyphs **reflow into two columns**. Otherwise stay single-column.
- **The two columns are BALANCED** — split the glyphs evenly so the two counts differ by
  **≤ 1** (e.g. 23 → 12 / 11), **not** fill-column-1-to-the-bottom-then-overflow.

## 9. `+` → Add-glyph picker

Opens from the header `+`. A **flyout** (§10 style) that lets you re-add removed tools —
positioned **under the header band** (§2), not top-aligned to the `+`.

- **5-column grid**, **name under each glyph** (small, ~8.5px) — mirrors the old grid look.
  **Names are kept inside the 44 backfill footprint** (shrink / abbreviate the long ones,
  e.g. `Elliptical arc` → `Ellip. arc`) so they never spill into the outer padding.
- **Cell backfill = 44 × 46, radius 5** (`surface-2 #222B34`). **The backfill appears ONLY
  on hover** — cells and the Reset button have **no persistent fill**; hovering a cell (or
  Reset) shows its backfill. **Column gap 10** (pitch 54). **Row gap 8.** **Outer padding
  12** all sides, **measured to the backfill**, equal L **and** R (the surface hugs the
  grid; the 12 must be clear on BOTH edges — do not leave slack on the right).
- **State:** tools **already on the rail = greyed/locked** (non-interactive); **removed =
  normal**, click to add. **No legend text.**
- **Adding:** click a removed tool → it appends to the **bottom** of the rail (then
  drag-reorder if wanted). **The picker STAYS OPEN** so you can add several one-by-one.
- **Reset to default** — a **text-only** button (no icon), **accent `#00E5FF`**, ~13px,
  centered under a 1px `#34414B` divider, with a **press state**. Restores **all** glyphs in
  the **default order**.
- **Selection point is removable** like any other tool (no special lock).

## 10. The ONE flyout style (shared: name-tip · method flyout · Remove · picker · menu)

Canonical popover — see `METHOD_ACCESS §2.1`. Every rail popover uses it:

- **Surface:** fill `surface-3 #2A3744`, 1px `#34414B` border, **radius 4 (SM)**, soft drop
  shadow, Geist 12, **no pointer beak**.
- **Anchor:** **glyph**-triggered flyouts (name-tip, method, Remove) are **top-aligned to the
  glyph, 2px** to the right. The **two header flyouts** (`+` picker, grip "Close rail") open
  **UNDER the header band** instead (§2) — not top-aligned to their trigger.
- **Sizing (hug, equal padding, zero slack):**
  `width = 12 (left pad) + 20 (icon box) + 14 (gap) + MEASURED width of the longest row
  + 12 (right pad)`. The right edge is pinned to the **actual measured** longest line, so
  padding is equal both sides with no gap. A single-line tip (name / Remove) is the same
  with **no icon column** → `12 + text + 12`.
- **Rows:** icon box 20, 14 to label, `Full Name (CODE)` (UPPERCASE code), **current method
  in cyan** (no ●/□). **Row hover = a FULL-WIDTH band** (`surface-2`, edge-to-edge inside
  the border) — **not** the rail's cyan left-bar (that bar is rail-glyph-only).
- **Dismiss:** the flyout **closes when the cursor leaves both the trigger's backfill and
  the flyout** (small travel tolerance to move onto it).

---

## 11. Exit criteria

- Vertical rail, **left-locked, full height** (category bar → status bar), `#1A2430` body,
  square. Header = **zoom-rail height/tone** (`#34414B`, 32), no title, `+` left
  (semi-bold, press), grip right (r-click → Close rail).
- 14 glyphs, one thin stroke + cyan nodes + optical sizing; **Select = filled cursor**,
  **Text = serif bold T**; Wall + Elliptical arc present.
- **Method glyphs:** half-size accent triangle bottom-right; **click triangle → method
  flyout**, **click body → run remembered method**.
- **Hover → name flyout**; **right-click → `Remove <Name>` (red, text-only)**; **drag ↕ →
  reorder**; **≥24px bottom gap else 2 columns**.
- **`+` → picker:** 5-col grid, backfill 44 / gap 10 / pad 12, name under, greyed=on-rail /
  normal=removed→**adds to bottom**, **picker stays open**, **Reset (accent, text-only,
  press) → default order**, **Selection removable**.
- All popovers = the ONE flyout style (§10) with the hug/equal-pad sizing rule.
- No parser/`run_command`/tool edits — rail layout state only.
