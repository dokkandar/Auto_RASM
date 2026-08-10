# HATCH DIALOG — Inspector-style panel (mentor spec)

Rebuilds the Hatch dialog as an **Inspector-style panel**. **Shell + every reusable part now
live in `DIALOG_STANDARD_MENTOR.md`** (the shared dialog foundation, distilled from this
dialog) — read that for the shell, header, `pp_section`, value box, spec bar, method glyphs,
angle dial, Apply button, live prompt, and behaviours. **This doc owns only the Hatch-specific
content + layout + the as-shipped notes below.** Grounding: `INSPECTOR_DESIGN_MENTOR.md`
(header/fields), `THEME_SYSTEM §5` (tokens), `DRAW_RAIL §3.1` (Select glyph).

> **As shipped & owner-approved (2026-07-14) — finalized deltas from the draft below:**
> - **Header** gained a **collapse chevron** (left) that minimises the panel to its header;
>   band cursor = default arrow, grip + chevron = pointer (`DIALOG_STANDARD §1`).
> - **HATCH STYLE + PARAMETER are collapsible `pp_section`s** (`DIALOG_STANDARD §2`).
> - **Pick-point glyph = a plain crosshair (H+V to ±8, NO square) + centre dot** — crosshair
>   grey, **centre dot accent when active** (simpler than the dashed-region draft in §2).
> - **Angle = the `angle_dial`** (`DIALOG_STANDARD §6`): tick ring + **outer cyan SIGNED sweep
>   arc** (CW for −) + **centred editable value** (Mono 12, range −360…360, drag ring to set) —
>   NOT the "radial handle" in §4 below. Sized to align its bottom with the field stack (88).
> - **Added an `Apply` button** (`DIALOG_STANDARD §7`: full-width half-round, h24, accent, with
>   `Enter = Apply · Esc = …` hint) — Apply/Enter commits & keeps open; **Esc exits the command
>   but leaves the box open; close only via grip → Close** (`DIALOG_STANDARD §9`).
> - **Live command-bar prompt** — HATCH chip + clickable `[Select / Pick / Undo / Apply]`
>   (`KERNEL_EDITS #024–#025`; `DIALOG_STANDARD §8`).
> - **Selection is the dialog's OWN decoupled set** (pickfirst-seeded); other commands don't
>   leak in (`DIALOG_STANDARD §9`).
> - **Every bordered box uses the UNCLIPPED painter** (not `painter_at`) so the 1px border
>   shows (`DIALOG_STANDARD §3`).
> - **⚠ SHADOW is MISSING** — add the **same `paint_rail_shadow` as the draw rail** (header→body
>   soft shadow + panel edge/drop shadow), per `DIALOG_STANDARD §1`.

Scope: app-layer UI. No parser/`run_command`/tool edits (except the debug-log bug §7, which
is a UI/flow toggle).

---

## 1. Shell

- **Same panel style as the Inspector**, **width = Inspector width (264)**, side padding 16
  (content 232).
- **Header = the Inspector rail-style header** (`INSPECTOR_DESIGN §Header band`): fill
  `#34414B`, height ~32, **soft shadow (no hairline)**, **grip** right → **right-click →
  "Close"**, **no `×`**. **Title = "Hatch"**, at the **category (menu-bar) label text size**.

## 2. Selection-method row (replaces the Inspector type pill)

