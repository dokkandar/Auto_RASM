# INSPECTOR UI — consolidated reference (coding-agent → mentor)

A single-page, rendered-to-spec reference for the **Inspector panel** as it ships
today. It consolidates `mentor MD/INSPECTOR_DESIGN_MENTOR.md` (the authority) with
the shipped `theme.rs` tokens, so the **shared panel template** is in one place
before we finalize type-specific panels (Hatch first).

> **Authority:** `mentor MD/INSPECTOR_DESIGN_MENTOR.md` wins on any conflict. This
> file is a coding-agent consolidation for the mentor to review/adopt — it invents
> nothing, it just gathers the spec + the exact shipped values.

The Inspector is a **template**: shell + header + type-pill + GENERAL + GEOMETRY +
MISC + every field renderer are reusable; each dobject's **type-specific section**
(Hatch, Text, Wall, Dim, …) slots between GEOMETRY and MISC and is a separate
mentor decision.

---

## 1. Panel at a glance

```
┌───────────────────────────────┐  ① card: surface-1, 1px border, radius 12
│ Inspector                 ⋮⋮⋮ │  ② rail header: #34414B, h~30–32, shadow (no hairline)
│  ·········  soft shadow  ····· │     title @ edge 16 (menu-bar category font), grip → Close
│      (        Line        )    │  ③ type pill: full-width capsule, accent@10%, centered, h18
│                               │     12 above (header) · 12 below (GENERAL) · no divider
│ ▼ GENERAL                     │  ④ section header: chevron + CAPTION UPPERCASE muted
│   Layer      [▧ 0        ▼]   │  ⑤ row: label(84) + field(surface-0, r4) + solid ▼
│   Color      [▧ By Layer  ▼]  │
│   Line Type  [— Continuous ▼] │     dash preview FIRST
│   Line Weight[▬ 0.25 mm    ▼] │     weight bar FIRST (same length as dash)
│   Lt Scale   [ 1.00 ]         │
│   Visible                  ☑  │     16×16 checkbox, accent when on
│ ─────────────────────────────  │     1px divider above every section but the first
│ ▼ GEOMETRY                    │
│              Start      End   │  ⑥ coord headers: dim #66707A, 11/400 regular
│   X       [1250.00] [1310.00] │     two Mono fields, column-gap 8
│   Y       [ 840.50] [ 905.00] │
│   Length     88.60            │     derived: read-only, no box, muted Mono
│   Angle      47.30°           │
│ ─────────────────────────────  │
│ ▼ [TYPE-SPECIFIC — §6]        │  ⑦ e.g. Hatch: pattern+swatch, scale, angle (per-type, later)
│ ─────────────────────────────  │
│ ▼ MISC                        │
└───────────────────────────────┘
```

---

## 2. Shell

- **Card:** fill `surface-1 #1A2430`, 1px `border #34414B`, radius **12**.
- **Width:** min **264**; values stretch on widen (label column stays 84).
- **Side padding:** panel-edge **16** (content column = 232 at min width).
- **Docking:** dockable **LEFT or RIGHT** (default right). The header band is the
  drag handle; float on drag, dock-on-release. A left-dock lands between the
  Modify rail and the canvas (L→R: Draw rail · Modify rail · Inspector · canvas).
- Panel casts the rail's canvas-facing edge shadow (bottom + the side facing the
  canvas).

## 3. Rail-style header

- Fill `#34414B` (rail-header tone), height **~30–32** (= `SPECS_TRAY_H`).
- **No bottom hairline** — a soft drop shadow onto the body gives the depth.
- **Title** at panel-edge (16) from the left, vertically centered, in the
  **menu-bar CATEGORY label font** (the File/Edit/Draw… size — smaller than 16).
- **Grip** at the right end: 5 lines, 5×1.5px, `#1A2430`. **Right-click → "Close"**
  single-row flyout (normal tone). **No `×` button.**
- Whole band is the **drag handle**.

## 4. Type pill (below the header)

