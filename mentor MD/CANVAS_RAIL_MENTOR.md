# CANVAS RAILS — floating icon-rails (mentor spec)

A family of **docked icon-rails** that lock into a **flush top dock above the canvas** —
the horizontal analog of the Left Rail. Same tray styling as the Specs rail, but
**icon-based** (like the Draw/Modify command rails) with optional `▸` flyouts. Each rail
is variable-length, toggled from Tools, closable per-icon or whole, and drag-reorderable
among sibling rails.

Grounding: command rails = `WORKSPACE_SYSTEM §2`; icon language = `THEME_SYSTEM §5.12`;
flyout behaviour = `METHOD_ACCESS_MENTOR.md §2.1`; tray/grip = `SPEC_RAIL_MENTOR.md §2/§5`.
App-layer only — wire to existing commands; parser/run_command/tool state machines NOT
touched.

---

## 0. Status — THE REFERENCE (built + verified 2026-07-14)

The **Zoom rail (§6) is built, verified, and is the canonical reference** for every future
canvas rail. **A new rail = a new icon set + a Tools toggle — nothing structural.** Reuse
its machinery:

- Reserved **`TopBottomPanel::top`** added **after** the left rails + Inspector + command
  bar and **before** the CentralPanel → the strip spans the center column, directly above
  the canvas and flush-left with it.
- Strip reserved height = **`SPECS_TRAY_H`** (the shared rail height), **zero inner
  margin** (no top/bottom gap), **left padding 0** (flush-left).
- **Shadow** painted on a **`Middle`-order layer** (bottom + right bands) so it falls onto
  the canvas below the exact-height strip (`paint_rail_shadow`).
- Shared: `#46525E` border · the 5×1.5 `#1A2430` grip (`grip_edge` 5) · thin-crisp icons ·
  click-run · per-icon right-click Close · grip right-click Close/Reset · Tools toggle ·
  rail drag-reorder.

**To add the next rail:** pick its icon set (existing commands only, §5) and add a Tools
toggle (§4); everything above is inherited — do not re-solve the dock/shadow/grip.

---

## 1. Tray & placement

- **Fill = `#34414B`** (the Specs-rail / separation-line tone). **Square corners.**
- **Height = the shared rail height** (~32). **Length = variable** — hugs its icons + grip.
- **Locked to the TOP of the canvas — a flush top dock**, the **horizontal analog of the
  Left Rail** (`WORKSPACE_SYSTEM §2`): exactly as the Draw rail locks flush to the canvas's
  **left edge**, this locks flush to the canvas's **top edge**.
  - **Strip height = the rail height — NO gap top/bottom.** It sits tight between the
    category/menu bar (above) and the canvas (below). No padded band around it.
  - **Flush LEFT with the canvas's left edge** — the first rail starts at the canvas's
    left edge (right after the left rails), **left padding = 0**. The reserved top panel
    spans the center column, so its left edge *is* the canvas left edge.
- Rails **lock into this strip side by side, left → right, with 0 spacing** — adjacent
  rails **butt flush** together (no gap between them); the per-rail **1px border is the
  divider** between them. **Drag a rail to reorder** it among them (**rail-level**; icon
  order *within* a rail is fixed — §3). Open rails + order remembered (`WORKSPACE_SYSTEM §5`).
- **Boundary:** a **1px border (`#46525E`)** + a **drop shadow on the BOTTOM and RIGHT
  edges** (the edges facing the canvas) so the dock reads as raised **above** the canvas.
  **The shadow must be clearly VISIBLE** — soft, ~4–6px reach, dark ~40–50% opacity. The
  bottom shadow runs continuously along the **whole dock**. The **right shadow is drawn on
  EVERY rail's right edge** (not just the last one) — so between two adjacent flush rails
  the vertical shadow acts as a **stronger separator** than the 1px border alone. *(Not
  top — the top is flush under the category row.)*
- **Grip** at the right end: **5 lines, each 5px × 1.5px, 1.5px vertical gap, `#1A2430`
  (surface-1, a step darker than the old `#223040`), positioned `grip_edge` (5px) from the
  tray's right edge**. *(The updated, larger grip — the old 3×1/2px read too tiny.)*

