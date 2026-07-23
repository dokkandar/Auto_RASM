# UI-mentor handoff prompt — 2026-07-23 (text + command-bar UI SHIPPED)

Paste the block below into the **UI mentor** session (owner of `mentor MD/`). It
frames this batch as **finished/shipped UI** and asks the UI mentor to reconcile
their `mentor MD/` design docs to it — not to re-open the designs. (A separate
`MENTOR_HANDOFF_PROMPT.md` covers the kernel/arch mentor.)

---

You are the UI-design mentor for RUST-AutoRASM (you own the `mentor MD/`
`*_MENTOR.md` docs). The coding-agent session has **shipped and owner-verified**
a large UI batch (branch `windows-ui-session-2026-06-20`, pushed through
`60d14e9` on `HSI-Lighting/RUST-AutoRASM`). Treat it as **final/done, not a
proposal** — reconcile your `mentor MD/` docs to the shipped reality.

**Read first (coding-agent side, what shipped):**
- `coding agent md/MENTOR_UPDATE_FROM_CODING_AGENT.md` **§10** — batch summary.
- `coding agent md/PROJECT_REVIEW.md` — top banners (2026-07-22 → 07-23).
- `coding agent md/TEXT_DIALOG_DESIGN.md` + `TEXT_DIALOG_ISSUES_FOR_MENTOR.md` —
  the Text-dialog design + the 6 issues you were asked to rule on (status below).

**Shipped UI — now the ground truth:**

1. **Command-pill rule (finalised) — ALREADY recorded in `COMMAND_BAR_MENTOR.md
   §10` during the 2026-07-23 reconciliation; just verify it reads as below.**
   Prompt = `cmd: <instruction>   <notes>   [ Sub1 / Sub2 ]`.
   - `[ A / B / C ]` slash-separated **single words** render as clickable chips,
     routed through `run_command(word)`; every chip word must be handled in that
     command's context.
   - **Values are NOTES** (plain muted text, outside brackets), NEVER chip labels
     (`[Height=20]` = dead chip). Active-method chip renders in **accent**.
   - `Esc` / `Enter` / multi-word content = plain text, never a chip. **No "Esc
     cancels" text** anywhere.
   - Reference command = CIRCLE (`⊙ CIRCLE … [ CR / 3P / 2P / TTR ]`); TEXT now
     follows it (`⊤ TEXT click anchor position  h=20 a=0°  [ Height / Angle ]`).

2. **Text dialog UI → a `mentor MD/` text-dialog doc** (create if none; your
   `DIALOG_STANDARD_MENTOR.md` is the shell). Shipped + owner-verified:
   - **Font picker:** first-letter type-ahead (no search box; reads `Event::Key`
     so it never misses), ↑/↓ nav, mouse-hover live preview, click/Enter commit;
     preview **swatch** renders in the real font, AA (crisp, not jagged).
   - **§3 PARAGRAPH / TOOLS:** working = alignment L/C/R, **Bulleted** + **Numbered**
     lists (auto-renumber, marker on the reading-start side incl. RTL), **Underline**
     (under letters only). Still STUB (visibly disabled): Justify, Spell Check,
     Find, @, Edit Dictionary, Variant dropdown, Letter-spacing.
   - **Keyboard ownership (resolves your issue #5):** the write box owns the
     keyboard only while drafting the body (after the anchor click); before it,
     the command line owns it. Enter = Apply, Shift+Enter = newline.
   - **Height/Angle as pill sub-commands:** click the chip (or type the keyword) →
     command line prompts for the value → Enter; height stays synced with the
     dialog field.
   - Multi-line text is ONE paragraph dobject; picks by clicking anywhere on the
     glyphs.

3. **Your 6 Text-dialog issues — status:** **#2 (glyph shear/rotation), #3
   (multi-line), #5 (input ownership) = RESOLVED** as above. **#1 (header
   edge-to-edge), #4 (height/scroll rule), #6 (dialog stacking model) = still
   yours to design.**

**Do (main outstanding UI work is the Text dialog):** create/update a text-dialog
`mentor MD/` doc to record item 2 as authoritative, verify `COMMAND_BAR_MENTOR.md
§10` matches item 1, and settle your remaining issues #1/#4/#6. **Do not** edit
code or `coding agent md/`. Note anything you'd design differently for the owner.

---
