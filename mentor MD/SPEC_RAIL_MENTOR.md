# SPECS RAIL — current-spec rail in the menu bar (mentor spec)

A horizontal rail in the **menu bar**, after the last category (`Help`), showing and
setting the **current default specs** for new dobjects: **Layer, Linetype, Color, Pen**
(pen = lineweight — the app's "Pens" terminology). It's the horizontal counterpart to
the Inspector's GENERAL fields.

Grounding: menu bar = top region (`WORKSPACE_SYSTEM §2`, `TopBottomPanel::top`); box
renderers = `THEME_SYSTEM §5` Forms / `INSPECTOR_DESIGN_MENTOR.md §5`; tokens = THEME §5.
**No raw numbers — every value is a named token in `theme.rs`.** App-layer only; the rail
reads/sets existing current-layer/linetype/color/pen state and reuses existing pickers.
It is **not** a titled surface → **no header band**.

---

## 0. Modes & build staging (updated 2026-07-13)

The rail is **selection-aware**, like AutoCAD's Properties toolbar — **two modes**:

**Mode A — with a selection (dobjects selected):** the rail shows the **selected
dobjects'** Layer / Linetype / Color / Pen. If the selection has mixed values for a
field, that box shows **`Various`**. Choosing a value from any box **applies it to the
selected dobjects** (move layer · set colour · set linetype · set pen). This is
**app-layer** — reuse the **Inspector's existing selected-dobject property-edit path**
(the Inspector already edits exactly these). **No frozen edits.** → **Phase 1.**
*(Agent: confirm that Inspector edit path exists and is reusable; it should.)*

**Mode B — no selection (defaults for new dobjects):**
- **Layer box** — live: ▼ **sets the active layer**; the 3 toggles flip the **active
  layer's** visibility/freeze/lock. → **Phase 1.**
- **Color / Linetype / Pen** — **Phase 2 (GREENLIT 2026-07-14):** these become **live** —
  picking a value sets the **current_\*** override so new dobjects draw with it; picking
  `By Layer` resets to ByLayer. See **§11**.

**Net:** Color/Linetype/Pen function in **both** modes — apply-to-selection (Mode A) and
set-current-default (Mode B, Phase 2). Layer box + toggles are always live.

**Phase 2 (GREENLIT — explicit freeze-relaxation, §11):** app-layer `current_color /
current_linetype / current_pen` that the no-selection boxes write, **plus ONE** read at
the dobject-creation seam. Everything else in the frozen path stays untouched.

**Reject "edit the active layer's colour/linetype/pen from these boxes"** — with a
selection you edit the *dobjects*; with no selection those boxes are inert (Phase 2).
**Never mass-recolour a layer from the rail.**

---

## 1. Placement & separation

- Lives on the **category row** of the menu bar, immediately **after the last category**
  (`Help`).
- **Flush:** 0 spacing top/bottom — the rail tray **fills the category-row height**; the
  category row height = the rail height.
- A **1px `border` line** separates the **top icon (QAT) row** from the **category row**,
  and that line **touches the top of the rail** (no gap).
- **Category text ↔ rail text consistency:** the category menu labels (`File … Help`) and
  the rail box text are the **same size** (Geist 13 / `body`) and **vertically aligned to
  the same centre line**, so the categories and the rail read as one continuous row (they
  currently sit slightly higher / at a different size than the rail text).

---

## 2. The tray (one unified surface)

Every box **and** the grip sit on **one tray surface** so the rail reads as a single
object, clearly distinct from the category text.

- **Tray fill = the separation-line tone (`border` #34414B).** (Same colour as the line
  above it — deliberate, for cohesion.)
- **Square corners — NO radius on the tray.** Height is **near the category-row height but
  inset a few px** (top near the separation line; small margin **below** for the shadow —
  see the shadow bullets). Still reads as a **segment of the menu bar**, not a floating
  pill — just not touching the row's bottom edge, so its shadow stays inside the bar.
- Boxes are **recessed dark fields** on the tray: fill `surface-0 #141C25`, radius
  **sm (4)**, height ~26 (centred in the tray). The tray tone shows in the gaps between
  boxes and around the grip → the "one object" read.
- No per-box outer border needed (dark box on lighter tray is enough separation).
- **Shadow (added 2026-07-14):** the tray casts a **visible drop shadow** (bottom + right,
  soft ~4–6px, dark ~40–50%) to lift it off the menu-bar chrome — same treatment as the
  canvas rails (`CANVAS_RAIL §1`).
- **Shadow must stay INSIDE the menu bar (revised 2026-07-14):** because the tray was exact
  category-row height, its bottom shadow **spilled down onto the canvas-rail dock** below.
  Fix: **shorten the tray** — inset it a few px within the category row (margin below,
  keep the top near the separation line) so the drop shadow lands on the **chrome within
  the bar** and does **not** reach the canvas rails on the next line. *(This trades the
  earlier exact-flush height to contain the shadow — the shadow containment wins.)*

---

## 3. Boxes (default order — Layer · Linetype · Color · Pen)

Each reuses the THEME §5 / Inspector §5 renderer. **Solid ▼ dropdown arrow** —
**unified** glyph, one size + tone (`text-muted`), on every box (Inspector §4 arrow).

**a. Layer** — round **color swatch** (13, circle) + layer name (Geist 13) + **3 state
toggles** (§4) + ▼. The ▼ opens the **layer picker**. **Name truncation: max 8 letters +
`…`, then an 8px gap** before the toggles. *(Same 8-letter/8px rule for any other name
in the rail.)*

**b. Linetype** — **dash-vector preview FIRST** + name (`By Layer` / assigned) + ▼ —
**same element order as the Pen box** (preview → value → arrow), and matches Inspector §5
(preview-first). ▼ = linetype picker.

**c. Color** — round **color swatch** + value (`By Layer` / `ACI n` / `RGB #…`) + ▼.
**Click the swatch → colour wheel** (reuse the existing colour picker). ▼ = quick colour
options.

**d. Pen** (lineweight) — short **thick preview** of the linetype at the pen width +
value (`0.25 mm` / `By Layer`, Mono 11) + ▼ = pen-width picker.

**Matched preview length (INSPECTOR §5).** The **linetype dash preview (b)** and the
**pen thick preview (d)** use **ONE shared fixed length token** — they are the **same
length** as each other and don't drift. Keep it compact (~**28px**), not the longer,
mismatched lengths currently in the app.

**Pen/lineweight must actually RENDER.** Setting a pen width (Mode A on selection, or
Mode B current-\*) must change how the dobject **draws** — its stroke width scales with the
pen value. If the value is written but the **canvas renderer ignores lineweight** (draws
every dobject at a fixed width), that renderer gap is the real bug — the same test applies
to the Inspector's Line Weight field. Fix the render, or flag it if lineweight display is
a separate feature the canvas doesn't yet support.

**Swatch = round (circle), 13px** — deliberate departure from the Inspector's square
swatch (owner choice).

---

## 4. Layer state toggles (clickable; act on the current layer)

Mirror the Layers panel's per-layer state columns, for the **current** layer. Each is a
click-toggle:

| State | ON / active | OFF / negated |
|---|---|---|
| **Visibility** | **lit bulb, amber `#E0B020`** (with rays) | **grey unlit bulb** (outline, no rays) |
| **Freeze** | **cyan snowflake** (`accent`) = frozen | **grey snowflake + diagonal slash** = thawed |
| **Lock** | **lock** (muted) = locked | **grey lock + diagonal slash** = unlocked |

- The **amber bulb** is a **sanctioned colour exception** (we otherwise hold cyan as the
  only accent) — approved for the "on" state.
- Icons ~15px, thin stroke. The "negated" state is greyed with a slash; the "active"
  state is the plain coloured symbol.
- **Spacing between the three toggles is doubled** (≈16px, vs the ~8 used elsewhere) so
  they read as distinct tap targets, not a cluster.

---

## 5. Grip & close behaviour

- **Grip (shared with the canvas rails):** at the **far right of the tray**, **part of the
  tray** (same fill), full tray height. **5 horizontal lines, each 5px wide × 1.5px tall,
  1.5px vertical gap** (stack ≈ 13.5px, centered), **dark tone `#1A2430`** (surface-1, on
  the `#34414B` tray — a step darker than the old `#223040`). The grip sits **`grip_edge` =
  5px from the tray's right edge**. *(Updated
  2026-07-14 — the earlier 3×1/2px read too tiny; this is now the one shared grip for the
  Specs rail and all canvas rails.)*
