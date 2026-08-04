# SPECS RAIL — as-built design + handoff

> **One file per menu.** Living, as-built spec for the **Specs rail** (the
> current-spec boxes on the category row after Help). Single hand-off artifact
> for the UI mentor — update THIS file on any change. Design authority:
> `mentor MD/SPEC_RAIL_MENTOR.md` (mentor-owned, read-only).

- **Status:** shipped. Phase 1 live (Layer/Color live; Linetype/Pen selection-
  aware). Phase 2 current-* overrides partially wired (Color only).
- **Code:** `cad_app/src/app.rs` — `specs_rail` (~10308), call site (~35546)
  inside the menu-bar `ui.horizontal`, right after Help. `enum SpecsBox {Layer,
  Linetype, Color, Pen}` (~30491). `SPECS_TRAY_H = 30` (~30451). Creation seam
  `stamp_fresh_style` (~25079) reads `doc.current_*`.

---

## 1. Placement & tray
- Sits on the **category row, after Help** (`specs_rail_open`, default true).
- **Unified tray:** one surface, fill `BORDER` (`#34414B`), **square corners**,
  height `SPECS_TRAY_H` 30 (shortened 1px bottom to contain the shadow); drop
  shadow on a Middle-order layer, 1px reach.

## 2. Boxes (order Layer · Linetype · Color · Pen)
- Recessed `SURFACE_0` fields, radius SM, height **25**, centred; accent hover
  stroke; unified solid `pp_arrow` ▼. Matched preview length **28px** shared by
  Linetype + Pen. Widths: Layer 208 · Linetype 156 · Color 138 · Pen 140.
- **Drag-reorderable** (`SpecsDnd`) and each **right-click-closable**.
- **Layer:** round colour swatch (r6.5), truncated name (≤8 + `…`), **4 state
  toggles** in the Layer-menu order **On · Frz · Lck · Plot** (on/off · frozen/
  thawed · locked/unlocked from owner SVG textures; **Plot = the Layer-menu
  hand-drawn line-art via `lyr_glyph_plot`**), toggle spacing 28; ▼ → layer
  picker. The **Plot toggle sits 32px from the ▼ arrow** (`plot_c =
  arrow.left() − 32`, owner); box width **252**. **Live in both modes** (each
  toggle flips the shown layer's flag).
- **Color:** round swatch + label (`By Layer`/`By Block`/`ACI n`/`#RRGGBB`); body
  click → ACI wheel; ▼ → popup ("By Layer" reset + "Pick ACI color…"). **Live
  (Phase 2 wired).**
- **Linetype:** label FIRST, then dash preview 8px after the name (owner tweak —
  name→preview); ▼ → picker ("By Layer" + linetype list).
- **Pen:** thick preview FIRST (28px), then value in Mono (`data_code`); ▼ →
  picker (By Layer / By Block / Default + 10 mm presets).
- **Grip (far right):** full tray height, `paint_rail_grip` at 5px inset; right-
  click → "Close specs rail" + "Reset" (Reset restores all 4 bars, default order).

## 3. Mode handling (selection-aware)
- **With selection:** `shared_style` resolves values, shows **`Various`** on
  mixed; edits route through `props_apply`.
- **No selection:** **Color** reads/writes `doc.current_color` (live); but
  **Linetype and Pen read/write the ACTIVE LAYER's** own linetype/lineweight (so
  the rail and Layer menu never diverge).

## 4. Known deltas vs SPEC_RAIL_MENTOR.md (for reconciliation)
1. **Linetype element order:** mentor §3b wants **preview → value** (preview-
   first, matching Pen + Inspector); as-built is **name first, then dash preview**
   (explicit owner-request comment). Intentional owner deviation, but breaks the
   "same element order as the Pen box" rule.
2. **No-selection Linetype/Pen semantics — ✅ owner-DECIDED 2026-08-04: do
   Phase 2.** Owner: *"reject editing the layer; only new-draw dobjects adopt the
   current specs."* So the no-selection Linetype/Pen boxes MUST write
   `doc.current_linetype` / `doc.current_lineweight` (exactly like Color already
   writes `doc.current_color`) — new dobjects pick them up at the creation seam
   (`stamp_fresh_style`). **The current as-built (editing the active layer) is now
   a confirmed bug to fix** — plumbing already exists (`current_linetype`/
   `current_lineweight` are read at the seam), only the rail write-path changes.
   ⏳ **Implementation pending (small, scheduled) — see §5.**
3. **Layer toggles rendered from SVG textures** (shared with the Layer menu)
   rather than the amber-bulb/cyan-snowflake vector art in §4 — appearance lives
   in the texture assets; verify they encode the §4 states.
- Everything else matches: placement after Help, unified square tray + shadow
  containment, round swatches, unified ▼, 28px matched preview, grip 5px inset +
  2-item menu, drag-reorder, Tools toggle, `Various` handling, Mode-A
  `props_apply`.

## 5. Deferred / open
- **★ Phase 2 (owner-decided 2026-08-04, do next):** change the no-selection
  Linetype/Pen write-path from `active_layer.linetype/lineweight` →
  `doc.current_linetype`/`doc.current_lineweight` (mirror the Color box). Reject
  editing the layer; only newly-drawn dobjects adopt the current specs. Small
  change — the read side (`stamp_fresh_style` creation seam) already consumes
  `current_*`.
- Also update the mentor's §11 as reconciled (this now matches the mentor's
  Phase 2 intent).
- Confirm Layer-toggle textures encode the §4 amber-bulb / cyan-snowflake states.
