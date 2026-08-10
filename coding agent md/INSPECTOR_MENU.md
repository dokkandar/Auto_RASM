# INSPECTOR MENU — as-built design + handoff

> **One file per menu.** Living, as-built spec for the **Inspector** (properties)
> panel. Single hand-off artifact for the UI mentor — update THIS file on any
> Inspector change. Design authority: `mentor MD/INSPECTOR_DESIGN_MENTOR.md`
> (mentor-owned, read-only). The Inspector is also the **template** the shared
> `DIALOG_STANDARD` foundation was distilled from — its field primitives
> (`pp_box`, `pp_num_field`, `pp_section`, `pp_arrow`) are reused by every dialog.

- **Status:** shipped + owner-verified; the reference for the 24px field-box
  standard used across all dialogs.
- **Code:** `cad_app/src/app.rs` — floating path `render_info_panel`
  (~16219); docked path `render_dock_columns`/`dispatch_dock_body`
  (~16198/16171); shared body `inspector_body` (~16283) → `render_props_body`
  (~18137). Field primitives are top-level free fns at the head of the file
  (`pp_row` 52, `pp_num_field` 147, `pp_box` 214, `pp_arrow` 74, `pp_section`
  355). Tokens in `cad_app/src/theme.rs`.

---

## 1. Entry points
- **View menu** panel toggle ("Inspector"); dockable **Right** (default) or
  **Left** (`alt_region: Some(Left)`), or floats. Part of the dock stack.
- Not a parser command — it is a passive panel (never consumes canvas clicks).

## 2. Window & chrome (DIALOG_STANDARD)
- `DockConfig` `base("inspector","Inspector", collapsible:false, w:264,
  maxw:520)`, `rail_header:true`, `flush_body:true`. **264px** wide (the shared
  panel width), grows to **520** max.
- Rail-style header (fill `#34414B`, ~30–32px) via `rail_header:true` (delegated
  to `dock.rs`); casts the canvas-facing edge shadow when docked.
- **collapsible:false** — the Inspector itself does not collapse to header (it is
  the always-on properties surface).

## 3. Body layout
- **Padding frame:** L/R = 16 (`PANEL_EDGE`), top = **12** (`HEADER_TO_PILL`),
  bottom 16.
- **Empty state:** muted "No selection — click a dobject to edit its properties."
- **Type pill:** full-width capsule, height 18 (`PILL_H`), radius 9 (full
  capsule), fill accent @ ~10%, centred `caption()` (Geist 11/500) in **accent**.
  Text = `inspector_badge_text`: `Line` / uniform `Line (3)` / `Mixed (5)`. Then
  12px (`PILL_TO_SECTION`) to the first section.
- **Scroll area:** docked fills height; floating caps at `scroll_max_h`.

## 4. Sections (`pp_section`, collapsible, divider-above-all-but-first)
- **GENERAL** (open, no divider): Layer · Color · Line Type · Lt Scale · Line
  Weight · Visible. Honours the property search filter.
- **GEOMETRY** (single-selection only, divider): **Line** (Start/End headers, X
  pair, Y pair, derived Length + Angle) and **Circle** (X/Y headers, Center pair,
  Radius, derived Area) have real renderers; **every other geom type falls
  through to raw `monospace(describe(..))`** (see §7).
- **HATCH** (only when uniform `tag==7`, collapsed, divider) — the **only**
  type-specific section wired into the dispatch.
- **MISC** (single-selection, collapsed): `Handle 0x…` + `Index #…` via `pp_kv`.
- Multi-select non-uniform: "Mixed types — only general properties apply."

