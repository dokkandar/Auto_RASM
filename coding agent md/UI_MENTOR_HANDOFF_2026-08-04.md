# COMPLETE UI-MENTOR HANDOFF — 2026-08-04

**One document, every un-reconciled menu.** This is the consolidated hand-off the
owner asked for: it reconciles the UI mentor's `mentor MD/*_MENTOR.md` design
docs to **what actually shipped** across all the menus that were built from those
specs but never sent back for reconciliation.

> **Framing (read this first).** Everything below is **built + owner-verified UI**
> on branch `windows-ui-session-2026-06-20`, in **local commits, intentionally
> UNPUSHED** (owner verifies before any push; `dokkandar`/`factory` are
> fetch-only). Treat each menu as **final/done, not a proposal** — please
> **reconcile your `mentor MD/` docs to it**, don't re-open the designs. Where a
> delta is an owner-driven change, adopt it; where it's a coding-agent
> divergence, flag anything you'd polish. Kernel/IO touches (the `plotstyle`
> model, RSM v12, parser commands) belong to the **kernel/arch mentor** — see
> `MENTOR_HANDOFF_PROMPT.md`, not this doc.

---

## 0. Process rule to adopt (owner-set 2026-08-03)

> **One MD per menu.** Every menu/dialog now has ONE living **as-built** MD in
> `coding agent md/` (`<MENU>_MENU.md` etc.). The coding agent updates that same
> file on any change; it is your hand-off artifact. Please review each and fold
> anything design-worthy into your `mentor MD/` authority.

## 1. The map — every menu, its as-built doc, its mentor spec, status

| Menu / system | As-built doc (`coding agent md/`) | Mentor spec (`mentor MD/`) | Reconcile? |
|---|---|---|---|
| Layer Manager | `LAYER_MENU.md` | `LAYER_DIALOG_MENTOR.md` | **Yes — §2 deltas** |
| Inspector | `INSPECTOR_MENU.md` ★new | `INSPECTOR_DESIGN_MENTOR.md` | **Yes — §3** |
| Hatch dialog | `HATCH_MENU.md` ★new | `HATCH_DIALOG_MENTOR.md` | **Yes — §4** |
| Draw / Modify / Canvas rails | `RAILS_MENU.md` ★new | `DRAW_/MODIFY_/CANVAS_RAIL_MENTOR.md` | **Yes — §5** |
| Menu system + palette | `MENUS_MENU.md` ★new | `MENU_DROPDOWN_MENTOR.md`, `METHOD_ACCESS_MENTOR.md` | **Yes — §6** |
| Specs rail | `SPECS_RAIL_MENU.md` ★new | `SPEC_RAIL_MENTOR.md` | **Yes — §7** |
| Point styles | `POINT_STYLE_MENU.md` ★new | `POINT_STYLE_MENTOR.md` | Minor — §8 |
| Plot Style editor | `PLOTSTYLE_EDITOR_MENU.md` ★new | `PRINT_PLOT_MENTOR.md §8` (kernel mentor) | **Yes — §9** |
| Plot dialog | `PLOT_MENU.md` | `PRINT_PLOT_MENTOR.md §5` (kernel mentor) | **Yes — §10** |
| Array | `ARRAY_MENU.md` | *(none — coding-agent-originated)* | Adopt — §11 |
| Divide / Measure | `DIVMEASURE_MENU.md` | *(none — point glyphs only)* | Adopt — §11 |
| **Shared dialog field rule** | — | `DIALOG_STANDARD_MENTOR.md §3` | **Codify — §12** |

★new = written today as part of this hand-off. The per-menu MD is the ground
truth; the sections below are the **concise delta list** — full detail lives in
each MD.

---

## 2. Layer Manager — deltas vs LAYER_DIALOG_MENTOR.md
- **Width:** mentor ~390 (grows to content); shipped **fixed 672px**, resizable
  height (owner iterated wider to fit the all-inline table).
- **New layer ≠ current:** shipped New **selects but does NOT make current**
  (owner rule; mentor §2 said New makes current).
- **Lineweight:** shipped **`0.00 mm`** with Default/ByLayer/ByBlock → **0.00**
  (owner: default width = 0), **synced with the Specs-rail Pen box** (mentor
  showed 3-char `030`/`def`).
- **Toggle glyphs 15% smaller** than the cell (owner).
- **Freeze glyph** = standalone snowflake `freeze.svg`, cyan (owner swapped the
  two-state drop+snowflake).
- **Lock glyph greyed** `#93A1AC` like no-plot/unfreeze (owner; mentor had ink).
- Row **22px**; base layer id 0 "Base layer" pinned top; **alpha sort** +
  **type-ahead** (focus-guard fixes the "can't rename" bug).