- **12** from header bottom to pill; **12** from pill to the first section.
- Full-**pill**-radius capsule spanning the full content width; text **centered**.
- Fill = accent @ ~10% `rgba(0,229,255,.10)`, text = `accent`, caption 11/500,
  height **18**.
- Content = dobject type + count: `Line`, `Line (3)`, `Mixed (5)`.
- **No hairline divider** between the pill row and GENERAL.

## 5. Sections

Order: **GENERAL · GEOMETRY · [type-specific] · MISC** — all collapsible.

- **Header row:** height 18. Solid chevron (`▼` open / `▶` collapsed) `text-muted`
  at the content-column left edge + **8** + caption (Geist 11/500) `text-muted`
  UPPERCASE.
- **1px `border` divider above every section header EXCEPT the first.**
- **section→content = 12**, **group-gap = 12**. Collapsed = header row only.

## 6. Rows (label-left)

Every property = one row: height **24**, row-gap **8** → pitch **32**.

- **Label column:** fixed width **84** (unified value start). Body Geist 13/400,
  `text-muted`, left, centered vertically. **label→input = 8**.
- **Value field:** fills the rest (stretches). Height 24, fill `surface-0`, 1px
  `border`, radius **4**, inner pad **8**.
- **Value text:** names = Geist 13/400 `text-primary`; numbers = Mono 12/400,
  left-aligned to the 84 start.
- **Dropdown arrow:** a **solid** filled down-triangle, `text-muted`, ~8 from the
  field's right edge — everywhere, including coordinate fields.

## 7. Specialized value renderers

| Field | Renders as |
|---|---|
| **Layer** | color swatch (13×13, r2) + **9** + name (Geist 13) + solid ▼. Swatch = layer's resolved colour. |
| **Color** | swatch (13×13, r2, 1px border) + 9 + name (`By Layer` / `ACI n` / `#RRGGBB`) + solid ▼. |
| **Line Type** | **dash preview FIRST** (left, length **L**, 1.5px, `text-primary`) + 9 + abbreviated name (≤10 letters, full on hover) + solid ▼. |
| **Line Weight** | **thickness bar FIRST** (left, length **L** = same as linetype, height = weight, cap ~4px) + 9 + value (`0.25 mm`, Mono 12) + solid ▼. |
| **Lt Scale / number** | plain field, value Mono 12, left. |
| **Visible / bool** | checkbox 16×16, radius 4, 1px border; ON → fill `accent`, check glyph `on-accent`. |
| **Coordinate pair** | two fields under `Start`/`End` (or `X`/`Y`) headers; column-gap 8; each field styled exactly like §6 (surface-0, border, r4, Mono 12) — not the egui default. |
| **Derived (Length, Angle, Area)** | read-only: NO box, NO border; Mono 12, `text-muted`, at the value start. |
| **Mixed (differs)** | field shows `Mixed` in `text-muted` italic; editing writes to all. |

- **Matched preview length `L`:** the linetype dash and the lineweight bar are the
  **same length** and stretch together with the field.

### 7.1 Coordinate block (GEOMETRY)

```
            Start           End        ← column headers: dim #66707A, 11/400 REGULAR,
X        [ 1250.00 ]     [ 1310.00 ]      2px above the first row, left-aligned to each field
Y        [  840.50 ]     [  905.00 ]
Length      88.60                       ← derived: muted Mono, no box
Angle       47.30°
```
- **column-gap = 8**; each field = `(value_area − 8) / 2` at min width, both stretch.

## 8. Type-specific section (§6 placeholder)

Between GEOMETRY and MISC, per selected dobject, following the SAME section + row +
renderer rules. Content defined **per type, one at a time** (a mentor decision):

- **Hatch** → pattern + swatch, scale, angle. *(finalizing next)*
- **Text** → style, height, angle, alignment, content.
- **Wall** → style, thickness. **Dimension** → dim style. **Block** → name (RO),
  scale, rotation. **Circle/Arc/Ellipse/Polyline/Point/Spline** → own GEOMETRY.

