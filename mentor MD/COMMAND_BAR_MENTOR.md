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
- The grip is a **visual left strip** (matched to the rails) — **NOT** a move handle (the
  bar is docked-only, no float/drag; no grab cursor).
- **Right-click the grip → a flyout** with **"Close command bar"** (hides the bar; reopen
  from the View/Tools menu toggle). Use the shared flyout design (`METHOD_ACCESS §2.1`).
  **The flyout must STAY OPEN until dismissed.** *(Bug: it opens and closes immediately —
  the right-click must open a persistent menu, not flash.)*

## 3. Docking — docked-only, like the canvas rails (revised 2026-07-14)

- **NO floating — removed.** Drop **all** float / drag-to-float / free-position logic (and
  every float bug with it). The command bar follows the **same reserved-dock model as the
  Zoom/Dimension canvas rails** (`CANVAS_RAIL_MENTOR.md §0/§1`).
- **Location: docked UNDER the canvas** — a reserved **bottom** strip between the **canvas**
  (above) and the **status bar** (the lowest bar: dsnap / Grips / EdgMod, below). It is the
  **bottom analog of the canvas rails' top dock**: rails lock to the canvas **top**, the
  command bar locks to the canvas **bottom**, sitting **above** the status bar (status bar
  stays bottommost, full width).
- **The command bar sits FULLY ABOVE the status bar.** The status bar is a reserved bottom
  panel added **first** (bottommost, full width); the command bar is added **after** it,
  directly above. The **input pill is bottom-anchored to the command bar's panel rect** —
  its bottom edge sits a fixed **16px** gap (§6) above the panel bottom (= the status bar's
  top), **painted at an absolute position** so nothing in the history/flow can push it down
  into the status bar. No overlap; the 16px gap is always visible.
- **No move handle, no drag** (nothing floats). The left grip stays as the visual strip +
  the right-click Close menu only (§2).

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
- **`[ sub-commands ]:`** — the current options; **brackets muted**, and each **keyword is
  a CLICKABLE inline toggle**: **click it → runs that option** (equivalent to typing the
  keyword). Light (`#C5CDD5`) by default, **cyan on hover**. This is the method-access
  click pattern applied to the command line — the keywords already parse when typed, so a
  click just injects the keyword (app-layer, no frozen edits).
- **cursor** at the end; the user types after the prompt.
- The `[icon] NAME` **sticks for the whole command** (across its follow-up prompts —
  starting/ending width, etc.).
- **Idle** (no command): the pill shows `>` + a muted placeholder (`type a command`).
- **Font: mono** across the whole bar.
- **Pill height = 25** — slimmer input line (was ~30).
- Everything the pill shows (name, prompt, options) comes from the **existing running-
  command state** — it's a re-render of the live prompt *inside the pill* instead of the
  output area. The output area keeps the **history**.
- **Applies to EVERY command type** — draw, modify, zoom, dim, edit, block, layer, … —
  **not just draw commands.** The icon + name come from the command's **registry entry**
  (`icon_for` + the command name).

### 5.1 The pill renders the app's ONE live prompt — root cause of the "empty pill" bug

- **The pill is driven by a single "current active command + live prompt" source — NOT by
  `self.tool`.** Whatever the app is doing (a draw/modify tool, a **zoom sub-flow**, a
  **block/layer dialog**, dim, …) has an active command (name + icon) and a live prompt
  string; the pill renders both. *(Bug #3: today only `self.tool` feeds the pill, so
  zoom/block/layer push their prompt to the **log** and leave the pill empty.)*
- **The live prompt lives in the PILL, not the log.** Commands that currently write their
  live prompt to the history/log must instead set the app's **current-live-prompt** so it
  renders in the pill. The history/log shows only **past** output (echoes, results,
  errors) — never the live prompt.
