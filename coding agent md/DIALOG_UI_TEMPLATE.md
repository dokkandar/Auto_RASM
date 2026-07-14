# DIALOG UI TEMPLATE — from the finalized Hatch dialog (coding-agent → mentor)

The **Hatch dialog** is now finalized and owner-approved. It was built on the
Inspector panel template (`INSPECTOR_UI_REFERENCE.md`) and, in the process,
established a set of **reusable dialog components + behaviours**. This doc is the
**design base for the rest of the dialogue boxes** — reuse these pieces verbatim;
only the *content* (which sections/fields) is per-dialog.

> Authority note: UI-design authority stays with the mentor (`mentor MD/`). This is
> a coding-agent consolidation of what shipped + the reusable patterns, so the
> mentor can adopt it as the dialog baseline. Nothing invented — every value below
> is what the finalized Hatch dialog uses. Tokens: `THEME_SYSTEM §5` /
> `INSPECTOR_UI_REFERENCE.md §9`.

---

## PART 1 — Report: what shipped (Hatch dialog)

- **Shell = the Inspector panel** (surface-1 card, **264** wide, padding **16**,
  radius 12), reusing the dock shell + **rail-style header** (`rail_header`).
- **Header**: `#34414B`, ~30 high, soft shadow (no hairline), title in the menu-bar
  category font, **grip → right-click → Close**, no ×; whole band is the drag
  handle; **default arrow cursor** on the band (pointer only on grip + chevron).
- **NEW header affordance — collapse chevron** (left): minimises the whole panel
  to just its header band; click again to restore (`DockConfig.collapsible`).
- **Docking**: floats by default; docks **right** or **left**. A **left-dock lands
  between the Draw/Modify rails and the canvas** (rendered after the rails).
- **Method row** (replaces the Inspector type pill): two glyph buttons, **Select**
  + **Pick point**, name beneath, hover-only backfill.
- **Collapsible sections** (HATCH STYLE, PARAMETER) via the shared `pp_section` —
  same chevron + caption + divider-above as the Inspector, and they collapse.
- **Style grid**: all `.pat` patterns, 4 cols, rectangular swatches, per-pattern
  scale normalization, clipped to the swatch, 3 rows + right slider, cyan-selected.
- **Parameter block** (2 columns): a custom **Angle dial** (tick ring + outer cyan
  sweep arc + centred editable value) and the **Scale / Layer / Color** boxes.
- **Apply**: half-round primary button at value-box height, with an Enter/Esc hint.
- **Live command-bar prompt**: HATCH chip + clickable `[Select / Pick / Undo /
  Apply]` keywords (see `KERNEL_EDITS #024–#025`).

---

## PART 2 — Reusable components (use these for every dialog)

Each names the shipped helper so the pattern is one implementation.

### 2.1 Shell + rail header
- `DockConfig { rail_header: true, collapsible: true, dock_region: Right,
  alt_region: Some(Left), size/min 264, flush_body: true, float_w 264 }`.
- Body wrapped in a 16px-padding frame (`flush_body` → paint own padding).
- Header (`rail_header_band`, `dock.rs`): fill `#34414B`, height ~30, soft drop
  shadow onto the body, title in `TextStyle::Button` (category font), a **collapse
  chevron** at the left (▾ open / ▸ collapsed) and a **grip** at the right
  (5×1.5px, `#1A2430`) whose **right-click → single-row "Close"** flyout.
- **Cursors:** header band = **default arrow**; grip + collapse chevron = pointer.

### 2.2 Collapsible section — `pp_section(ui, id, "TITLE", default_open, divider, body)`
- 1px `#34414B` divider **above** (except the first), then a clickable header row
  (h18): solid chevron (**4.5px**, ~30% larger than egui's default; ▼ open / ▶
  collapsed) + 8 + caption **Geist 11/500 UPPERCASE muted**. Click toggles; state
  persists. `section→content 12`, `group-gap 12`.

### 2.3 Numeric value box — `hatch_num_box(ui, w, &mut v, speed, range, suffix)`
- The Inspector field: fill `surface-0 #141C25`, **1px** `#34414B` border, radius
  **4**, height **24**, value **Mono 12** `text-primary`. Editable (type or drag).
- Draw the box with the **unclipped** `ui.painter().rect(...)` — `painter_at(rect)`
  half-clips the 1px border and it looks "covered by the fill". (Same rule as the
  Inspector `pp_box`.) Applies to every bordered box in a dialog.

### 2.4 Spec bar (dropdown to a picker) — `hatch_spec_bar(ui, swatch, "label") -> resp`
- surface-0 box (r4, **unclipped** 1px border, h24): colour **swatch** (13×13, r2)
  + 8 + label + the **solid ▼ dropdown arrow** = `pp_arrow` (the exact Specs-rail /
  Inspector arrow: cx = right−12, size 3.5, muted). Returns the click response;
  the caller opens the picker (Layer → layer popup, Colour → ACI wheel).

### 2.5 Method glyph buttons (Select / Pick point)
- Glyph-only, **name beneath** (Geist 11/500). **Hover-only** ~20×20 `surface-3`
  backfill (no persistent box). Active method's **name = accent**.
