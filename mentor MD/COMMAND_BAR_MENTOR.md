# COMMAND BAR — edits to the existing bar (mentor spec)

**Edits to the EXISTING command bar** — not a rebuild. Keep the current output/history
behaviour; change the chrome, the grip, and how the *running command* renders.

Grounding: command bar = `WORKSPACE_SYSTEM §2`; grip = `SPEC_RAIL_MENTOR.md §5` (the
standardized rail grip); icon sizing = `THEME_SYSTEM §5.12`. App-layer only — reads the
existing running-command + its live prompt/options; parser/run_command/tool state NOT
touched. **Drops the HEADER_STANDARD band for the command bar** (`HEADER_STANDARD §4`).

---

## 1. Remove

- The **header band** — the `Command` **title** and the **× close** button. No header.
- The **run button**.

## 2. Left grip (full-height)

- A **full-height background strip on the LEFT** of the bar, fill **`#34414B`** (the rail
  tray tone), spanning the whole command-bar height.
- On it, the **standardized rail grip**: **5 lines, each 5px × 1.5px, 1.5px gap, `#1A2430`**
  — identical to `SPEC_RAIL §5`. The lines sit **pinned to the TOP** of the strip (not
  centered).
- The grip is the **move handle**: **drag to float / re-dock** (§3). **Hovering the grip
  shows the move/grab cursor** (grab hand) so it reads as draggable.
- **Right-click the grip → a flyout** with **"Close command bar"** (hides the bar; reopen
  from the View/Tools menu toggle). *(May also offer Float / Dock.)* Use the shared flyout
  design (`METHOD_ACCESS §2.1`). **The flyout must STAY OPEN until dismissed.** *(Bug: it
  opens and closes immediately — the right-click must open a persistent menu, not flash.)*

## 3. Docking

- **Docked by DEFAULT** — the bar must **open docked**, not floating. *(Bug: it currently
  opens floating — initialize the dock state to Docked.)*
- **Docked ⇄ float is BIDIRECTIONAL** — drag the grip onto the canvas → floats; drag back
  to the edge → re-docks; **and a docked bar must float again**. *(Bug: once docked it
  can't be floated — fix the docked→float transition.)* Remember the state.
- **Floating = FREE position** — when floated, the bar is **freely draggable anywhere** on
  the canvas (including the middle), via the grip. *(Bug: it currently sticks to the bottom
  edge and can't be moved to the middle — make the float a free-position window.)*
- **The docked bar sits ABOVE the status bar** — the status bar is the bottommost pinned
  panel; the command bar docks **above** it. The **input pill must be fully visible, never
  covered** by the status bar. *(Bug: the pill is currently covered by the bottom status
  bar — fix the panel order / z so the bar sits above it.)*

## 4. Output / history area — UNCHANGED

- The scrolling **history/results** stay exactly as now (index stats, `+ #n …` echoes,
  `command: …`, `! usage: …`, etc.), same mono styling. This is the "processed" area.
- **Inset 32px** on both sides (see §6), left-aligned in one column with the input pill.

## 5. Input pill — the running command renders INSIDE it

The existing **full-round input pill** (cyan focus border) now hosts the **live running
command** inline:

```
[icon] NAME   prompt text   [ sub-commands ]:   ▏
```

- **`[icon]`** — the running command's glyph (optical-sized per `THEME §5.12`), muted.
- **`NAME`** — the command keyword (e.g. `PLINE`), **bold, `text-primary`**.
- **prompt text** — the live prompt (`Specify next point or`), muted.
- **`[ sub-commands ]:`** — the current options; **brackets muted**, **keywords light**
  (`#C5CDD5`), **plain text** for now. *(Clickable keywords = easy future add: click a
  keyword to invoke that option, cyan on hover.)*
- **cursor** at the end; the user types after the prompt.
- The `[icon] NAME` **sticks for the whole command** (across its follow-up prompts —
  starting/ending width, etc.).
- **Idle** (no command): the pill shows `>` + a muted placeholder (`type a command`).
- **Font: mono** across the whole bar.
- Everything the pill shows (name, prompt, options) comes from the **existing running-
  command state** — it's a re-render of the live prompt *inside the pill* instead of the
  output area. The output area keeps the **history**.

## 6. Spacing

- Input pill **inset 32px** on **both** sides; the output/history text uses the **same
  32px** inset → pill and log share **one left-aligned column**.
- The **16px grip strip** sits **outside** that column, on the far left.
- **Above / below the pill (vertical):** **8px** from the last history line to the pill,
  and **8px** from the pill to the command bar's **bottom edge** — symmetric (was ~10px
  below).

## 7. Fixed height — NO resize (revised 2026-07-14)

- **Remove the resize entirely** (owner decision — drop the top-edge handle, the
  `resizable` panel, and the `env.CmdH` persistence).
- The command bar is a **fixed height**: exactly **4 history lines** above the input pill,
  + the pill, + the top/bottom padding (§6).
- The output/history shows the **last 4 lines**; if there's more, it **scrolls inside**
  that 4-line area. The input pill stays pinned at the bottom.
- Only one handle now: the **left grip = move/float** (§2/§3).

---

## 8. Exit criteria

- No header/title/×; no run button.
- Full-height `#34414B` left grip strip with the standardized 5-line grip pinned to the
  top; drag it to float/dock (default docked).
- Running command renders inline in the pill: `[icon] NAME  prompt  [ options ]:` + cursor,
  mono, chip sticks across the command's prompts; idle shows `>` + placeholder.
- Pill + history share a 32px-inset column; grip strip outside it.
- Bar height-resizable from the top edge (history grows, pill pinned), remembered.
- No frozen edits; command bar no longer draws the HEADER_STANDARD band.