- **Two glyph buttons** — **Select** and **Pick point** — each a **glyph only** with the
  **name as a small label BENEATH** it (not text inside the button).
  - **Select glyph** = the **draw-rail cursor** (`DRAW_RAIL §3.1` filled polygon).
  - **Pick point glyph** = a **crosshair-with-dot inside a dashed region** ("pick a point
    inside a boundary").
  - **Background shows ONLY on hover** — a small **~18×18 backfill** (`surface-3`) hugs the
    glyph on hover; **no persistent button box** (the huge filled buttons were wrong).
  - **Active method** = **cyan** glyph + cyan name; inactive = grey glyph + grey name.
- **Maintain boundary** — a **checkbox on its OWN row** below the two glyph buttons (16×16,
  radius 4, `accent` when on). **Default ON.**

## 3. Hatch Style section

- Caption section header `▼ HATCH STYLE` + 1px divider (Inspector section style).
- **Grid of all hatch styles, 4 columns.** **Max 3 rows visible**; a **vertical slider**
  scrolls the rest.
  - **Slider at the right, with SPACING — it must NOT overlap the last swatch column.** Leave
    a gap (~8px) between the last column and the slider; the swatch grid ends *before* the
    slider track (don't let the `ScrollArea` overlay the swatches).
  - Because the slider sits at the far right, the **swatches are RECTANGULAR** (wider than
    tall, e.g. ~48×36) — they fill the width up to that gap.
  - Each cell = a pattern swatch (surface-0 bg, 1px border) + the pattern name beneath (small,
    at Inspector text size). **Selected swatch = 2px cyan border.**
  - Pull the real pattern set from the app's `.pat` library (all of them).
  - **Normalize the swatch preview scale (currently inconsistent — brick/tile render tiny,
    net/concrete large).** Render each pattern so its **tile reads at a comparable visual size
    across all swatches** — i.e. scale each pattern's preview per-pattern so roughly the **same
    number of repeats (~2–4 tiles)** show in every cell. A swatch is a *thumbnail of the
    pattern*, not the pattern at drawing scale; they must look like one uniform family.

## 4. Parameter section — 2 columns

Caption header `▼ PARAMETER` + divider.

- **Column 1 — Angle:** a **circular angle DIAL** (like the owner's reference): dark circle
  (surface-0 + border), tick marks (0/90/180/270), a **cyan radial handle** at the current
  angle + cyan centre dot, and the value (`0.0°`) beneath. (Owner may later add a small
  editable °-box next to it — deferred.)
- **Column 2 (8px vertical gaps between all three):**
  - **Scale** — label `Scale` + a **value box** (surface-0, border, radius 4, Mono 12).
    *(Was briefly a slider; owner reverted to a value box.)*
  - **Layer bar** — **NO label** (the content is self-evident): a dropdown showing the
    **current layer** (color swatch + name + arrow), **editable here**.
  - **Color bar** — **NO label**: a dropdown showing the **current draw color** (follows the
    drawing's set color), **editable here**.
  - **Dropdown arrow** (Layer + Color) — **size / shape / padding-to-box must match the
    category-bar (Specs-rail) color-box arrow** — copy that arrow spec, don't invent one.

## 5. LIVE preview on the boundary — no confirm-preview

- **No preview box, and NO separate "confirm-preview" step.** As soon as a boundary is
  selected, the hatch renders **live, directly on that boundary on the canvas** — and it
  **updates live whenever ANY parameter changes** (pattern, scale, angle, color). The dialog
  is a live editor over the real boundary, not a preview-then-confirm modal.
- **Click on the canvas = CONFIRM** (apply); **Esc = CANCEL** (discard, close).
- **This live on-boundary preview is REQUIRED** (not deferred). It is **tool-layer / canvas
  work** — allowed under the owner's **command-line exception**; **log it in `KERNEL_EDITS.md`**.
  The current build arms the flow but applies only on the confirming click with no pre-click
  live render — that gap is what to close here.

## 6. Spacing recap

Header ~32 · panel width 264 / padding 16 · method glyphs ~18 hover-backfill · Maintain-
boundary own row · style grid 4-col rectangular, 3 rows visible, right-edge slider ·
parameter 2-col, **8px** between Scale / Layer / Color.

## 7. Fix — no debug-log dialog

- **Running the Hatch command must open ONLY this dialog.** Today it **also** opens the hatch
  **debug-log dialog** — suppress that (it should not appear for normal hatching; keep it
  behind the Debug menu only).

---

## Exit criteria

- Inspector-style panel, width 264, rail-style header titled "Hatch" (category text size),
  grip → right-click Close, no `×`.
- Select / Pick-point **glyph** buttons (bg on hover only ~18, name beneath, active = cyan) +
  **Maintain boundary** checkbox (own row, default ON).
- Hatch-style grid: all styles, 4 cols, **rectangular** swatches, **3 rows visible + right-edge
  slider**, selected = cyan border.
- Parameter: **Angle dial** (col 1) · **Scale value box** + **Layer bar** + **Color bar**
  (col 2, no labels on Layer/Color, 8px gaps, category-style dropdown arrow).
- No preview (live on canvas; click = confirm, Esc = cancel).
- Hatch command no longer opens the debug-log dialog.