- Glyphs rasterised via **resvg at device resolution** (egui convex-fan mangles
  concave shapes). Matches mentor: DIALOG_STANDARD shell, Close-× (no chevron/
  grip), in-place editors, cyan current-check, name-on-hover.

## 3. Inspector — deltas vs INSPECTOR_DESIGN_MENTOR.md
- **Derived "muted" values use the wrong token** — `pp_kv` uses `PP_MUTED` =
  `TEXT_SECONDARY #AEB9C4`, not text-muted `#93A1AC`. Every Inspector "muted" is
  actually text-secondary. *(Confirm intended token.)*
- **Lt Scale not Mono 12** — frameless default-font 13px, 3 decimals, not
  `pp_num_field`.
- **Numeric/coordinate fields have no hover→accent** (`pp_num_field` static
  border); only `pp_box` dropdowns + the Visible checkbox highlight.
- **GEOMETRY only implemented for Line + Circle** (single-selection); all other
  types → raw `monospace(describe(..))`.
- **Only HATCH is a wired type-specific section**; a `render_props_type_specific`
  Line branch exists but is **dead code**.
- **Mixed/indeterminate checkbox** (accent + dash) + **MISC** (Handle/Index) are
  additions beyond the mentor spec.

## 4. Hatch dialog — deltas vs HATCH_DIALOG_MENTOR.md
- **"Maintain boundary" checkbox DROPPED** (mentor required it, default ON); field
  still exists but unused.
- **Method-button hover backfill 20×20** (spec ~18×18); glyph cells 46px tall.
- **Confirm panel / "Choose Hatch Attributes" modal REMOVED** — live on-canvas
  preview + immediate commit ship; `render_hatch_confirm_panel` is **dead code**.
- **Debug window no longer auto-opens** (§7 fixed) — but a **stale comment** at
  the `hatch` dispatch still claims it does.
- Field boxes replicate the 24px look via **duplicate** `hatch_num_box`/
  `hatch_spec_bar` rather than shared `pp_box`/`pp_num_field` (unification
  candidate).

## 5. Rails — deltas vs DRAW_/MODIFY_/CANVAS_RAIL_MENTOR.md
- **Draw:** method flyouts wired only for **circle + arc**; the **Point** triangle
  opens a point-style + Size% picker (owner addition). **Name-tip = tooltip BELOW
  the glyph — ✅ owner-confirmed final (2026-08-04);** the 2026-07-12 "keep dark,
  right-anchored" note is superseded — reconcile `DRAW_/MODIFY_RAIL_MENTOR` to the
  shipped tooltip-below.
- **Modify:** **25 tools vs 23 specified** — **Divide + Measure added**. **Array
  Path method shipped, not deferred**; Polar coded "P"/"Polar" vs spec "PO".
  **Fillet method list (F/PL/×N)** is an owner addition. `Lengthen` dispatches
  `"lengthen 1"`.
- **Canvas rails:** ⚠ these are a **TOP dock**, not left-side rails (backlog
  framing was wrong). Conformant on icon sets; `▸` subcategory-flyout capability
  never implemented; hover adds a `#3D4B57` cell fill beyond the underline-only
  spec.
- Glyph per-path geometry vs the mentor's §4/§5 traced paths was **not audited** —
  request a dedicated pass if you want pixel parity.

## 6. Menu system — deltas vs MENU_DROPDOWN + METHOD_ACCESS_MENTOR.md
- **Hover sliver (§3, parked) likely still ships** — no code addresses the outer
  frame `inner_margin`/`stroke` layer the parked note pointed at.
- **§10 anchor+raise only partial** — **Formative → Layers…/Pens…** bypass the
  anchor/raise choke point (the "opens behind" case).
- **`Toggle Grips`** renders no checkbox glyph (`MenuIcon::None`), contrary to §8.
- **Additions:** `Settings…` (Edit), `Divide…/Measure…` (Modify).
- **Arrow-column gap ships 32** (matches §1/§2; §6 exit-criteria's "+6" is a
  spec typo).
- **Rail flyout NOT unified** with the menu flyout (§2.1 follow-up still open):
  rails use legacy `flyout_methods` (row 24, hardcoded hex, proportional-12,
  click-toggle) vs `paint_menu_row` (band 26, tokens, hover-open). Shared list
  source still named `rail_flyout_items` (§1 wanted a surface-neutral name).

## 7. Specs rail — deltas vs SPEC_RAIL_MENTOR.md
- **Linetype element order:** shipped **name→preview** (owner tweak) vs mentor's
  **preview→value**.
- **No-selection Linetype/Pen — ✅ owner-DECIDED 2026-08-04: do Phase 2.** Owner:
  *"reject editing the layer; only new-draw dobjects adopt the current specs."*
  The boxes must write `current_linetype`/`current_lineweight` (like Color's
  `current_color`), NOT the active layer. The shipped as-built (edits the active
  layer) is now a **confirmed fix, scheduled** (small — the creation seam already
  reads `current_*`). This now **agrees with the mentor's Phase 2 intent** —
  reconcile §11 to it.