- **Right-click the grip → a 2-item menu ONLY:**
  - **"Close specs rail"** → closes the **entire rail** (reopen via the Tools toggle).
  - **"Reset"** → restores the **default display of all 4 bars** (brings back any
    individually-closed bars, in default order).
  - **Do NOT list the individual bars** in this menu — just those two items.
- **Right-click a box → "Close"** — hides just that box; bring it back via **grip → Reset**.
- **Tools menu → "Specs rail"** toggle shows/hides the whole rail (checkbox row, §8 of
  MENU_DROPDOWN — cyan check on / empty box off). **This must exist** — it's the only way
  to reopen the rail once closed.

---

## 6. Reorder

- The four boxes **drag to reorder** within the tray (same interaction as the command
  rails). Order persists.

---

## 7. What it controls

Sets the **current defaults** applied to new dobjects: current **layer** (+ its
visibility/freeze/lock), current **linetype**, current **color**, current **pen**
(lineweight). Reads/writes the existing app state; the pickers reuse existing selection
UI (layer list, linetype list, colour picker/wheel, pen widths).

---

## 8. Exit criteria

- Rail sits after `Help`, **flush** to the category row; separation line touches it;
  one **unified tray** (tray tone = line tone) holds all boxes **+ the grip**.
- Four boxes (Layer/Linetype/Color/Pen) with the §3 renderers; **round swatches**;
  **unified solid ▼**.