## 5. Field-box standard (★ the canonical primitives — reused by every dialog)
- **`pp_box`** (app.rs 214) — the bordered field: **24px tall**
  (`PP_ROW_H = theme::space::CONTROL_H`), radius 4 (`radius::SM`), fill
  `SURFACE_0 #141C25` (`PP_BG_LO`), **1px border painted UNCLIPPED**
  (`ui.painter()`, not `painter_at` — else the border half-clips), colour
  `PP_BORDER #34414B` → **`PP_ACCENT #00E5FF` on hover when clickable**. Inner
  pad 8 (`INPUT_PAD`). Chevron = `pp_arrow` (solid painted ▼, `cx = right−12`,
  half-size 3.5, muted).
- **`pp_num_field`** (app.rs 147) — numeric variant: same painted box, frameless
  `DragValue` with `data_value()` (**JetBrains Mono 12/400**), `.speed(0.5)
  .max_decimals(2)`; widget chrome forced transparent and restored after.
- **Label column** = 84px (`PP_LABEL_W`), `body()` Geist 13/400 in
  `TEXT_MUTED #93A1AC`; label→input gap 8 (`LABEL_INPUT`).
- **Swatches:** 13×13, radius 2 (`XS`); colour swatch adds a 1px `PP_BORDER`.
- **Visible checkbox:** 16×16, radius 4; ON = accent fill + `ON_ACCENT` check;
  OFF = surface-0, border accent-on-hover; **Mixed = accent fill + horizontal
  dash** (indeterminate).
- **Derived values** (`pp_kv`): no box, `data_value()` Mono 12, colour
  `PP_MUTED`.

## 6. Specialized cell renderers
- **Line Type** — dash preview FIRST (`x0=left+8`, length `pp_preview_len`,
  stroke 1.5px, dash 7px / pitch 11px), 9px gap, then `abbrev_linetype` (≤10
  letters + variant initial); full name on hover.
- **Line Weight** — thickness bar FIRST (same length, height `(mm*4).clamp(1,4)`),
  then Mono-12 `0.25 mm` value.
- **Lt Scale** — `pp_box` + frameless single-line `TextEdit`, `{:.3}` (see §7 #2).

## 7. Known deltas vs INSPECTOR_DESIGN_MENTOR.md (for mentor reconciliation)
1. **Derived "muted" values use the wrong token.** Mentor says derived
   (Length/Angle/Area) = text-muted `#93A1AC`; `pp_kv` uses `PP_MUTED`, which is
   aliased to **`TEXT_SECONDARY #AEB9C4`**. Every Inspector "muted" is actually
   text-secondary. *(Candidate cleanup — mentor to confirm intended token.)*
2. **Lt Scale is not Mono 12.** It uses a frameless default-font (13px
   proportional) `TextEdit` at 3 decimals, not the `pp_num_field` Mono-12
   renderer the coordinate/Radius fields use.
3. **Numeric/coordinate fields have no hover→accent.** `pp_num_field` paints a
   static `PP_BORDER` rect; only `pp_box` dropdown fields + the Visible checkbox
   highlight on hover. Start/End, X/Y, Radius, Lt Scale never highlight.
4. **GEOMETRY only implemented for Line + Circle** (single-selection). All other
   dobject types → raw unstyled `monospace(describe(..))`.
5. **Only HATCH is a wired type-specific section.** A `render_props_type_specific`
   Line branch (editable Length/Angle) exists but is **not reachable** from the
   current dispatch — dead code.
6. **Mixed/indeterminate checkbox state** (accent fill + dash) is an addition
   beyond the mentor's on/off spec.
7. **MISC content** (`Handle`/`Index`) is shipped but unspecified by the mentor.
8. **Raw (non-token) constants inside renderers:** dash 7/11, `PP_PREVIEW_TRAIL
   96`, swatch gap 9 / size 13, checkbox 16 — visual constants not in the token
   registry.

## 8. Deferred / open
- Real GEOMETRY renderers for Arc/Ellipse/Polyline/Point/Text/Wall/Dim/Spline/
  Block (currently raw `describe`).
- Wire (or remove) the dead type-specific Line branch.
- Reconcile the `PP_MUTED` (secondary) vs text-muted token question with the
  mentor.
