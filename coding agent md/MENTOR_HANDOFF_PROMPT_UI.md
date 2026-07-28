# UI-mentor handoff prompt — 2026-07-27/28 (transform-command prompts + title-bar + file-dialog SHIPPED)

Paste the block below into the **UI mentor** session (owner of `mentor MD/`). It
frames this batch as **finished/shipped UI** and asks the UI mentor to reconcile
their `mentor MD/` design docs to it — not to re-open the designs. (A separate
`MENTOR_HANDOFF_PROMPT.md` covers the kernel/arch mentor; the kernel/IO touches in
this batch are his, not yours.)

---

You are the UI-design mentor for RUST-AutoRASM (you own the `mentor MD/`
`*_MENTOR.md` docs). The coding-agent session has **shipped and owner-verified** the
UI batch below (branch `windows-ui-session-2026-06-20`, pushed `c378c53..011d4dd`
on `HSI-Lighting/RUST-AutoRASM`). Treat it as **final/done, not a proposal** —
reconcile your `mentor MD/` docs to the shipped reality.

**Read first (coding-agent side, source of truth for what shipped):**
- `coding agent md/MENTOR_UPDATE_FROM_CODING_AGENT.md` **§12** — batch summary
  (§12.2 = the app-layer / command-bar UI work that's yours).
- `coding agent md/PROJECT_REVIEW.md` — top banners `2026-07-27 (a)` → `(e)`.

**Shipped UI — now the ground truth:**

1. **Transform-command live prompts now uniform (`COMMAND_BAR_MENTOR.md`).** The
   command-pill rule (glyph + NAME + step + `<state note>` + `[ Word ]` chips, **no
   "Esc/Enter cancels" text**, single-word chips, live state as `<note>`) is now
   applied to **SCALE, MIRROR, STRETCH, TRIM** — the same rule already on MOVE/COPY/
   ROTATE/WALL/POINT. Specifics:
   - **SCALE** — `scale: specify scale factor   <copy {}>   [ Reference / Copy ]`;
     stray hint text removed ("esc=cancel", "pivot point coordinates", "= distance
     from pivot", "type number").
   - **STRETCH** — `stretch: crossing window to select` / `stretch: click destination
     point`; removed "(shift+click excludes)" and "esc=cancels".
   - **TRIM** — step 1 is now **"trim: select dobjects"** (pick cutters), then
     "trim: click objects to trim, or Fence   `<edge {}>`   [ Fence / Edge ]"; the
     selection-method line no longer prints twice; "esc=cancels"/"enter=all" removed.

2. **A finished operation deselects (reaffirm the documented rule).** SCALE, MIRROR,
   STRETCH now clear the selection on commit — matching MOVE/ROTATE — so the objects
   read as "fixed" (no lingering grips / Esc). This is now uniform across the whole
   transform family; fold it into `COMMAND_BAR_MENTOR.md` as the standing rule.

3. **MIRROR Copy toggle — new one-shot pattern.** MIRROR replaced the old Keep/Erase
   choice with a `[ Copy ]` toggle like scale/rotate, but with a **default-ON,
   one-shot** rule: Copy is ON by default (mirror keeps the original + adds the
   reflection); if the user turns it OFF it applies to **that one mirror only**, and
   the next command resets it back to ON. Please document this "default-ON, one-shot
   reset" toggle behaviour (it may become the pattern for other keep/copy toggles).

4. **STRETCH shows grips on the stretch-set.** During STRETCH, grips are drawn on the
   vertices inside the crossing window (the ones that will move), and they ride the
   live move vector so the user sees exactly what stretches. Record this as the
   STRETCH affordance in the command-bar / grips section.

5. **TRIM interaction additions (`COMMAND_BAR_MENTOR.md` + `TRIM` behaviour).**
   - **Fence-trim** — during the target-picking phase, `[ Fence ]` lets the user drag
     a fence line and trims every crossing in one gesture (a trim "method," shown as a
     chip alongside `[ Edge ]`).
   - **`[ Edge ]` toggle** — toggles implied-edge / EDGEMODE trimming (cutters treated
     as infinite lines); current state shown as `<edge on/off>` in the prompt.
   - **No-hijack rule (GENERAL — please document for the whole command bar).** While a
     command is running, **typing a letter that matches a sub-command/method is taken
     as that sub-command, not as launching a new command.** (Bug it fixes: typing `f`
     for TRIM's Fence used to jump to FILLET.) All selection methods are available
     both as clickable toggles AND by typing during the pick; only when NO command is
     active does a typed letter start a new command.
   - The trim **debug window no longer auto-opens** when TRIM starts.

6. **Title-bar current-file name (new top-bar element).** The name of the current
   file (with extension) is now rendered **left of the "AutoRASM 2026" product
   title**, in the category-bar text size / muted tone. If you keep a top-bar / title
   spec, add this element (filename → product title, right-to-left in the QAT row).

7. **File Open dialog (minor).** DWG (`*.dwg`) is now a selectable **Open** file-type
   (alongside DXF/RSM), and the directory picker has **Desktop / Home** shortcuts.
   Note in whatever file-dialog spec you hold, if any.

**Still yours to design (unchanged from last handoff):** Text-dialog issues **#1
(header edge-to-edge), #4 (height/scroll rule), #6 (dialog stacking model)**; and
the only remaining text FEATURE, **Increment 3 = justify** (kernel enum — awaiting
the kernel mentor's ruling).

**Do:** reconcile `COMMAND_BAR_MENTOR.md` (items 1–6 — the transform-command prompt
family, deselect rule, MIRROR one-shot-Copy, STRETCH grips, TRIM fence/edge/no-hijack,
title-bar element). **Do not** edit code or `coding agent md/`. Note anything you'd
design differently for the owner.