- Layer toggles: amber bulb on / grey bulb off · cyan snowflake frozen / grey+slash
  thawed · lock locked / grey+slash unlocked — each toggles the current layer.
- Grip = 5 lines; right-click grip → box show/hide + Close rail; right-click box →
  close box; boxes **drag-reorder**; **Tools "Specs rail"** toggle.
- **Phase 1 scope (§0):** Layer box ▼ sets active layer + 3 toggles flip the active
  layer's states (live); Color/Linetype/Pen boxes **display resolved `ByLayer`
  read-only** with **inert ▼** (colour wheel / pickers for those are Phase 2). Layer ▼
  picker is live.
- No header band. **Phase 1 touches nothing frozen.** Phase 2 (§11) adds exactly **one**
  read at the creation seam — nothing else in the frozen path.

---

## 11. Phase 2 — current specs for new dobjects (GREENLIT 2026-07-14)

Makes the **no-selection** Color / Linetype / Pen boxes set the **current defaults** that
new dobjects draw with — the standard "current property" behaviour.

**a. App-layer state.** Add `current_color`, `current_linetype`, `current_pen` on the app
(each = `ByLayer` **or** an explicit value; default `ByLayer`).

**b. No-selection write (rail).** With nothing selected, the Color/Linetype/Pen boxes are
**live**: picking an explicit value sets that `current_*`; picking **`By Layer`** resets it
to ByLayer. The box shows the current value (explicit or `By Layer`). Colour swatch → the
ACI wheel (same as Mode A). *(Layer box already sets the active layer.)*

**c. The ONE frozen touch — creation seam.** At the **single** point where a new dobject's
`Style` is stamped, read `current_*`: if an axis is set to an explicit value, use it;
otherwise `ByLayer` (active layer, as today). **This is the only edit to the frozen zone —
the agent must show the exact diff; command/parser/tool logic is otherwise untouched.**

**d. Sticky.** `current_*` **persists until redefined** — new dobjects keep drawing with
the current specs until the user changes them (or resets an axis to `By Layer`). Not a
one-shot.

**e. Read-back (consistency with Mode A).** A dobject created with an explicit `current_*`
carries that override, so **selecting it shows the explicit colour/linetype/pen, not
`By Layer`** — exactly matching the selection-aware display (§0 Mode A).

**Exit check (Phase 2):** with nothing selected, picking a colour/linetype/pen sets the
current default; subsequent new dobjects draw with it and **keep** doing so until changed;
selecting such a dobject reads back the explicit value (not ByLayer); `By Layer` resets an
axis; the diff to the frozen creation path is a **single** `current_*` read and nothing
else.
