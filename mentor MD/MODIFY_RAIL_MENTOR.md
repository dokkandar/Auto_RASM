# MODIFY RAIL — the vertical left tool rail (mentor spec)

The **Modify** analog of the Draw rail. **Every rail rule is INHERITED from
`DRAW_RAIL_MENTOR.md`** — placement (left-locked, full height), header (`+` left / grip
right, hover-only band + cyan left bar), method triangle → method flyout (§4), hover
name-tip (§5), right-click `Remove <Name>` (§6, danger red), drag-reorder (§7), ≥24px /
2-column overflow (§8), the `+` Add-glyph picker (§9), the ONE flyout style + hug-sizing
(§10). **Do not restate those — read the draw-rail doc.** This doc specifies only what is
Modify-specific: the glyph set, the default order, and the method-bearing tools.

Scope: app-layer. Icons come from the single `icon_for` source (`draw_cmd_glyph` /
`ModifyGlyph`, mirroring the draw rail). Add/remove/reorder = the rail's own layout state
(persist it, separate key from the draw rail). No parser / `run_command` / tool edits.

---

## 1. Default order (top → bottom) — the existing `MODIFY_CMDS` order

Move · Copy · Rotate · Scale · Mirror · Stretch · Align · Trim · Extend · Fillet ·
Chamfer · Offset · Join · Break · Lengthen · Reverse · Array · Match properties ·
Change layer · Erase · Make block · Insert block · Explode  **(23 tools)**.

23 tools is tall — the ≥24px-bottom / **2-column overflow** rule (`DRAW_RAIL §8`) will
engage on shorter screens.

## 2. Method-bearing tools (corner triangle → method flyout)

- **Fillet** and **Array** get the **accent corner-fold triangle** (`DRAW_RAIL §4`): click
  triangle → method flyout, click body → run remembered method.
- **Array** — method flyout = **Rectangular (R)** + **Polar (PO)** (Path deferred). See §2.1.
- All other modify tools are single click-to-run (no triangle).

### 2.1 Array methods — Rectangular + Polar (Step 3)

- **Labels** (`Full Name (CODE)`, `METHOD_ACCESS §1`): **`Rectangular (R)`** · **`Polar (PO)`**.
- **Construction glyphs** (flyout, **grey**, icon box 20; normalized ±8):
  - **Rectangular** — 2×2 grid: `5.5×5.5` squares at `(-7,-7)`, `(1.5,-7)`, `(-7,1.5)`,
    `(1.5,1.5)`. *(Same family as the base Array glyph §4.17, at method size.)*
  - **Polar** — *faint* circle r7 + grey centre dot r1.3 + **six** grey `2.4×2.4` squares at
    the six points on the circle (0/60/120/180/240/300°): `(7,0)`,`(3.5,∓6.06)`,`(-3.5,∓6.06)`,`(-7,0)`.
- **Current method = cyan LABEL** (`METHOD_ACCESS §5`); flyout glyphs stay grey (accent off, §3).
- **Sizing = the standard hug rule** (`METHOD_ACCESS §2.1` / `DRAW_RAIL §10`): equal **12px**
  L/R padding, the **right edge pinned to the MEASURED longest row** (`Rectangular (R)` here)
  with **zero slack** — the right pad starts immediately after the longest line, same as every
  flyout. (This is automatic via `flyout_methods`, but it must hold — verify no right slack.)
- The **rail Array glyph is method-aware** — it renders the **current** method's glyph
  (Rectangular grid *or* Polar), exactly like Circle shows CR/3P. Default = **Rectangular**.
  **On the rail it carries the cyan accent** (like every rail glyph): Rectangular = source
  (top-left) cell cyan (§4.17); **Polar = the centre dot cyan**. Grey only in the flyout.
  (See the accent-context rule in `DRAW_RAIL §4` — rail = cyan, flyout/picker = grey.)