- **Select glyph** = the draw-rail cursor (fully accent when active, else grey).
- **Pick-point glyph** = a plain **crosshair** (H+V to ±8, no square) + centre dot;
  crosshair stays grey, **centre dot = accent** when Pick point is the active
  method (else all grey).

### 2.6 Angle dial — `hatch_angle_dial(ui, &mut deg, size)`
- **Tick ring**: 24 ticks, **0° at the right, CCW positive** (the app convention),
  cardinals (0/90/180/270) longest + brightest, 45s medium, minors short.
- **Outer cyan sweep arc**: round-capped `#00E5FF`, drawn from 0° to the value,
  **signed** (CCW for +, **CW for −**), so it shows the whole sweep.
- **Centred editable value**: frameless (no box) DragValue, **same text specs as a
  value box** (Mono 12, `text-primary`), range **−360…360** (accepts e.g. −45°).
  Type to edit, or **drag the ring** to set the angle by direction (both ways).
- Size it to **align its bottom** with the neighbouring field stack (e.g. 3 fields
  = 3×24 + 2×8 = **88**).

### 2.7 Primary action button (Apply)
- Full width, height **24** (= a value box), **half-round** (radius **12** → pill
  ends). Fill `accent`, label `on-accent` Geist 13/500; **greyed** (surface-2 /
  text-disabled) when disabled. A centred **hint** (`Enter = … · Esc = …`, muted
  11px) sits directly beneath.

### 2.8 Live command-bar prompt (for command-driven dialogs)
- While the dialog's command runs, the command bar shows the command **chip**
  (glyph + NAME from the prompt's leading token) + bracketed **clickable keyword
  chips** `[A / B / …]` routed back through `run_command`, with the active option
  in accent. Drive it from a `*_running` flag so idle machinery can't clear it.

---

## PART 3 — The Hatch dialog layout (worked example, top → bottom)

```
┌───────────────────────────────┐  shell: surface-1, 264, border, r12, pad 16
│ ▾ Hatch                   ⋮⋮⋮ │  rail header: collapse chevron · title · grip→Close
├───────────────────────────────┤
│   ⌖ Select      ✛ Pick point  │  method row: glyph + name; active name accent;
│                               │  Pick = grey crosshair + accent centre dot
│ ───────────────────────────── │  divider (above section)
│ ▼ HATCH STYLE                 │  collapsible (pp_section)
│  ▧ ▨ ▧ ▨   (4-col swatches,   │  surface-0 + border; selected = 2px accent;
│  ▧ ▨ ▧ ▨    3 rows + slider)  │  per-pattern scale; clipped to swatch
│ ───────────────────────────── │
│ ▼ PARAMETER                   │  collapsible
│  Angle          Scale         │  ← subsection captions (11/500 muted)
│   ◜◝  ticks     [ 1.00 ]      │  dial (arc + centred editable value)
│  ◟128°◞        [▧ WALLS   ▼]  │  Scale/Layer/Color = 24-high boxes;
│   ◜◝           [▧ By Layer ▼] │  dial bottom aligns with Color bar bottom
│                               │
│  (      Apply  (1 boundary)  )│  half-round, height 24
│      Enter = Apply · Esc = …  │  centred hint
└───────────────────────────────┘
```

Spacing: method row → 8 → section. Grid: more row-gap + swatch→name gap. Parameter:
2 cols, gap 8; col-2 fields 8 apart. Apply: 14 above, hint 4 below.

---

## PART 4 — Behaviours (generalisable to command-driven dialogs)

- **Boundary/selection is the dialog's OWN set**, decoupled from general selection
  — fed only by the dialog's armed methods or a **pickfirst** selection captured at
  open. Other commands never leak in; the box can stay open beside them.
- A **method is armed by default** on open; the **last-used method persists** to
  the next run.
- **Apply / Enter commits** and keeps the box open; **Esc exits the command**
  (clears the live prompt) but **leaves the box open**; the box closes **only** from
  the grip → **Close**. The **collapse chevron** minimises to the header.
- Running another command **disarms** the dialog's input but leaves it open.

---

## PART 5 — Design rules for the next dialogs

1. **Start from the shell** (§2.1): 264, rail header, grip→Close, collapse chevron,
   dock R/L, arrow cursor on the band.
2. **Group content in `pp_section`s** (§2.2) — collapsible, divider-above-all-but-
   first, correct chevron.
3. **Every value = the field box** (§2.3) with the **unclipped border**; numbers
   Mono 12, names Geist 13; left-aligned. Pickers use the **spec bar** (§2.4) with
   the solid ▼.
4. **Primary action = the half-round button** (§2.7) at value-box height, with the
   Enter/Esc hint beneath; disabled state greyed.
5. **Command-driven dialogs** get the **live command-bar prompt** (§2.8) and the
   decoupled-selection + Apply/Esc/Close + default-method behaviours (§4).
6. **Tokens only** — colours/spacing/radius/type from `INSPECTOR_UI_REFERENCE §9`.
   Don't invent per-dialog values.
7. **Don't** use the egui-default look on any field; **don't** clip a box border
   with `painter_at`; **don't** close the box on Apply/Esc (grip → Close only).
