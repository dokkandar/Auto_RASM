# DIVIDE / MEASURE MENU — as-built design + handoff

> **One file per menu.** Living, as-built spec for the combined **Divide /
> Measure** flyout. Single hand-off artifact for the UI mentor — update THIS
> file on any change.

- **Status:** shipped (KERNEL_EDITS #066). **Code:** `cad_app/src/app.rs` —
  `render_divmeasure_dialog` / `divmeasure_panel_body` / `apply_divmeasure`,
  `divmeasure_positions`. Dockable dialog (`divmeasure_dock_state`). Commands:
  `Command::Divide` (`divide`/`div`) and `Command::Measure` (`measure`/`me`).
  Curve pick + value entry driven by `PtDistribState`.
- **Kernel:** `PathAnchor { Start, Middle, End }`.

---

## 1. Method
One flyout serves both: **`divmeasure_is_measure`** = false → **Divide** (N
equal segments), true → **Measure** (fixed length along the curve). Toggle chip
switches method (accent-when-on).

## 2. Controls
- **Count** (`divmeasure_count`, default 6) — Divide: number of segments.
- **Distance** (`divmeasure_dist`, default 10) — Measure: segment length.
  Both accept a **typed value OR a 2-point pick** (project rule).
- **Point vs Block** — `divmeasure_use_block` + `divmeasure_block_idx`: place
  point markers (PDMODE/PDSIZE style) OR instances of a chosen block. Point
  type/size + color/layer editable (accordion: two toggles for point vs block).
- **Start anchor** `divmeasure_anchor` (Start / Middle / End) — where marks
  begin along the curve; cyan anchor square at the first/centre/last vertex.
- **Group** (`divmeasure_group`) — commit the marks as one group.
- **Break** (`divmeasure_break`) + **Remove marks** (`divmeasure_remove`) —
  split the curve at the marks (lines/arcs/polylines chain via `split_at`;
  **circles break into arcs between consecutive marks by angle** since
  `split_at` errors on a full Circle). **Ellipse break is NOT implemented.**

## 3. Behaviour
- A pre-selected dobject seeds the curve; otherwise the command prompts to pick.
- Ghost preview of the marks; canvas click applies (`apply_divmeasure(obj_idx)`).
- After apply it **deselects** (owner-fixed — previously stuck selected).
- Measure arranges marks along the path from the anchor end.
- The live prompt / state (`ptdist_state`) is listed in `any_edit_active` /
  `any_command_active` so the prompt survives per-frame (the original
  "prompt set then immediately cleared" bug).

## 4. Deferred / open
- **Ellipse break** not implemented (circle + line + arc + polyline are).
- Point size/style don't persist across app restarts (needs an env var).