- Layer toggles rendered from **SVG textures** (shared with the Layer menu) vs
  §4's vector art — verify the textures encode the amber-bulb/cyan-snowflake
  states. Everything else matches.

## 8. Point styles — deltas vs POINT_STYLE_MENTOR.md (minor)
Feature is as-shipped/owner-verified; 8-style set, PDMODE decode, PDSIZE %, all
render sites (incl. GPU), 0.75 UI stroke vs object canvas stroke, method triangle
+ picker, and Divide/Measure glyph geometry all conform. Minor: `divide`/`measure`
use `modify.*` aliases (may live under Modify vs the Draw/Point family §7
assumed); Inspector tile-picker upgrade (§6 nice-to-have) not wired (optional).

## 9. Plot Style editor — deltas vs PRINT_PLOT_MENTOR.md §8
- ★ **Fields do NOT use the 24px `pp_box` standard** — stock egui `ComboBox`
  (hard-coded 150px) / `DragValue` / `menu_button` / hand-painted swatches.
  Visually inconsistent with the Inspector. **Flagged for a sweep.**
- **Alt = de-select** modifier (addition). **Color dropdown** lacks the inline ACI
  quick-set presets §8.1 lists. **RGB entry indirect** (via ACI picker). General
  **File** field is a placeholder. Everything structural (3 tabs, 255-color
  multi-select, 12 props via one shared editor, virtualized Table View, Edit
  Lineweights, store-only tagging) conforms.

## 10. Plot dialog — deltas vs PRINT_PLOT_MENTOR.md §5
- Shipped **fixed 724px two-column** layout matching the owner-approved mockup
  (iterated to match after a first pass was rejected for spacing/alignment/box
  drift). **24px `pp_box` everywhere** (first pass shipped 32px + egui ComboBox,
  rejected). **Window pick = red rubber-band, canvas locked** (does NOT select
  dobjects). Right column = live paper preview. Honest greys for C-2 (printer/
  preset/quality/copies/upside-down/preview/apply-to-layout). Matches mentor:
  DIALOG_STANDARD chrome, "Plot" + Close-×, uppercase headers + hairlines.

## 11. Array + Divide/Measure — no mentor spec exists → ADOPT
These two are **coding-agent-originated** (no `ARRAY_*_MENTOR.md`; Divide/Measure
only borrow `POINT_STYLE_MENTOR`). Please **adopt `ARRAY_MENU.md` /
`DIVMEASURE_MENU.md` as the design baseline** and fold anything design-worthy into
`mentor MD/`. Owner-designed detail worth noting: the **Start/Middle/End path
anchor** (cyan anchor square at first/centre/last vertex) and the project rule
that every width/distance/count value accepts a **typed value OR a 2-point pick**.
Known gap: **Ellipse break not implemented** (circle/line/arc/polyline are).

## 12. ★ Codify the field-box standard in DIALOG_STANDARD_MENTOR
`DIALOG_STANDARD_MENTOR §3` already specifies value-box **height 24**. Please
**codify the shipped primitive names + the rule** so no future dialog drifts:
- Every dialog field/dropdown = **`pp_box`** (bordered, 24px, surface-0, radius 4,
  **unclipped** 1px border → accent on hover, 8px pad, `body()` 13px, `pp_arrow`
  chevron); numeric = **`pp_num_field`** (frameless **Mono 12**). Checkbox = cyan
  filled square + white check.
- **Never** hand-roll a taller box (the Plot dialog shipped 32px and was
  rejected); **never** mix egui `ComboBox` (inconsistent shape) — both were real
  drift bugs. **The Plot Style editor (§9) still violates this and is the open
  exception to fix.**

---

## 13. What we'd like from you
1. **Reconcile** each `*_MENTOR.md` to its `*_MENU.md` (§2–§10) — divergences are
   the design now; adopt owner-driven ones.
2. **Adopt** the two coding-agent-originated dialogs (§11) into `mentor MD/`.
3. **Codify** the 24px `pp_box` field standard (§12).
4. **The two owner-facing questions are now RESOLVED (2026-08-04):** rail
   name-tip = **tooltip below the glyph** (§5); Specs-rail no-selection
   Linetype/Pen = **set current-\*, do Phase 2** (§7). Reconcile
   `DRAW_/MODIFY_RAIL_MENTOR` and `SPEC_RAIL_MENTOR §11` accordingly.
5. **Bless "one MD per menu"** (§0).

**Not for you (kernel/arch mentor):** the 12-prop `PlotStyle` model,
`plot_width_mm`, `cad_plot::plot`, RSM v12, `.pst` I/O, and the `plot`/`plotstyle`
parser commands (KERNEL_EDITS #071/#072).