- Picking a method → **`dispatch_method("array", method)`** sets `command_method` (persists
  as the default; `METHOD_ACCESS §1`); the rail glyph + command-bar pill follow.
- **UI scope only:** this wires the flyout + method dispatch. The **Polar-array GEOMETRY**
  (building the circular pattern) is **tool-layer** — if the array tool can't yet produce a
  polar array, that's engine work under the command-line exception (log in `KERNEL_EDITS.md`),
  separate from this flyout. The flyout just selects + dispatches the method.

## 3. Glyph design language (Modify)

> **PIXEL-PARITY WITH THE DRAW RAIL — CRITICAL (the two rails sit side by side).**
> The modify glyphs MUST render **identically** to the draw glyphs in every metric:
> - **Same icon box** — `GLYPH_BOX = 24` (optical envelope r12), the SAME value the draw
>   rail uses. Do **not** use a different box or each glyph's natural bounding size.
> - **Same fill %** — every glyph fills ~85% of that box (optical sizing), so a modify icon
>   is the **same visual size** as a draw icon. A compact glyph (small square) is scaled UP
>   to the envelope; nothing renders smaller/larger than its neighbours.
> - **Centred** — centre each glyph's **bounding box** in the band (optical centring). It
>   must sit centred horizontally in the 44-wide band, not left-shifted (Array was off).
> - **Wide line-tools exception** — the horizontal line-tools **Extend** and **Trim** render
>   **wider than the 24 box** (up to ~±15), filling more of the 44-wide band, so their
>   extended/trimmed segments are legible. Height stays ~24; keep them centred.
> - **Same stroke** — `RAIL_ICON_STROKE` **0.75**, NOT the old rail's 1.6. Grey `#C2CAD2`.
> - **Same row rhythm** — the modify rail's **header height, glyph band height, and row
>   pitch are IDENTICAL to the draw rail**, and both rails start their first glyph at the
>   **same y**. Result: placed next to the draw rail, the glyph **rows align horizontally**
>   and every icon matches in size + weight. If they don't line up, a metric diverged — make
>   it read from the SAME shared const the draw rail uses, don't re-derive it.

Same as the draw rail's §3.1 base: **one thin uniform stroke `RAIL_ICON_STROKE` 0.75**
(non-scaling, round caps), tone `#C2CAD2`, optical envelope ≈ r12, `faint` = same stroke at
~0.34 opacity, `dashed-ghost` = grey `#C2CAD2` dashed at ~0.75 opacity.

**The one difference from Draw:** modify tools act on existing objects, so **cyan
`#00E5FF` marks the OPERATION** (the arrow / axis / pivot / copy / cut / result / base-
point), not a pick-point. The subject stays monochrome. Exceptions noted per glyph below
(Move & Rotate are fully grey — the owner chose no accent on those).

