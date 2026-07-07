# CANVAS RAILS — floating icon-rails (mentor spec)

A family of **floating icon-rails** that sit **on top of the canvas**. Same tray styling
as the Specs rail, but **icon-based** (like the Draw/Modify command rails) with optional
`▸` flyouts. Each rail is variable-length, toggled from Tools, and closable per-icon or
whole. **First instance: the Zoom rail (§6).**

Grounding: command rails = `WORKSPACE_SYSTEM §2`; icon language = `THEME_SYSTEM §5.12`;
flyout behaviour = `METHOD_ACCESS_MENTOR.md §2.1`; tray/grip = `SPEC_RAIL_MENTOR.md §2/§5`.
App-layer only — wire to existing commands; parser/run_command/tool state machines NOT
touched.

---

## 1. Tray & placement

- **Fill = `#34414B`** (the Specs-rail / separation-line tone). **Square corners.**
- **Height = the Specs-rail height** (~32) — one shared rail height across all rails.
- **Length = variable** — hugs its icons + the grip.
- **Floats over the canvas** (overlay above the drawing). **Draggable to reposition**;
  position is remembered (`WORKSPACE_SYSTEM §5`). Sensible default anchor (e.g. top-left
  of the canvas) on first show.
- **Grip** at the right end — identical to `SPEC_RAIL_MENTOR.md §5`: **5 lines, 3×1px,
  1px gap, `#223040`, 2px from the right edge**.

---

## 2. Icons

- Each icon = **one command**, painted **directly on the tray** (no per-icon field box).
- **Thin ~1px stroke, monochrome**, **sized to the rail height** (icon ≈ 20–22 in the ~32
  tray), comfortable hit area (~28–30px wide per icon).
- **Tone:** light-muted for contrast on the `#34414B` tray (≈ `#C2CAD2`). **Hover** = a
  subtle tint (a step lighter tray / `surface-2`-ish), instant.
- **Subcategory `▸` (only where a flyout exists):** a small arrow at the icon's
  **bottom-right corner** (like the Draw/Modify rail). **Hover-opens** the flyout
  (`METHOD_ACCESS §2.1`). Icons without a subcategory have **no arrow**. *(The Zoom rail
  has none.)*

---

## 3. Interactions

- **Click** an icon → run its command.
- **Right-click an icon → "Close"** — removes **just that icon** from the rail.
- **Right-click the grip → a 2-item menu ONLY:**
  - **"Close [rail name]"** → closes the **entire rail** (reopen via the Tools toggle).
  - **"Reset"** → restores the rail's **default icon set + order** (brings back any
    individually-closed icons).
  - No per-icon list — just those two items (same rule as `SPEC_RAIL §5`).
- **No drag-to-reorder** on these rails (owner decision) — icon order is the rail's
  default; Reset restores it. Right-click close/reset only.

---

## 4. Tools-menu integration

- Each rail gets a **checkbox toggle in the Tools menu** (cyan check on / empty box off,
  `MENU_DROPDOWN §8`) to show/hide it — exactly as done for the Specs rail. E.g.
  **"Zoom rail"**. *(If rails proliferate, group them under a `Rails ▸` submenu in Tools;
  one toggle each for now.)*

---

## 5. Icon-set = existing commands only

A rail carries **only commands that already exist** — no invented one-click actions. If a
useful op isn't a real command, either add it deliberately (app-layer) or leave it out.

---

## 6. Zoom rail (first instance)

Floating icon-rail, **5 icons, no flyouts**, wired to the existing ZOOM command:

| Icon | Glyph | Wires to |
|---|---|---|
| **Zoom Extents** | expand-to-corners | `zoom_extents()` (fit all) |
| **Zoom Window** | dashed marquee rect | ZOOM Window (`WinFirst` — `zoom_start("w")`) |
| **Zoom Previous** | counter-clockwise back arrow | view-history back (Previous) |
| **Zoom Selected** | dashed box around a filled shape | ZOOM Object (`ObjectSel` — `zoom_start("o")`) |
| **Reset View** | home / house | the View-menu Reset View action |

- **Dropped:** Zoom In / Zoom Out (no discrete command — zoom is scroll/scale), **Pan**
  (owner removed), **RealTime** (owner declined). Icons thin, matched to rail height, on
  the `#34414B` tray.
- **Tools → "Zoom rail"** toggle.

---

## 7. Exit criteria

- Floating `#34414B` square tray at the shared rail height, over the canvas, draggable +
  position remembered; grip per `SPEC_RAIL §5`.
- Zoom rail shows the 5 icons (Extents/Window/Previous/Selected/Reset), thin + matched to
  height, each running its **existing** zoom command; no flyouts, no Pan/RealTime/In/Out.
- Click runs; right-click icon → Close (that icon); right-click grip → "Close Zoom rail" +
  "Reset" (restore all 5); **Tools "Zoom rail" toggle** shows/hides it.
- No drag-reorder. No frozen edits.
