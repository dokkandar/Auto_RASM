# DIALOG STANDARD — the shared dialog foundation (mentor spec)

The **authoritative** foundation for every AutoRASM **dialog / tool panel**. Distilled from
the finalized, owner-approved **Hatch dialog** (the first dialog built on it) — reconciled
from the coding agent's `coding agent md/DIALOG_UI_TEMPLATE.md`. **Reuse these pieces
verbatim; only the CONTENT (which sections/fields) is per-dialog.** A dialog's own doc (e.g.
`HATCH_DIALOG_MENTOR.md`) owns only its content + layout and points here for the shell/parts.

Grounding: Inspector template = `INSPECTOR_DESIGN_MENTOR.md`; header = its rail-style header;
tokens = `THEME_SYSTEM §5`. Each part names the shipped helper so the pattern is ONE
implementation, not re-invented per dialog.

---

## 1. Shell + header

- **Shell = the Inspector panel:** `surface-1` card, **264** wide, padding **16**, radius
  **12**, `flush_body` (panel paints its own 16px padding).
- **Header = the Inspector rail-style header** (`rail_header`): fill `#34414B`, height **~30**,
  **title in the menu-bar category font** (`TextStyle::Button`), whole band = the **drag
  handle**. **No hairline** under it.
- **Shadow — IDENTICAL to the draw rail** (`paint_rail_shadow`; `DRAW_RAIL §1/§2`): the
  **header casts a soft drop shadow onto the body**, AND the **panel casts the rail edge
  shadow** — soft drop shadow on the canvas-facing edges when docked (right/bottom, or
  left/bottom when left-docked), or a **full soft drop shadow around the card when floating**.
  Same params as the rail; depth comes from the shadow, never a stroke. *(Currently MISSING in
  the Hatch build — must be added.)*
- **Collapse chevron** at the header **LEFT** (▾ open / ▸ collapsed): minimises the whole
  panel to just its header band; click again to restore (`DockConfig.collapsible`).
- **Grip** at the header **RIGHT** (5 lines, 5×1.5px, `#1A2430`): **right-click → single-row
  "Close"** flyout (normal tone). **No `×`.** Close is the *only* thing that dismisses the box.
- **Cursors:** the header band = **default arrow**; the **grip + collapse chevron = pointer**.
- **Docking:** floats by default; docks **Right** (default) or **Left**. A **left dock lands
  between the Draw/Modify rails and the canvas** (rendered after the rails).
  `DockConfig { rail_header, collapsible, dock_region: Right, alt_region: Some(Left), size/min
  264, float_w 264, flush_body }`.

- **Header is EDGE-TO-EDGE at the panel's OUTER width, in BOTH float + dock — always.** Paint
  `rail_header_band` at the panel's **full outer rect**, **above and outside** any body
  `ScrollArea` and any body `inner_margin` (header first at outer width; the padded/scrolled
  body is a separate region below). If a dialog's header looks inset, it has wrapped the header
  inside its scroll/margin — don't. *(Bug seen on Text vs Hatch; the header treatment is
  identical — the difference was Text's body scroll/margin swallowing it.)*
- **Height = content, capped near full-viewport.** The panel sizes to its **content's natural
  height** (`auto_shrink`), **capped at `float_max_h_frac` (~0.9 of the viewport)**, and
  **scrolls only past that cap.** Do **NOT** pin it to a fixed short height (a `canvas − 300`
  cap made the Text box ~40% too short). Applies to **all** dialogs.

## 1b. Docking & stacking — a panel STACK per side

- **Each dock side (Left / Right) is an ORDERED STACK of panels, not a single panel.** The
  side lays its panels **top → bottom**; each stays a self-contained card (own header +
  collapse + grip→Close + shadow, §1). **The Inspector is one of these panels** — it stacks in
  the same column as the dialogs.
- **Width = 264** (all panels share it) → the column is 264 wide. **Gap = 8px** between stacked
  cards (each reads as its own card).
- **Reorder:** drag a panel's **header** up/down within the column; a **2px cyan insertion
  line** marks the drop slot (reuse the rail-glyph reorder pattern).
- **Drop-insert:** drag a **floating** panel onto the column → the same cyan line shows where
  it lands; release inserts it at that index. Drag a panel **out** past the column → it floats.
- **Collapse:** the header collapse chevron (§1) shrinks a panel to just its header **in
  place**; the panels below take the freed space (stack many, expand the one in use).
- **Overflow:** if the stack is taller than the viewport, the **column scrolls**.
- **Persistence (session):** remember the **stack order** and each panel's **collapsed state**.
  A newly-docked panel lands at the **drop index** (or the bottom if dropped on empty space).
- **Model:** the dock region holds a **`Vec<PanelId>` per side**; `DockHost::show` lays out the
  stack. `dock_region` = default side, `alt_region` = the other allowed side; a panel lives in
  only one side's stack at a time.

## 2. Collapsible section — `pp_section`

