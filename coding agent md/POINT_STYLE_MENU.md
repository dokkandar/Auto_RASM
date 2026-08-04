# POINT STYLES — as-built design + handoff

> **One file per menu.** Living, as-built spec for **point styles** (the PDMODE
> glyph set, the draw-rail Point picker + Size%, and the Divide/Measure glyphs).
> Single hand-off artifact for the UI mentor — update THIS file on any change.
> Design authority: `mentor MD/POINT_STYLE_MENTOR.md` (mentor-owned, read-only;
> marked "AS SHIPPED & owner-verified 2026-07-24").

- **Status:** shipped + owner-verified.
- **Code:** `cad_app/src/app.rs` — decode `paint_point_style` (~30920), name
  `point_style_name` (~30906), size `point_half_px` (~30956) / `point_half_world`
  (~30970), GPU `point_style_segments` (~30980), picker
  `render_point_style_picker` (~23792), apply
  `apply_point_style_to_selection` (~23877), prompt `point_prompt` (~23896).
  State: `current_point_style:u8` (default 0), `current_point_size:f32` (default
  −5.0 = 5% of view).

---

## 1. PDMODE glyph set (8 styles)
| # | Name | PDMODE |
|---|------|--------|
| 1 | Dot | 0 |
| 2 | Plus | 2 |
| 3 | Cross | 3 |
| 4 | Circle · Dot | 32 |
| 5 | Circle · X | 35 |
| 6 | Square · Dot | 64 |
| 7 | Square · X | 67 |
| 8 | Circle + Square | 96 |

Decode (`paint_point_style`): `base = pdmode & 7` (2=plus, 3=cross, 0=dot),
`& 32` adds circle, `& 64` adds square; centre dot for base-0; circle inscribed
to 0.9× when combined with a square. Matches mentor §1/§3 exactly.

## 2. Size (PDSIZE convention)
- `point_half_px`: size<0 → |size|% of viewport height; size>0 → drawing units ×
  scale; size==0 → 5% default; clamped 2…half-viewport. Slider default 5%, range
  1–20%.

## 3. Render dispatch — UI stroke vs object stroke
- **UI tiles** use `RAIL_ICON_STROKE` **0.75** (line-art), 30px tiles, current =
  2px cyan border, hover = `SURFACE_2` backfill.
- **Canvas** renders at the **object stroke** via the helpers at all four sites:
  solid render, selected/marker render, GPU line-buffer path
  (`point_style_segments` + `point_half_world`), and the live current-tool
  preview. No more universal `+` — every site dispatches by `pt.style` (incl. the
  GPU site the mentor flagged).

## 4. Draw-rail Point picker + method triangle
- The Point glyph gets the corner-fold method triangle (`has_tri` true for
  `point`); triangle → opens the picker (`open_point_picker`), body → runs the
  command. Picker positioned right of the band; stays open, closes on Esc /
  click-outside. Picking a tile sets `current_point_style` + applies to
  selection; the **Size row** (slider + DragValue %) sets `current_point_size` +
  applies. A `[ Style ]` command-pill chip also opens it.

## 5. Divide + Measure glyphs
- **Divide** (`GlyphKind::Divide`): object line M3 12→21 12, end bars x=3/x=21,
  **3 accent marker dots** (r1.8) at x=7.5/12/16.5. Matches §7.
- **Measure** (`GlyphKind::Measure`): object line M3 11→21 11, end bars, 3 accent
  dots at x=8/13/18, plus a dimension cue under the first step. Matches §7.
- Registered as commands `divide`/`measure`. The Divide/Measure flyout drops
  actual points in the current point style/size (its point-type grid writes
  `current_point_style`; size % writes `current_point_size`).

## 6. Known deltas vs POINT_STYLE_MENTOR.md
The feature is marked as-shipped/owner-verified in the mentor doc and matches
closely. Minor observations:
1. **Divide/Measure menu location:** `divide`/`measure` map through
   `modify.divide`/`modify.measure` aliases — the `modify.` prefix suggests they
   live under **Modify**, not the Draw/Point family §7 assumed (mentor allowed
   either; confirm intended location).
2. **Circle+Square inscribe ratio** 0.9× vs the §2 note (~0.91) — effectively
   equivalent, not a real delta.
3. **GPU dot/circle approximation** (tiny plus / 20-gon) — acknowledged in the
   mentor's shipped note.
4. **Inspector tile-picker upgrade (§6 nice-to-have):** the Inspector Point
   fields remain plain numeric editors; the tile picker lives in the draw-rail
   flyout + Divide/Measure panel. Explicitly optional in the mentor.

## 7. Deferred / open
- Point size/style don't persist across app restarts (needs an env var) —
  tracked in LAYER_MENU / DIVMEASURE too.
- Optional: upgrade the Inspector Point fields to the tile picker (§6).
- Confirm Divide/Measure intended menu home (Modify vs Draw/Point).
