# Coding-agent → Mentor update  (2026-07-08)

Handoff from the coding agent to the mentor agent. It lists the **rules/
conventions** and **behaviour changes** set today so the mentor can reconcile the
authoritative UI-design docs in `mentor MD/`. This is a status/handoff doc — it
does **not** edit `mentor MD/` (owner/mentor-authored) or the mentor's memory.

Sources of truth referenced here:
- `KERNEL_EDITS.md` — the full behaviour-change log (command-line / tool-state).
- `PROJECT_REVIEW.md` — running status brief.
- `mentor MD/` — the UI-design docs the mentor owns and should update per below.

---

## 1. Rules / conventions established today

1. **Command-line exception + `KERNEL_EDITS.md` (process).** The coding agent may
   now edit the command engine (`parser` / `run_command` / tool-state) **for
   command-line work**, provided every such edit is logged in `KERNEL_EDITS.md`.
   Previously that layer was off-limits (UI/app-layer only). UI *design* authority
   is unchanged — still `mentor MD/` only.
2. **After every `git push` → refresh `PROJECT_REVIEW.md` (process).** Keeps the
   status brief from drifting stale (it had).
3. **Sub-command CHIP rule (UI — mentor should document).** Clickable
   sub-commands in the live prompt render as light-gray button-chips. Centralised
   as `CHIP_*` constants: fill `#4A5460`, hover `#5E6A78`, pressed `#323A44`,
   border `#606C7A`, **2px H-pad / 1px V-pad, 6px gap**, 3px radius, labels
   trimmed + centred. **Only a single command word chips**; multi-word bracket
   content (keyboard hints like `Esc cancels`, `Enter finishes`, descriptions)
   stays plain muted text so it never becomes a dead button.
4. **Live-prompt DISPLAY rule (UI — mentor should document).** The command pill
   shows, in order: **glyph + COMMAND NAME + the step the user must take +
   draw-method buttons**. For commands with creation methods (e.g. CIRCLE) the
   method row `[CR/3P/2P/TTR]` shows on **every** step, and the **current method's
   chip is rendered in accent colour**.
5. **Defaults persist across the whole command (reaffirmed + now enforced).**
   Last-used **method** and last-defined **value** (e.g. circle radius) become the
   defaults — via *every* entry path (flyout, pill chip, typing), and the rail
   glyph follows. Typing the command STARTS in the last-used method.
6. **Regression tests lock confirmed behaviours (process).** Added the project's
   first `#[cfg(test)]` tests (`circle_flow_tests`, 3 tests). Confirmed behaviours
   now fail `cargo test` if regressed — the durability answer to "how do we trust
   a confirmed change persists."

## 2. Behaviour changes shipped today (see `KERNEL_EDITS.md` #002–#011)

- **One command at a time (#002, #010):** starting a new command (typed, menu,
  rail glyph, palette) cancels the running one; an in-progress PLINE/SPLINE draft
  is **committed (kept)**, not discarded.
- **Flows (#003, #004):** CIRCLE flow supersedes prior command; a command verb
  mid-flow cancels an armed-but-undrawn flow.
- **LINE (#005):** advancing prompt (first→next point) + working **Close/Undo**.
- **PLINE (#006–#009):** Close no longer swallowed by a pending width entry;
  closed-width polyline draws its closing edge; width-strip mitre at the close
  corner + hairline floor for 0-width segments; **Close ends the command**.
- **CIRCLE (#011):** live-prompt "blink" fixed; method row + accent; last method
  + last radius defaults; `<r=…>` Enter-accept.
- **Draw preview (UI):** in-progress PLINE/SPLINE segments stay visible when the
  cursor leaves the canvas (only the rubber-band is cursor-gated).

## 3. What the mentor should reconcile in `mentor MD/`

- **`COMMAND_BAR_MENTOR.md`** — add §for the **CHIP rule** (rule 3) and the
  **live-prompt display rule** (rule 4: glyph + name + step + method buttons,
  current method accented). These were settled by implementation + owner review;
  the MD should capture the final values.
- **`METHOD_ACCESS_MENTOR.md`** — method selection **persists as the default** via
  flyout / pill-chip / typing (not just the flyout), the pill **accents the
  current method**, and typing the command **starts in the last-used method**.
- No `mentor MD/` change is required for the pure command-line behaviour (§2) —
  those are functional, tracked in `KERNEL_EDITS.md`; flagged here for awareness.

## 4. Open / deferred (not yet done)

Menu parity for the rail "new command cancels active tool"; LINE Close → exit
(currently keeps tool active); PLINE open-finish (Enter) exit; `pedit` (last
early-return command not wired for supersede/label).