- **Starting any command updates the pill immediately** — from a rail, a menu, or typed —
  with **no ESC needed.** *(Bug #4: after a non-tool command, a draw command started
  without ESC routes to the log until ESC clears the stale mode. Unifying the source fixes
  this — the pill reflects the currently-active command directly.)*
- **Icon next to the name (bug #2):** the chip **must** paint the registry glyph
  (`icon_for`) beside the NAME for every command that has one (reserve an empty slot if a
  command has no glyph). It currently shows the name without the icon — wire the icon paint.
- **No overlap with the log (bug #1):** the history/log area must **end 8px above the
  pill's top** and never draw under the bottom-anchored pill — reserve the pill's region so
  they never overlap.
- **ZOOM is the remaining exception — fix it in the pill (this is UI-layer, not deferred).**
  Every zoom state (`ZoomState::Menu / WinFirst / WinSecond / CenterPoint / …`) must set the
  **current-live-prompt** so the pill shows: **`[zoom icon] ZOOM  [ All Center Window …
  ]  <prompt>`** (e.g. `pick the first corner`). The **default sub-command is `Window`**
  (plain click/Enter runs a window zoom) — render it as the default (e.g. listed first /
  marked). Route **all** zoom-state prompts to the pill, not just the entry prompt.

## 6. Spacing

- Input pill **inset 32px** on **both** sides; the output/history text uses the **same
  32px** inset → pill and log share **one left-aligned column**.
- The **16px grip strip** sits **outside** that column, on the far left.
- **Above / below the pill (vertical):** **8px** from the last history line to the pill
  (top); **16px** from the pill to the command bar's **bottom edge** (bottom). Asymmetric:
  **8 top, 16 bottom**.

## 7. Fixed height — NO resize (revised 2026-07-14)

- **No resize.** Fixed height.
- **3 history lines** above the pill (revised from 4) — **all 3 FULLY VISIBLE, none
  cropped.** *(Bug: the top line is currently clipped.)*
- **Compute the height** from the real **mono line-height** (not a magic constant) so
  exactly 3 whole lines fit: `8 (top) + 3 × line_height + 8 (above pill) + pill_height (25)
  + 16 (below)`. No partial/clipped line at the top (3 lines floored to line-height).
  History is **bottom-anchored** — newest at the bottom, showing the last 3 **whole** lines.
  **No in-pill scroll** — older history is reached via the **F1 Command History dialog**
  (§9), not a scrollbar. **Pill height = 25.**
- The input pill stays pinned above the 16px bottom pad.
- Only handle: the **visual left grip + right-click Close** (§2). *(No move/float — docked
  only, §3.)*

---

## 8. Exit criteria

- No header/title/×; no run button.
- Full-height `#34414B` left grip strip with the standardized 5-line grip pinned to the
  top; **visual only + right-click Close** (docked-only, no float).
- **Docked** between the canvas and the status bar; pill bottom-anchored, never under the
  status bar.
- Every command type shows its chip (icon + name) + live prompt **in the pill** (log holds
  past output only); starting a command updates the pill with **no ESC**.
- **F1** opens the Command History dialog (§9).
- Running command renders inline in the pill: `[icon] NAME  prompt  [ options ]:` + cursor,
  mono, chip sticks across the command's prompts; idle shows `>` + placeholder.
- Pill + history share a 32px-inset column; grip strip outside it.
- Fixed height = 3 whole history lines + pill (no resize); no in-pill scroll.
- No frozen edits; command bar no longer draws the HEADER_STANDARD band.

---

## 9. Command History dialog (F1)

- **F1** opens a **Command History dialog** — a Floating-variant dialog
  (`HEADER_STANDARD` Floating: 32 chrome band, title "Command history", close ×) whose
  body is the **full** command history/log (mono, scrollable, newest at bottom).
- This is how you see **older** history — the pill itself stays a fixed 3 lines with **no
  scrollbar** (§7). The dialog is the "expand the log" affordance.
- Read-only list; standard dialog styling; dismiss with the × or F1/Esc.