**The cyan accent is RAIL-ONLY** (like the draw rail's `dot`). In the **Add-glyph picker,
menus, and palette every modify glyph renders FULLY GREY** — the operation-accent is
switched off, exactly like the draw picker. Since modify accents are *strokes* (arrows/axes),
not just dots, route the accent colour through the **same context flag** as the draw `dot`
so a whole glyph greys out in the picker — don't only grey the dots.

## 4. Glyph geometry — apply to ALL 23 (normalized ±12 box)

Grey = `#C2CAD2` stroke; **CY** = `#00E5FF` stroke/fill; *faint* = 0.34; *ghost* = grey
dashed. Arrowheads are small filled triangles in their line's colour.

1. **Move** *(all grey)* — 4-way arrow: lines `(0,±9)`,`(±9,0)` + grey arrowheads at the 4 tips.
2. **Copy** — back square `rect(-9,-2, 11×11)` grey; front **CY** square `rect(-2,-9, 11×11)`.
3. **Rotate** *(all grey)* — bold ¾-circle arc `M0,-8.5 A8.5,8.5 0 1 1 -8.5,0`; a **big grey arrowhead** at the `(-8.5,0)` end pointing up `M-8.5,-4.2 L-11.1,0.6 L-5.9,0.6 Z`; a **15°-tilted** square `rect(-3.4,-3.4, 6.8×6.8) rotate(15)` at centre. *(Owner change — bigger arrowhead.)*
4. **Scale** — small square `rect(-9,-9, 8×8)` grey; *faint* large square `rect(-9,-9, 18×18)`; **CY** diagonal arrow `(-1,-1)→(8,8)` + head.
5. **Mirror** — grey triangle `M-10,-8 L-3,0 L-10,8 Z`; grey **dashed** axis `x=0 (±10)`; **CY** mirrored triangle `M10,-8 L3,0 L10,8 Z`.
6. **Stretch** — narrow solid `rect(-10,-6, 9×12)` grey; grey **ghost** of the stretched part (top `-1,-6→9,-6`, bottom `-1,6→9,6`, right `9,-6→9,6`); **CY** vector `(-1,0)→(10,0)` + head.
7. **Align** — **CY** reference edge `x=-8 (±10)`; two grey squares flush to it `rect(-8,-9,9×7)`, `rect(-8,2,12×7)`.
8. **Trim** *(wide line-tool — §3)* — grey kept line `(-15,0)→(2,0)`; *faint* removed part `(2,0)→(15,0)`; **CY** cutting edge `x=2 (±8)`.
9. **Extend** *(wide line-tool — §3)* — **CY** boundary `x=14 (±8)`; short grey solid `(-15,0)→(-5,0)`; **long** grey dashed extension `(-5,0)→(11,0)`; **CY** arrowhead at `(13.5,0)` pointing right into the boundary. **The dashed extension must be the DOMINANT, legible part** (owner: it was too short).
10. **Fillet** — grey vertical `(-8,-10)→(-8,2)`; grey horizontal `(-2,8)→(10,8)`; **CY** rounded corner `M-8,2 A6,6 0 0 0 -2,8`. *(vertical raised above the curve, both legs len 12.)*
11. **Chamfer** — same L as Fillet; **CY** straight bevel `(-8,2)→(-2,8)`.
12. **Offset** — grey rounded bracket `M-9,8 L-9,0 Q-9,-6 -3,-6 L6,-6`; **CY** parallel `M-5,8 L-5,2 Q-5,-2 -1,-2 L6,-2`.
13. **Join** — two grey segments `(-11,1.5)→(0,-1.5)` and `(0,-1.5)→(11,1.5)`; **CY** weld node `(0,-1.5)` r1.9. *(no gap = joined.)*
14. **Break** — grey `(-11,0)→(-2.5,0)` and `(2.5,0)→(11,0)`; **CY** end nodes `(-2.5,0)`,`(2.5,0)` r1.6. *(gap = broken.)*
15. **Lengthen** — grey fixed-end tick `(-10,±3.5)`; grey line `(-10,0)→(3,0)`; **CY** added length `(3,0)→(10,0)` + head.
16. **Reverse** — grey arrow `(-9,-3.5)→(8,-3.5)` + grey head; **CY** opposite arrow `(9,3.5)→(-8,3.5)` + cy head.
17. **Array** — **2×2** grid of `7×7` squares with **wide gaps (7)**, spanning **±10.5 (same height as Circle/Mirror), centred at origin**: source (top-left) `rect(-10.5,-10.5, 7×7)` **CY**; others `rect(3.5,-10.5, 7×7)`, `rect(-10.5,3.5, 7×7)`, `rect(3.5,3.5, 7×7)` grey. *(Was 3×2 + cramped + left-shifted — owner change.)*
18. **Match properties** — **imported from `match property brush.svg`** (see §5). Brush (cyan head + grey handle) + two corner-bracket squares + a grey arrow pointing into the bottom-right square (grey shaft + **filled grey arrowhead** matching the glyph arrow tips). **Head = CY**, everything else grey.
19. **Change layer** — 3 rhombus plates: top **CY** `M-8,-6 L0,-3 L8,-6 L0,-9 Z`; middle grey `M-8,0 L0,3 L8,0 L0,-3 Z`; bottom grey **dashed** `M-8,6 L0,9 L8,6 L0,3 Z`. *(no arrow.)*
20. **Erase** — **imported from `eraser.svg`** (see §5). Body lines = grey; the **tip** (filled polygon) = **fill grey + CY stroke**. **Render it ~30% SMALLER than the auto-fit** — it reads oversized next to the others.
21. **Make block** — grey **dashed** grouping box `rect(-9,-9, 18×18)`; grey contents (circle `(-2.5,-2.5) r3` + line `(2,5)→(7,0)`); **CY** base-point `(-9,9)` r2.
22. **Insert block** — grey block **`rect(-9,-9, 18×18)` — the SAME box size as Make block (§21)** (it was rendering too small); grey inner mark `M-5,5 L0,-4 L5,5`; **CY** insertion crosshair near the base corner `(-8,8)` — H `(-11..-5, 8)`, V `(-8, 5..11)`.
23. **Explode** — 4 grey **DASHED** separated sides (box ±7: top `-5,-7→5,-7`; bottom `-5,7→5,7`; left `-7,-5→-7,5`; right `7,-5→7,5`); 4 **CY LONG** outward arrows from near-centre to the corners (diagonals `±3 → ±8.6`, heads at `±10.4`). **Long + notable — not tiny points** (owner change).

## 5. The two owner-supplied SVG glyphs (trace these exactly)

Owner provided artwork for **Erase** and **Match properties**. Trace the path data below,
centre it, and scale to the same optical envelope as the coord glyphs above (in the mockup:
`translate(cx,cy) scale(S) translate(-centre)` with erase centre `(298,425)` / brush centre
`(297,420.5)`; pick `S` so the glyph reads the same size as its neighbours). Apply the rail
tones per §4.

**Erase (`eraser.svg`)** — body = grey stroke; **tip path = fill `#C2CAD2` + `#00E5FF`
stroke**:
```
tip (fill+cy stroke):  M283.2,419.9 l-12,12 c-0.8,0.8 -1.2,1.8 -1.2,2.9 c0,1.1 0.4,2.1 1.2,2.9 l0,0 l7.7,7.7 h17 l6.4,-6.4 L283.2,419.9 z
body (grey stroke):    M304.1,440.8 l20.1,-20.1 c0.8,-0.8 1.2,-1.8 1.2,-2.9 s-0.4,-2.1 -1.2,-2.9 l0,0 l-16.9,-16.9 c-0.8,-0.8 -1.8,-1.2 -2.9,-1.2 s-2.1,0.4 -2.9,1.2 l0,0 l-20.1,20.1
grey detail lines:     (298.6,445.5)-(324.7,445.5) · (302.8,429.7)-(317,415.8) · (302.1,439.1)-(304,441) · (283.1,420.1)-(281.2,418.2)
```

**Match properties (`match property brush.svg` — NEW design 2026-07-12, REPLACES the old
brush):** a brush (cyan head + grey handle) with two corner-bracket squares and an **arrow
pointing into the bottom-right square** (grey shaft + a **filled grey arrowhead** matching the
glyph arrow tips). Normalize: centre `(303.5, 421)`, scale to the envelope. It's the most
detailed glyph in the set — the whole composite fits the box; keep it centred.
```
CY (brush head):    M303.9,409.6 c-2.9,-3.2 -7.1,-5 -11.4,-5 c-6.7,0 -12.6,4.3 -14.7,10.6  M277.8,415.1 c-1,3 -1.5,6.2 -1.5,9.4 c0,0.4 0,0.8 0,1.2  M267.1,439.3 c5.5,-2 9.2,-7.2 9.2,-13 c0,-0.2 0,-0.4 0,-0.5  M305.7,431.4 c1.9,-2.9 2.9,-6.3 2.9,-9.8 c0,-4.5 -1.7,-8.8 -4.7,-12.1  M267.1,439.3 c4.6,3.1 10,4.8 15.5,4.8 c9.4,0 18.1,-4.8 23.1,-12.7  M285.9,436.6 c7.5,-1.3 13.6,-6.5 16,-13.7
grey stroke (handle/cap): M339.7,366 c-16.3,10.1 -29.8,24 -39.4,40.5  M306,412.4 c16.6,-9.5 30.6,-23.1 40.8,-39.3  M347,372.6 c0.5,-0.8 0.7,-1.7 0.7,-2.6 c0,-2.8 -2.2,-5 -5,-5 c-0.9,0 -1.8,0.3 -2.6,0.7
grey stroke (ferrule):    (304.9,399.1)-(313.5,407.7)
grey stroke (square BR):  346.3,462 · 346.3,478.6 · 320.3,478.6 · 320.3,450.9 · 332.6,450.9
grey stroke (square TL):  282.8,377.1 · 282.8,393.7 · 256.8,393.7 · 256.8,366 · 269.1,366
grey THIN ARCHES (arrow shaft + top sweep) — ⚠ see note below:  M337,457.8 c4.2,-4.5 7.7,-9.7 10.2,-15.4 c2.5,-5.7 4,-11.8 4.5,-18.1 c0.4,-6.2 -0.2,-12.6 -1.9,-18.6 c-1.7,-6.1 -4.5,-11.8 -8.1,-17 c3.8,5 6.8,10.8 8.7,16.8 c1.9,6.1 2.8,12.5 2.6,18.9 c-0.2,6.4 -1.6,12.8 -4,18.7 c-2.4,6 -5.8,11.6 -10.1,16.4 L337,457.8 z  ·  M322.1,373.2 c-7.4,-4 -15.7,-6.3 -24.2,-6.6 c-8.5,-0.3 -17.1,1.4 -24.8,5 c7.6,-3.9 16.2,-6 24.8,-6 c8.6,-0.1 17.3,1.9 25.1,5.8 L322.1,373.2 z
grey FILL (arrowhead → filled triangle, matches glyph arrow tips):  M336.1,461.1 L349.5,458.2 L335.6,447.4 Z
```
> **⚠ The 2 arches (arrow shaft + top sweep) must render THIN — do NOT `convex_polygon`/fill
> them as-is.** They are thin Bézier *crescents*; filling their raw M/c/L points (without
> flattening the curves) collapses each into an **oversized grey triangle that exceeds the
> backfill** (the current bug). Fix — pick one: **(preferred) STROKE the arch** as a thin grey
> line (~1.4, `RAIL_ICON_STROKE`) tracing the curve — matches our line-glyph style and can't
> blow up; **or** if filled, first **flatten the cubic Béziers into many small segments** so the
> thin crescent shape is preserved. Either way, **both arches stay fully inside the envelope.**
> (Only the **arrowhead** is a genuine filled triangle.)

Source files (owner's machine, not in-repo): `…/autorasm logo/eraser.svg`,
`…/autorasm logo/match property brush.svg`.

---

## 6. Exit criteria

- Vertical modify rail identical in behaviour to the draw rail (`DRAW_RAIL §11`) — same
  header, hover, name-tip, Remove, reorder, overflow, add-picker, flyout style — separate
  layout-state key.
- 23 glyphs per §4/§5, one thin 0.75 stroke, cyan on the operation, Erase + Match-props
  traced from the supplied SVGs; **Insert block sized to match** the set.
- **Fillet + Array** show the method triangle → method flyout; Array's method list wired but
  **Polar TBD**.
- Default order = `MODIFY_CMDS`. No parser/`run_command`/tool edits.