---

## 2. Icons

- Each icon = **one command**, painted **directly on the tray** (no per-icon field box).
- **As thin as stays crisp** — monochrome, **sized to the rail height** (icon ≈ 20–22 in
  the ~32 tray), comfortable hit area (~28–30px wide per icon). **Tune on the target
  display:** start at **0.75px**; if it softens/antialiases, step up until crisp (≤1px).
  Pick the **thinnest value that renders sharp** on the actual hardware — one shared icon
  stroke token for all rails.
- **Uniform optical sizing — every glyph fills the SAME display box.** All rail icons
  share one **display box** (the ~20–22px icon box). Each glyph is **fitted so its visual
  bounding box occupies the same fraction (~85–90%) of the box, centered** — NOT dropped
  in at its own natural scale. **Scale compact glyphs UP to match spanning ones:** e.g. the
  Radius/Diameter **circles must be as large as the linear-dim / Extents glyphs** (they
  currently read much smaller). Small optical allowance: round glyphs may need a hair more
  fill than square ones to look equal. **This is the global icon rule — `THEME_SYSTEM
  §5.12`** (applies to every icon everywhere, not just rails); the rails are one instance.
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
- **No drag-to-reorder of ICONS** within a rail — icon order is the rail's default; Reset
  restores it. *(Rails themselves DO drag-reorder in the top strip — §1. Different
  granularity: icons fixed, whole rails movable.)*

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

Docked icon-rail, **5 icons, no flyouts**, wired to the existing ZOOM command:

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

## 6b. Dimension rail (second instance)

Docked icon-rail, **7 icons, NO flyouts** (owner: all types flat on the rail — no `▸`),
wired to the existing smart **`dim`** command (`DimForce` overrides) + the Dim Style
Manager.

| Icon | Glyph | Wires to |
|---|---|---|
| **Dimension** (auto) | linear dim + cyan spark | smart `dim`, `DimForce::Auto` (click-decides) |
| **Horizontal** | horizontal dim | `dim` + `DimForce::Horizontal` |
| **Vertical** | vertical dim | `dim` + `DimForce::Vertical` |
| **Aligned** | diagonal dim | `dim` + `DimForce::Aligned` |
| **Radius** | circle + radius arrow | `dim` + `DimForce::Radius` |
| **Diameter** | circle + through-arrow | `dim` + `DimForce::Diameter` |
| **Dim Style** | dim line + gear | **click → opens the Dim Style Manager** (`DimStyle` / `dim_style_manager_open`) |

- **No flyouts** — every type is a direct icon, no `▸`. ("Dimension" and "Auto" are the
  same smart dim → one icon.)
- Each type icon **invokes the smart `dim` command with the matching `DimForce`** (existing
  app-layer state; sticky per the command loop). No frozen edits.
- **Dim Style is a plain click → opens the Manager** (not a picker flyout).
- **Tools → "Dimension rail"** toggle.
- All dock / grip / shadow / icon-styling inherited from §0–§5.

---

## 7. Exit criteria

- `#34414B` square tray in a **flush top dock**: strip height = rail height (**no gap
  top/bottom**), **flush-left with the canvas edge**, tight between the menu bar and the
  canvas; rails **side by side**, **drag a rail to reorder** (order remembered); each rail
  has a **1px `#46525E` border + shadow on the bottom/right**; grip = **5 lines, 5×1.5px,
  1.5px gap, 5px (`grip_edge`) inset**; icons at the thinnest-crisp stroke.
- Zoom rail shows the 5 icons (Extents/Window/Previous/Selected/Reset), thin + matched to
  height, each running its **existing** zoom command; no flyouts, no Pan/RealTime/In/Out.
- Click runs; right-click icon → Close (that icon); right-click grip → "Close Zoom rail" +
  "Reset" (restore all 5); **Tools "Zoom rail" toggle** shows/hides it.
- **Icons don't reorder; whole rails DO drag-reorder** in the dock. No frozen edits.