Until a type is specified, show only GENERAL + GEOMETRY + MISC. **Do not invent
type fields.**

---

## 9. Tokens (THEME_SYSTEM §5 / `theme.rs`)

### Colours
| Token | Hex | Use |
|---|---|---|
| surface-0 | `#141C25` | field fill / canvas |
| surface-1 | `#1A2430` | panel |
| surface-2 | `#222B34` | hover |
| surface-3 | `#2A3744` | popover / menu |
| chrome | `#223040` | (legacy header band) |
| border | `#34414B` | borders + rail header |
| accent | `#00E5FF` | selection / active |
| on-accent | `#063B45` | text on the cyan fill |
| text-primary | `#DAE3EF` | names / values |
| text-secondary | `#AEB9C4` | subtitles |
| text-muted | `#93A1AC` | labels / placeholders |
| text-disabled | `#5C6975` | disabled |
| column-header | `#66707A` | Start/End · X/Y headers |
| danger | `#E5484D` | errors / Close |

### Type scale
| Role | Font |
|---|---|
| title | Geist Medium **16/500** |
| body / label | Geist **13/400** |
| caption (section / column header) | Geist Medium **11/500** |
| hint | Geist **11/400** |
| data-value (numbers, coords) | JetBrains Mono **12/400** |
| data-code (handles, badges) | JetBrains Mono **11/400** |

Cap 16px — nothing larger.

### Spacing
| Token | Value |
|---|---|
| control / row height | **24** |
| row-gap (→ pitch 32) | **8** |
| label column width | **84** |
| label→input · input pad | **8** |
| section→content · group-gap | **12** |
| column-gap (X/Y, Start/End) | **8** |
| panel-edge | **16** |
| header→pill · pill→first section | **12** |

### Radius
| Element | Value |
|---|---|
| swatch | **2** |
| fields / boxes / dropdowns | **4** |
| buttons | **8** |
| panel / menus | **12** |
| pill | **full** |

## 10. States

| State | Treatment |
|---|---|
| hover (field) | border → `accent`, fill unchanged; pointer cursor for dropdowns |
| focus (keyboard) | 2px `accent` ring, 2px offset |
| disabled | `text-disabled`, desaturated border, no hover |
| error | field border `danger` + `danger` caption below (adds a row-gap) |
| read-only (derived) | muted, no border, not focusable |

## 11. Do / Don't

- **Do** left-align every value to the 84 start; Mono for numbers, Geist for names.
- **Do** render derived values borderless + muted; put a hairline above every
  section but the first; keep dropdown arrows solid; match linetype/lineweight
  preview lengths.
- **Don't** put the dobject type as a field or in the header — it lives in the
  centered full-width pill.
- **Don't** use square field corners or the egui-default look on coordinate fields.
- **Don't** hardcode spacing/sizes — every value is a token (§9).
- **Don't** add type-specific variables until that type's section is specified.

---

## 12. What the Hatch dialog reuses (for the upcoming finalization)

Straight from this template, **no new decision** — just reuse:

- **Shell** (surface-1, 264, padding 16, radius 12, dock L/R, min 264).
- **Rail-style header** (#34414B, ~30–32, shadow, grip → Close, no ×, drag).
- **Section header** style (chevron + CAPTION + divider-above-all-but-first).
- **Row anatomy** (84 label + surface-0 field r4; Geist names / Mono numbers; solid ▼).
- **Layer bar** and **Color bar** = the exact §7 renderers.
- **Tokens / type scale / states** = identical.

Hatch-**specific** (the finalization = §6 type-section decision): the **method row**
(Select / Pick glyph buttons, replacing the type pill), the **Maintain boundary**
checkbox, the **HATCH STYLE** swatch grid, the **PARAMETER** block (Angle dial,
Scale box, Layer bar, Color bar), and the **Apply** button — how each sits on the
shared template (spacing, whether they become proper collapsible sections, method-
row styling) is the open mentor decision.
