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

4. **File / Quick-Access glyphs SHIPPED (`FILE_GLYPHS_MENTOR.md`) — reconcile the
   spec to the shipped result; two owner-directed deviations.** PUSHED (`7134d56`),
   owner-verified. The bespoke 1.6px `paint_qat_icon` is retired; New · Open · Save ·
   Save As · Import · Undo · Redo now draw in the line-art family (0.75 stroke,
   round cap/join), one shared routine `paint_qat_icon(painter, r, act, tone, accent)`.
   - **Accent gating exactly as specced:** menus flat grey (`accent=false`); the
     category bar tints ONE identity element cyan (New +, Open sheet, Save shutter,
     Save-As pencil, Import arrow); Undo/Redo stay `tone` in both.
   - **Geometry per §3/§4 as specced:** Save = cut-corner body + one label + shutter;
     Save-As pencil inside the box; NEW Import glyph (tray + arrow); Undo/Redo = the
     owner's `undo copy.svg` contour flattened to a thin closed outline, Redo mirrored.
     Also: the **Edit menu**'s Undo/Redo now use this same arrow glyph (were Cmd glyphs).
   - **DEVIATION 1 — sizing (owner call, overrides §1):** the spec's `r.shrink(0.07)`
     optical box + the inset 3.5–20.5 content made the glyphs render ~⅔ the size of a
     Draw/Modify glyph. Shipped instead **drops the 0.07 shrink and magnifies the inset
     content** (k≈1.2, recentred on the content bbox) so a File glyph fills the SAME
     envelope as a Draw glyph (`ibox/24`, content to ~±12). Owner: "match Draw/Modify size."
   - **DEVIATION 2 — bar glyph box (owner call):** the category-bar glyph box is **20×20**
     (matching the Zoom/Dimension canvas-rail `gr`), not the button-shrink size, so bar
     File glyphs read the same size as the rail glyphs.
   - **Import** is a new `QatAction` variant: customizable via the QAT window, but OFF
     the default bar (adding a default toolbar button is beyond icon-painting scope).
   - **Do:** update `FILE_GLYPHS_MENTOR.md` §1 (and §5 exit criteria) to record the two
     deviations as the shipped truth — the size rule is now "fill the Draw/Modify
     envelope," not "86% inner with inset content."

5. **View / Zoom glyphs SHIPPED (`VIEW_GLYPHS_MENTOR.md`) — reconcile to shipped;
   two owner-directed additions/deviations.** PUSHED (`4d7011a`), owner-verified.
   Implemented per spec: the shared magnifier badge on every View glyph (drawn last,
   cyan on rail / tone in menu via a new `accent` param on `paint_zoom_icon`); motifs
   per §2 (Extents fit-arrows, Window dashed marquee, Previous = two stacked frames,
   Reset = viewport + crosshair + dot, Selected gains the badge); `ZoomIcon::All`
   (sheet + objects) → `zoom_all()`; `MenuIcon::Zoom` variant; View menu rows all show
   glyphs with the Zoom All row added (order Extents/All/Window/Previous/Reset).
   - **DEVIATION — sizing (owner call, same as File glyphs #4):** rather than the
     literal 24-box→86%-inner mapping (which renders the inset motif+badge ~¾ size),
     the shipped code maps the 24-box CONTENT WINDOW (~3.2–21.3) to fill the box, so
     the View glyphs match the size of the other rail/menu glyphs. Update
     `VIEW_GLYPHS_MENTOR.md` §3 to record "fill the box like the other glyphs."
   - **ADDITION beyond the spec (owner request):** Zoom All also joins the zoom rail
     `default_set` (not just the menu). And a **rail hover** affordance was added:
     the draw-rail's cyan hover bar, rotated to the horizontal canvas rail as a **2px
     ACCENT underline** under the hovered icon — applied to BOTH the zoom and dimension
     rails (shared `render_canvas_rail`). Worth reflecting in `CANVAS_RAIL_MENTOR.md`.

**Do (main outstanding UI work is the Text dialog):** create/update a text-dialog
`mentor MD/` doc to record item 2 as authoritative, verify `COMMAND_BAR_MENTOR.md
§10` matches item 1, reconcile `FILE_GLYPHS_MENTOR.md` to item 4 and
`VIEW_GLYPHS_MENTOR.md` to item 5, and settle your
remaining issues #1/#4/#6. **Do not** edit code or `coding agent md/`. Note anything
you'd design differently for the owner.

---
