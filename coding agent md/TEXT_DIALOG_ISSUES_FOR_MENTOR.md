# TEXT DIALOG — open issues for the mentor (design solution requested)

**Status: BLOCKED — coding agent handing off to mentor.** The dockable Text
dialog is built and the fatal hang is fixed, but **6 owner-reported issues remain
unresolved after several coding iterations**, and the owner has asked the mentor
to design the solution rather than have the coding agent keep patching. This
report is factual: symptom (owner's words) → what the coding agent found/tried →
code pointers → the decision the mentor needs to make.

No code was changed while writing this. The app currently builds + runs; the
issues below are behavioural/visual, not crashes.

Related docs: `TEXT_DIALOG_DESIGN.md` (approved layout), `DIALOG_UI_TEMPLATE.md`
(shared dialog base, from Hatch), `INSPECTOR_UI_REFERENCE.md` (tokens),
`KERNEL_EDITS.md #026` (command-flow wiring). Mentor's own spec:
`mentor MD/DIALOG_STANDARD_MENTOR.md` (incl. §1b docked-panel stacking).

---

## What the Text dialog is

An Inspector-style **dockable** panel (`render_text_input_dialog`, `app.rs`
~10142; body `text_dialog_body` ~10214) that replaced the old floating "Enter
text" popup. Sections STYLE / PARAMETER / PARAGRAPH-TOOLS + a "Write here"
content box + Apply. It uses the shared dock (`cad_app/src/dock.rs`,
`crate::dock::HOST`) — the SAME shell the Hatch dialog uses.

Config today: `id:"text"`, `rail_header:true`, `collapsible:true`,
`dock_region:Right`, `alt_region:Left`, `size/float_w: 276`, `flush_body:true`,
`float_max_h_frac:0.9`. Hatch is identical except `size/float_w: 264`.

**FIXED (for reference):** an app-wide **hang** — `ui.data_mut(|d|
d.insert_temp(key, resp.has_focus()))` self-deadlocked egui's single `Context`
RwLock (write held while `has_focus()` took a read). Now reads `has_focus()`
before the lock. Text can be placed. (`app.rs` ~10298.)

---

## ISSUE 1 — Text header is NOT edge-to-edge; Hatch header IS (both float + dock)

- **Owner:** *"why hatch dialogue has edge to edge header both time in floating
  and docking"* — i.e. the **Text** header looks inset / shorter; the **Hatch**
  header spans edge-to-edge in BOTH states.
- **Coding agent found:** this is **unexplained**. Both dialogs render the header
  through the SAME code: `float_header` / `docked_header` → `rail_header_band`
  (`dock.rs` ~174, 306, 322), height `RAIL_HEADER_H = 30`, width
  `ui.available_width()`. The float frame (`dock.rs` ~448) and docked frame
  (~351) both use a 1px `stroke(border())`. The coding agent's earlier
  "it's just the floating border" explanation was **wrong** — the owner confirms
  Hatch floats WITH an edge-to-edge header, so the two genuinely differ somehow.
- **Candidate differences to investigate:** (a) Text adds a `ScrollArea` in its
  body (Issue 4) — does the scrollbar reserve width and shift/clip anything?
  (Header is painted *before* the body, so this shouldn't touch it — but verify.)
  (b) width 276 vs 264. (c) Text's body Frame `inner_margin {14,14,12,14}` vs
  Hatch's `{16,16,12,14}`. (d) render ORDER (both are drawn after the rails).
- **Decision for mentor:** what is the canonical header treatment (fill flush to
  the panel's outer edge over the 1px border, in BOTH float + dock), and the
  single rule the dock should enforce so every dialog matches Hatch.

## ISSUE 2 — Oblique has no visual effect

- **Owner:** *"oblique doesnt affect"*.
- **Coding agent found — root cause confirmed:** the canvas text renderer
  (`app.rs` ~33010, `Geom::Text` arm) draws with `painter.text(anchor, align,
  &t.text, font_id, color)`. `painter.text` **cannot shear or rotate glyphs** —
  it explicitly ignores `t.angle` too (`let _ = t.angle;` ~33044). Oblique is a
  `TextStyle.oblique` (radians) field; the dialog writes it to the style
  correctly, but nothing draws it. Kernel comment (`text.rs`) even says the
  renderer "ignores it and uses egui's bundled font."
- **What it needs:** real **glyph-shear rendering** — build a galley, tessellate
  to an `epaint::Mesh`, skew each vertex `x += (baseline_y − y)·tan(oblique)`,
  `painter.add(Shape::mesh(..))`. (Rotation `t.angle` wants the same mesh path.)
  This is a rendering feature, not a dialog tweak.
- **Decision for mentor:** confirm we implement glyph-shear (and rotation) in the
  CPU renderer now, and whether the GPU render path (`gpu.rs`) needs the parallel
  change. Also width_factor (horizontal scale) is in the same boat.

## ISSUE 3 — Multi-line is not possible

- **Owner:** *"multi line is not possible"*.
- **Two layers to this:**
  1. **UI layer:** the write box is `egui::TextEdit::multiline` (`app.rs` ~10287)
     and SHOULD accept Enter/Shift+Enter as newlines now (the coding agent
     removed its key interception). But per Issue 5 the owner still sees Enter
     destroy the text, so newlines never survive — the input-ownership bug
     (Issue 5) blocks this.
  2. **Kernel layer:** `cad_kernel::Text` is **single-line by design** — *"Newlines
     are NOT honoured in v1 … Multi-line wants MText"* (`text.rs` ~61). The
     current commit path splits the buffer on `\n` into **multiple stacked Text
     dobjects** (`commit_text_dialog`) as a workaround; there is no real MTEXT
     entity.
- **Decision for mentor:** do we (a) keep the "one Text per line, auto-stacked"
  workaround and just make the box accept newlines, or (b) introduce a real
  **MText** kernel entity (multi-line paragraph with line spacing — which also
  unblocks the stubbed "line spacing" field)? (b) is a kernel task.

## ISSUE 4 — Dialog height far too short (~40% shorter than canvas)

- **Owner:** *"the height of the text dialogue box is very short 40% shorter than
  canvas"*.
- **Coding agent's rule (per owner's earlier request "max height = 300px shorter
  than canvas, scroll beyond"):** `render_text_input_dialog` wraps the body in
  `ScrollArea::vertical().max_height(canvas_height − 300).auto_shrink([false,
  true])` (`app.rs` ~10166). For a ~700px canvas that caps the body at ~400px
  (≈ the "40% shorter" the owner now sees) — so the rule is being applied, but
  the RESULT is unsatisfactory.
- **Tension:** "300px shorter than canvas" and "too short" conflict — the owner
  likely wants the box to size to its CONTENT (and only scroll when content truly
  exceeds the cap), not sit pinned at a short cap. `auto_shrink([false,true])`
  should shrink to content; verify it isn't being forced tall/short by the dock
  float sizing.
- **Decision for mentor:** define the height rule precisely — min(content,
  canvas − 300)? a fixed sensible default with scroll only past canvas − 300?
  Does it apply to ALL dialogs (a `DIALOG_STANDARD` rule) or just Text?

## ISSUE 5 — Enter destroys the text; only Apply should commit

- **Owner:** *"enter remove the text from box and canvas. only should press the
  apply button to finish writing"*.
- **Coding agent state:** the dialog's OWN Enter/commit interception was removed;
  `commit_text_dialog` is now called ONLY by the Apply button (`app.rs` ~10322).
  Yet the owner still sees Enter wipe the text **from the box AND the canvas** —
  so a DIFFERENT handler is consuming Enter when the write box has focus.
- **Prime suspect:** the **global command-line input path** owns Enter. Relevant:
  the cmd-line text-body capture (`app.rs` ~3902, `WaitingForString`), the
  empty-Enter / repeat-last-command machinery, and the global key handling
  (~25714 for Esc; there is an analogous Enter route). When the multiline box has
  focus, egui may or may not consume Enter first; if it doesn't, the global path
  fires — and "removes from canvas" smells like an empty-Enter repeat/undo or the
  draft committing+clearing.
- **Decision for mentor:** define the **input-ownership rule** — while the Text
  dialog's write box has keyboard focus, Enter/Space/Shift+Enter belong to the
  BOX (newline / space), and NOTHING else (command line, repeat-last, draft
  commit) may act on them. Only the Apply button commits. This is the core
  interaction-model decision and underlies Issues 3 and 5 both.

## ISSUE 6 (context) — one dialog at a time vs. docked stacking

- The owner previously proposed **docked-panel stacking**
  (`mentor MD/DIALOG_STANDARD_MENTOR.md §1b`) so multiple dialogs can dock on one
  side, and questioned the coding agent's "close Hatch when Text opens" mutual
  exclusion. The coding agent's read: **at most one ACTIVE command dialog** (one
  that consumes canvas clicks — Hatch, Text) should run at a time to avoid input
  ambiguity, but PASSIVE panels (Inspector) can stack freely. Stacking is a
  worthwhile but separate dock.rs feature; it does not by itself fix Issues 1–5.
- **Decision for mentor:** confirm the model — (a) single active dialog + passive
  panels stack, or (b) full stacking with an explicit "active command" focus rule.

---

## Summary — decisions the mentor needs to make

1. **Header:** canonical edge-to-edge rule for every dialog (float + dock) — why
   Text ≠ Hatch, and the one dock fix.
2. **Oblique/rotation/width:** implement glyph-shear mesh rendering (CPU + GPU)?
3. **Multi-line:** stacked-Text workaround vs. a real **MText** kernel entity.
4. **Height:** the exact size/scroll rule, and whether it's global to all dialogs.
5. **Input ownership:** while the write box has focus, keys belong ONLY to it;
   Apply is the sole commit. (Root of Issues 3 + 5.)
6. **Dialog model:** single active dialog + passive stacking, or full stacking.

Code map for the mentor:
- Dialog: `app.rs` `render_text_input_dialog` ~10142, `text_dialog_body` ~10214,
  `commit_text_dialog`, `text_parameter_section` (oblique write).
- Text render: `app.rs` ~33010 (`painter.text`, ignores oblique + angle).
- Dock/header: `dock.rs` `rail_header_band` ~174, `float_header` ~322,
  `docked_header` ~306, float frame ~448, docked frame ~351.
- Kernel: `cad_kernel/src/text.rs` (`Text` single-line; `TextStyle.oblique`).
- Global input (Enter/Esc): `app.rs` ~3902 (text-body capture), ~25714 (Esc).