`pp_section(ui, id, "TITLE", default_open, divider, body)` — the same collapsible group the
Inspector uses:
- **1px `#34414B` divider ABOVE** (except the first section), then a clickable header row
  (h **18**): **solid chevron 4.5px** (~30% larger than egui's default; ▼ open / ▶ collapsed)
  + **8** + caption **Geist 11/500 UPPERCASE muted**.
- Click toggles; **state persists**. `section → content 12`; `group-gap 12`.

## 3. Value box — `num_box` (unclipped border)

- The Inspector field: fill `surface-0 #141C25`, **1px `#34414B` border**, radius **4**,
  height **24**, value **Mono 12 `text-primary`**, **left-aligned**; editable (type or drag).
- **⚠ Draw the box with the UNCLIPPED painter** (`ui.painter().rect(...)`, NOT
  `painter_at(rect)`) — `painter_at` half-clips the 1px border and it reads as "covered by the
  fill." **This applies to EVERY bordered box in a dialog** (value boxes, spec bars, swatches).

## 4. Spec bar (dropdown to a picker) — `spec_bar`

- A `surface-0` box (r4, **unclipped** 1px border, h **24**): **swatch 13×13 r2** + **8** +
  label + the **solid ▼ dropdown arrow** = **`pp_arrow`** (the exact Specs-rail / Inspector
  arrow: `cx = right − 12`, size **3.5**, muted). The bar returns the click response; the
  caller opens the picker (Layer → layer popup, Color → ACI wheel).

## 5. Method glyph buttons (when a dialog has selection methods)

- **Glyph-only**, with the **name BENEATH** (Geist 11/500). **Hover-only ~20×20 `surface-3`
  backfill** — **no persistent button box**. The **active** method's **name = accent**.
- Active-method accent lives on the glyph's operative element (e.g. Select = fully accent
  cursor; a pick-point crosshair stays grey with an **accent centre dot**).

## 6. Angle dial — `angle_dial`

- **Tick ring:** 24 ticks, **0° at the RIGHT, CCW positive** (the app convention); cardinals
  (0/90/180/270) longest + brightest, 45s medium, minors short.
- **Outer cyan SWEEP ARC:** round-capped `#00E5FF`, drawn from **0° to the value, SIGNED**
  (CCW for +, **CW for −**) — it shows the whole sweep, not just a handle.
- **Centred editable value:** frameless (no box) DragValue, **same text specs as a value box**
  (Mono 12, `text-primary`), range **−360…360** (accepts e.g. −45°). Type to edit, or **drag
  the ring** to set the angle by direction (both ways).
- Size it to **align its bottom** with the neighbouring field stack (e.g. 3 stacked fields =
  3×24 + 2×8 = **88**).

## 7. Primary action button (Apply / OK)

- **Full width, height 24** (= a value box), **half-round (radius 12 → pill ends)**. Fill
  `accent`, label `on-accent` **Geist 13/500**; **greyed** (`surface-2` / `text-disabled`)
  when disabled. A **centred hint** beneath (`Enter = … · Esc = …`, muted 11px). Spacing:
  **14 above** the button, **4 below** to the hint.

## 8. Live command-bar prompt (command-driven dialogs)

- While the dialog's command runs, the command bar shows the command **chip** (glyph + NAME)
  + bracketed **clickable keyword chips** `[A / B / …]` routed back through `run_command`,
  active option in accent. Drive it from a `*_running` flag so idle machinery can't clear it.
  (Reuses `COMMAND_BAR_MENTOR.md §5`.)

## 9. Behaviours (command-driven dialogs)

- **The dialog's selection/target is its OWN set**, decoupled from general selection — fed
  only by its armed methods or a **pickfirst** selection captured at open. Other commands
  never leak in; the box can stay open beside them.
- **A method is armed by default** on open; the **last-used method persists** to the next run.
- **Apply commits and KEEPS the box open.** **Enter commits ONLY when no write/edit box has
  focus** (Enter = Apply for field-only dialogs like Hatch); when a write box HAS focus,
  **Enter = newline and ONLY Apply commits** (see input ownership below). **Esc exits the
  command** (clears the live prompt) but **leaves the box open**. The box closes **only** via
  **grip → Close**; the **collapse chevron** minimises to the header.
- **Input ownership — while a dialog's write/edit box has keyboard focus, EVERY keystroke
  belongs to that box** (Enter/Shift+Enter = newline, Space = space, typing = text). The global
  command line, repeat-last-command, draft-commit, and global-Esc handlers **must NOT act on any
  key** while a write box is focused. **Only Apply commits — Enter never commits from inside the
  box.** (Gate all global key routing on "a dialog write-box has focus.") *This is the root fix
  for the Text dialog's "Enter destroys the text" bug and unblocks multi-line.*
- **Exactly ONE active *command* dialog** at a time (one that consumes canvas clicks — e.g.
  Hatch, Text). Panels **stack freely** (§1b), but opening/focusing a command dialog makes it
  the active one and **disarms the others** (they stay open + docked, just not eating canvas
  clicks). Passive panels (Inspector) never consume canvas input. **Esc + the confirming click
  go to the ONE active command.** **Don't mutual-exclude-CLOSE dialogs — disarm, keep open.**

---

## 10. Design rules for a new dialog

1. **Start from the shell (§1):** 264, rail header, grip→Close, collapse chevron, dock R/L,
   arrow cursor on the band.
2. **Group content in `pp_section`s (§2)** — collapsible, divider-above-all-but-first.
3. **Every value = the field box (§3)** with the **unclipped border**; numbers Mono 12, names
   Geist 13, left-aligned. Pickers use the **spec bar (§4)** with the solid ▼.
4. **Primary action = the half-round button (§7)** at value-box height + Enter/Esc hint;
   disabled state greyed.
5. **Command-driven dialogs** get the **live prompt (§8)** and the behaviours (§9).
6. **Tokens only** (`THEME_SYSTEM §5`) — never invent per-dialog colours/spacing/radius/type.
7. **Never** use the egui-default look on a field; **never** clip a box border with
   `painter_at`; **never** close the box on Apply/Esc (grip → Close only).
