# ARRAY MENU — as-built design + handoff

> **One file per menu.** Living, as-built spec for the **Array** dialog. Single
> hand-off artifact for the UI mentor — update THIS file on any change.

- **Status:** shipped. **Code:** `cad_app/src/app.rs` — `render_array_dialog` /
  `array_panel_body` (grep `array_`). Dockable dialog on the DIALOG_STANDARD
  dock shell (`array_dock_state`, floats by default, dockable L/R like the
  Inspector). Opened by the Array modify command; registered in `dock_order`.
- **Kernel enums:** `ArrayMethod { Linear, Polar, Path }`, `PathAnchor {
  Start, Middle, End }`.

---

## 1. Method selector
Three methods (glyph row, accent-when-active): **Linear · Polar · Path**
(`array_method`). Pickfirst — a selection made before running Array seeds the
source; the array previews as a ghost before Apply.

## 2. Per-method controls
- **Linear** — `array_cols` × `array_rows` (default 10×10), spacing `array_dx` /
  `array_dy` (default 50).
- **Polar** — `array_center` (or `array_pick_center` → click on canvas),
  `array_count`, `array_fill_deg` (fill angle), `array_rotate_items` (rotate each
  copy to face the centre).
- **Path** — pick a curve (`array_pick_path` → `array_path_idx`); count OR
  measured distance (`array_path_measure`, `array_path_dist`); `array_path_align`
  (align items to the path tangent); **start anchor** `array_path_anchor`
  (Start / Middle / End — the first/centre/last vertex, cyan anchor square).

## 3. Common toggles
- `array_copy` — leave the source in place (copy vs move semantics).
- `array_group` — commit the result as one group.
- Any width/distance/count value accepts a **typed value OR a 2-point pick**
  (project rule — see memo `feedback_autorasm_value_or_two_points`).

## 4. Apply / ghost
Ghost preview follows the live controls; canvas click / Apply commits. After
apply the tool loops back AutoCAD-style (or deselects per the flow). Read the
code for the exact commit path.

## 5. Deferred / open
- (Track any open items here as they arise.)
