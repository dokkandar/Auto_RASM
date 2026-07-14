# TEXT DIALOG — design (owner-approved layout)

> **⚠️ KNOWN BUG — RESUME HERE (2026-07-14).** The dialog is built and mostly
> working (Esc-keeps-open ✓, Height memorize ✓, preview 2-line ✓, pills ✓,
> click-write-box-runs-text ✓). Owner feedback still open: **#2 Shift+Enter**
> multi-line and **#4 Enter=Apply** in the write box were re-fixed (focus gate via
> stored `resp.has_focus()`) but NOT yet owner-verified.
>
> **The blocker is a HANG (app "Not Responding" = infinite loop in one
> `update()`), not a crash** (stderr + panic hook both empty). **Repro:** open the
> **Hatch** panel (docked right, "HATCH 1 region(s)" live prompt) → press the
> **Text** rail glyph (text panel opens *while* hatch stays open → BOTH dockable
> panels open) → nothing visibly happens → press **Esc** → hang. Owner also noted
> the FIRST Esc "didn't exit hatch".
>
> **Leading hypothesis:** two dockable dock panels open at once (hatch + text)
> is the new variable. Likely a layout/loop from both docking/floating, or the
> hatch_running + text-panel + Esc interaction. **Fix direction:** make the
> dockable command dialogs **mutually exclusive** — starting `text` should CLOSE
> the hatch panel (and vice-versa) — and/or find the actual loop (check
> `dock.rs` floating branch + the global Esc path at app.rs ~25714 with both
> panels open). Also fix "Esc doesn't exit hatch when text panel open."
>
> **Debug aid in tree:** `cad_app/src/main.rs` has a temporary panic hook writing
> `panic_log.txt` — REMOVE once the hang is fixed. `crashlog.txt`/`panic_log.txt`
> are gitignored/uncommitted debug artifacts.


> **Status: IMPLEMENTED (local, awaiting owner test) — 2026-07-14.** Built on the
> dockable dialog template as `render_text_input_dialog` +
> `text_dialog_body`/`text_style_section`/`text_parameter_section`/
> `text_paragraph_section` in `cad_app/src/app.rs`; wiring logged in
> `KERNEL_EDITS.md #026`. The two open decisions below were taken with the
> **default plan** (wire what the kernel supports, stub the rest disabled,
> content = single-line-per-`\n`): functional = Style/Font/New/Set-current/
> Height/Oblique/Layer/Color and alignment **L/C/R**; everything else is a
> visible-but-disabled stub. Panel stays open across placements (Apply/Enter
> commits + re-arms for the next anchor click; Esc / grip→Close end the command).
> Change here if the owner wants a different split after testing.


The **Text** editor dialog, designed from the owner's attachment and approved
(v2). It sits on the shared dialog template (`DIALOG_UI_TEMPLATE.md`) — reuse the
rail header, `pp_section`, field boxes, spec bars, and the half-round action
button. This doc records the approved layout + parameters so it can be built.

> **Compactness is a requirement.** The panel packs a lot; keep it dense — small
> row gaps, 24–26px controls, tight sections. Prefer a slightly wider panel
> (~276) over taller rows. Don't let the spacing balloon.

Tokens: `INSPECTOR_UI_REFERENCE.md §9`. Reusable components: `DIALOG_UI_TEMPLATE.md`.

---

## Shell + header

- Dialog-template shell: surface-1 card, **~276** wide, radius 12, padding ~14.
- Rail header titled **"Text"** — collapse chevron (minimise), grip → Close, drag
  handle, arrow cursor. Same as Hatch/Inspector.

## Section 1 — ▼ STYLE (collapsible)

Two equal-width columns.

- **Left column** (all three boxes the **same width**):
  - **Style** dropdown (`None` / named styles) — solid ▼.
  - **Font** dropdown (`Romans`, …) — solid ▼.
  - **Variant** dropdown (`Regular` / Bold / Italic…) — solid ▼.
- **Right column**:
  - Row 1: **New** pill (accent outline) + **Set current** pill.
  - Below: **live preview** box (surface-0 + border) rendering a sample
    `AaBbCc` / `01234` in the selected font/variant — spans the remaining height so
    both columns bottom-align.

## Section 2 — ▼ PARAMETER (collapsible)

Two fields per row (each = the field box with a solid ▼).

- **Layer** (swatch + name) · **Color** (swatch + name).
- **Height** — icon `A`+small`A` (24px) + value box (`24`, Mono) · **Line spacing**
  — line-height icon + value box (`Auto`).
- **Oblique** — icon **`O /`** (slash clear of the O, letter-spaced) + value box
  (`10°`) · **Tracking** — icon **`ab`** over a horizontal double-arrow + value box
  (`Auto`).

## Section 3 — ▼ PARAGRAPH / TOOLS (collapsible)

- **Row 1 (toggles):** numbered-list · bulleted-list  |  align-left · center ·
  right · justify  |  **abc** (underlined). Grouped with small gaps; active toggle
  = `surface-3` background.
- **Row 2:** ☐ **Spell Check**  … (right) an **@** button + a **find** button (a
  magnifier with an **"a" inside the lens**). Buttons are proper-sized (h26, r6).
- **Row 3:** ☐ **Edit Dictionary**.
- **Divider** closes the section (before Apply).

## Footer

- **Apply** — half-round pill, **centred, ~60% width**, cyan + on-accent.
- Multi-line **content** box (`Write here` placeholder), ~82 high.
- Centred hint: `Enter = Save · Esc = Cancel`.

---

## Build scope — functional vs stubbed (OPEN — confirm before/**during** build)

Much of this isn't in the kernel yet. Proposed handling: wire what exists, render
the rest **visible but disabled** so the layout is complete and nothing lies.

| Field | Today | Plan |
|---|---|---|
| Style name, New, Set current | text styles exist | functional |
| Font | only `standard` / `monospace` | dropdown lists those; more when LFF/SHX loader lands |
| Variant (Regular/Bold/Italic) | not in kernel | stub (disabled) until a variant/oblique-bold model exists |
| Height | `TextStyle.default_height` | functional |
| Oblique | `TextStyle.oblique` | functional |
| Tracking / letter-spacing | not in kernel | stub |
| Line spacing | not in kernel (single-line text) | stub |
| Layer / Color | exist | functional (spec bars → layer popup / ACI wheel) |
| Lists (numbered/bulleted) | not in kernel | stub |
| Alignment (L/C/R/justify) | single-line text has justify only | wire what maps; stub the rest |
| Spell check · abc · @ · find · Edit Dictionary | not in kernel | stub (UI only) |
| Content box (`Write here`) | TEXT places a single-line string | single-line/`\n`-split now; **true multi-line (MTEXT) = kernel work** |

**Two decisions still needed from the owner:**
1. Which stubbed items (if any) must be **functional now** vs. can ship disabled.
2. **Single-line vs true multi-line (MTEXT).** MTEXT needs a new kernel text/
   paragraph model — a separate task; if wanted, log under `KERNEL_EDITS`.
