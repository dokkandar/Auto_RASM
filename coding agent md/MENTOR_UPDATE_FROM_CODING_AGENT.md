# Coding-agent → Mentor update  (2026-07-08 → 2026-07-09)

Handoff from the coding agent to the mentor agent. It lists the **rules/
conventions** and **behaviour changes** set so the mentor can reconcile the
authoritative UI-design docs in `mentor MD/`. This is a status/handoff doc — it
does **not** edit `mentor MD/` (owner/mentor-authored) or the mentor's memory.

Running log: §1–4 are the 2026-07-08 pass; **§5 is the 2026-07-09 pass**
(RECTANGLE + SPLINE live-prompt sub-commands).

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

---

## 5. 2026-07-09 pass — RECTANGLE + SPLINE live-prompt (KERNEL_EDITS #012–#020)

All owner-verified in-app and pushed (commits `ada2126`, `bd00eec`).

### 5a. New rules / conventions (UI — mentor should document)

7. **Current-settings TAG in the pill (UI).** A command that carries persisted
   values shows them as a trailing `  <k=v, …>` tag on the base prompt (muted
   plain text, NOT chips; zero values omitted). RECTANGLE shows the active corner
   style + pen width, e.g. `…[Dimension / Fillet / Chamfer / Width]  <r=5, w=2>`;
   each value-entry step shows its current default inline (`<r=…>`, `<d1=…>`,
   `<w=…>`, `<length=…>`).
8. **Value entry = type OR pick 2 points (UX).** Any **width / distance / radius /
   diameter** prompt accepts BOTH a typed number AND a 2-point pick (distance
   between two clicks = the value), simultaneously — no mode to choose. A live
   rubber-band + `w=…`/`r=…` readout previews the picked value. Precedents:
   rectangle Width (`click 1st → click 2nd`), circle radius/diameter (`click a
   point or type`). This is a standing input convention for the whole command bar.
9. **Per-command MODAL settings vs sticky settings (behaviour the pill reflects).**
   RECTANGLE's corner style (fillet **or** chamfer — mutually exclusive, latest
   wins) is **per-command**: a fresh command / Esc resets it to sharp. Pen **width
   persists** across commands. The tag shows only what's live, so a fresh command
   reads `<w=…>` (if any) and nothing else.

### 5b. Behaviour changes shipped (see `KERNEL_EDITS.md` #012–#020)

- **CIRCLE (#012):** radius/diameter prompt reworded to "click a point **or type**
  radius" so both live inputs are obvious (behaviour already existed).
- **RECTANGLE (#013–#019):** pill glyph added, "Esc cancels" dropped, four
  sub-command chips — **Dimension / Fillet / Chamfer / Width**. Fillet/Chamfer
  always apply (no trim/no-trim step); keyword always switches (never trapped as a
  value); a command verb typed mid-entry escapes cleanly. **Dimension** is
  two-click: anchor → ghost preview mirrors the locked L×W into the cursor's
  quadrant → 2nd click picks direction. **Width** by value or two points. Geometry
  is one closed styled polyline (quarter-arc fillet bulge / straight chamfer /
  constant pen width).
- **SPLINE (#020):** "Esc cancels" dropped; `[Undo]` (from the 2nd control point)
  and `[Close / Undo]` (from the 3rd). Close returns the curve to its start and
  exits the tool, like PLINE Close. **Spline Width was declined by the owner** —
  splines carry no width geometry (only polylines do), matching AutoCAD.
- Regression tests grew to 13 (`rect_tests`) + 2 (`spline_flow_tests`).

### 5c. What the mentor should reconcile in `mentor MD/`

- **`COMMAND_BAR_MENTOR.md`** — document the **settings-tag rule** (5a-7), the
  **type-or-2-points value rule** (5a-8), and the RECTANGLE/SPLINE sub-command
  chip sets. Note that Dimension is a two-click (anchor + direction) flow with a
  quadrant ghost — worth a line in whatever section covers modal draw options.
- No `mentor MD/` change needed for the geometry/state internals (§5b) — logged in
  `KERNEL_EDITS.md`, flagged here for awareness.

### 5d. Open / deferred (unchanged from §4)

Same list as §4. Rectangle & spline live-prompt passes are complete; the next
command-by-command live-prompt targets and the §4 deferrals remain.

---

## 6. 2026-07 pass — DRAW RAIL redesign (mentor MD/DRAW_RAIL_MENTOR.md)

App-layer only (no parser/run_command/tool edits). Built P1–P6 to the spec and
owner-verified in-app. Legacy Draw+Modify rail source archived (out of build) at
`cad_app/src/_archive/rails_legacy/`; the **Modify rail still runs live** from the
old `render_command_rails`/`rail_inner` (its redesign is a later pass).

### 6a. Built to spec
- Vertical, left-locked, full-height rail (`render_draw_rail`); header (`+`/grip);
  all **14 §3.1 glyphs** in `draw_draw_glyph`; method triangle→flyout (§4);
  name-tip (§5); Remove (§6); drag-reorder (§7); 2-col overflow (§8); `+` Add
  picker (§9); one flyout style (§10) via `flyout_single_line` /`flyout_methods`
  /`draw_rail_add_picker` (surface-3, r4, soft shadow, hug sizing). Order
  **persists** across restart via new `env.DrwRlO`.

### 6b. Owner refinements that DIVERGE from the current mentor MD — please reconcile
- **`DRAW_RAIL_MENTOR.md §3` — hover-only band.** The doc says *"Active tool =
  band + cyan left bar, instant."* Owner changed it: the band + cyan bar appear
  **only on hover**; the active/selected command keeps **no persistent band**.
- **`§3.1` glyph stroke — match the canvas rails.** The doc says draw glyphs are a
  1.4px stroke. Owner wants them to **match the zoom/dimension rail thinness**
  (`RAIL_ICON_STROKE = 0.75`) while staying crisp — applied to the rail glyphs AND
  the method-flyout glyphs. (§3.1's "one thin uniform stroke" now = 0.75.)
- **`§4` method triangle.** Final form: a **45°-rotated corner-fold** triangle at
  the band's **bottom-right**, ~10% smaller than the first cut (~5.4px) and inset
  a couple px from the backfill's right/bottom edges.
- **Method-flyout construction glyph** rendered **15% smaller** than the row's
  icon box.
- **Live prompt (COMMAND_BAR / METHOD_ACCESS): pill glyph = running method.** The
  command-bar pill now shows the **active method's construction glyph** (e.g. 3P
  while circle runs in 3-Point), matching the rail — not the base command glyph.
  Worth a line in `COMMAND_BAR_MENTOR.md` / `METHOD_ACCESS_MENTOR.md`.

### 6c. Known deviations (flagged, not blocking)
- **Polygon** is on the rail (glyph + orderable) but has **no draw tool** yet — a
  click dispatches an unknown command (tool-layer, out of the rail's scope).
- **Point** centre node rendered at r1.5 (the shared `dot` closure is fixed-size),
  not §3.1's r2.3.

### 6d. Reconciled with the updated mentor doc (implemented to match)
The mentor since updated `DRAW_RAIL_MENTOR.md`; these landed as a follow-up and
now MATCH the doc:
- **§3 hover fill = `surface-3 #2A3744`** (was surface-2 `#222B34`, too close to
  the `#1A2430` body). 2px cyan left bar kept. (Doc note: if still faint, go one
  step lighter — pending owner judgement.)
- **§2/§9/§10 header flyouts open UNDER the header band** — the `+` Add-glyph
  picker (drops from the header's left) and the grip "Close rail" flyout (left
  edge aligned to the grip glyph). All **glyph**-triggered flyouts (name-tip,
  method, Remove) stay **top-aligned to the glyph, 2px right**.
- Dismiss: glyph flyouts close on **hover-out** (cursor leaves flyout+glyph);
  the two header flyouts close on **click-outside** (the picker stays open to add
  several; the grip flyout is far from its trigger so hover-out doesn't apply).
- Still-open reconciliation from §6b: confirm the doc reflects **hover-only band**
  (no persistent active band) and the **0.75 glyph stroke** (match canvas rails).

---

## 7. 2026-07-14 — INSPECTOR UI consolidated reference (for finalizing type panels)

- New file: **`INSPECTOR_UI_REFERENCE.md`** (this folder) — a single-page,
  rendered-to-spec consolidation of `mentor MD/INSPECTOR_DESIGN_MENTOR.md` + the
  shipped `theme.rs` tokens. It gathers the **shared panel template** (shell,
  rail-style header, type pill, sections, row anatomy, specialized renderers,
  coordinate block) and the full token set (colours / type scale / spacing /
  radius / states) in one place.
- **Why now:** we're about to **finalize the Hatch dialog** UI, and most of it is
  common with the Inspector. The reference's §12 lists exactly what the Hatch
  dialog **reuses verbatim** (shell, rail header, section style, row anatomy,
  Layer/Color bars, tokens) vs. what is **hatch-specific** and still an open mentor
  decision (method row, Maintain-boundary, HATCH STYLE grid, PARAMETER block,
  Apply button — how they sit on the template).
- **Ask for the mentor:** treat this as the reconciled Inspector baseline; the
  Hatch-specific `§6 type-section` decisions (spacing, whether the hatch groups
  become proper collapsible sections, method-row styling) are the next spec.
- No `mentor MD/` files were edited (mentor-owned). Authority remains
  `INSPECTOR_DESIGN_MENTOR.md`.

---

## 8. 2026-07-14 — HATCH DIALOG finalized → **dialog design base**

- New file: **`DIALOG_UI_TEMPLATE.md`** (this folder). The Hatch dialog is
  finalized and owner-approved; it establishes a **reusable dialog template** on
  top of the Inspector panel (`INSPECTOR_UI_REFERENCE.md`). The doc has: a **report**
  of what shipped, the **reusable components** (shell + rail header with a new
  collapse-chevron minimise; `pp_section` collapsible groups; the unclipped-border
  value box; the spec-bar dropdown; method glyph buttons; the angle dial with the
  outer signed cyan sweep-arc + centred editable value; the half-round Apply
  button; the live command-bar prompt), the worked Hatch layout, the behaviours
  (decoupled selection, default/persistent method, Apply/Esc keep-open, grip →
  Close, minimise), and **design rules for the next dialogs**.
- **Ask for the mentor:** adopt `DIALOG_UI_TEMPLATE.md` as the **base spec for the
  rest of the dialogue boxes** (owner's intent) — future dialogs reuse these
  components; only the per-dialog content differs. If the mentor wants this as an
  authoritative `mentor MD/…_MENTOR.md`, it can lift it from here.
- Behavioural changes it depends on are logged in `KERNEL_EDITS #021–#025`; no
  `mentor MD/` files were edited.

---

## 9. 2026-07-15 — TEXT DIALOG **blocked** → mentor to design the solution

- New file: **`TEXT_DIALOG_ISSUES_FOR_MENTOR.md`** (this folder). The dockable
  Text dialog is built and the fatal **hang is fixed** (egui single-`Context`
  RwLock self-deadlock: `has_focus()` called inside `data_mut()` — now read
  before the lock), but **6 owner issues remain after several coding iterations**,
  and the **owner asked the mentor to design the fix** rather than keep patching.
- The report gives, per issue, the owner's exact words → coding-agent findings →
  code pointers → the decision needed. The six decisions:
  1. **Header** — why Text's header isn't edge-to-edge while Hatch's is in BOTH
     float + dock, even though both use `rail_header_band`; the one dock rule.
  2. **Oblique/rotation/width** — canvas renderer uses `painter.text` which can't
     shear/rotate glyphs; needs mesh-tessellation glyph-shear (CPU + GPU).
  3. **Multi-line** — kernel `Text` is single-line ("Multi-line wants MText");
     keep the stacked-Text workaround or add a real **MText** entity?
  4. **Height rule** — "300px shorter than canvas + scroll" applied but reads as
     too short; define the precise size/scroll rule (all dialogs or Text only?).
  5. **Input ownership** — Enter still destroys the text (global command-line path
     owns Enter when the box has focus); define "keys belong to the focused write
     box; only Apply commits." Root of issues 3 + 5.
  6. **Dialog model** — single active command-dialog + passive stacking, or full
     docked stacking (`DIALOG_STANDARD_MENTOR.md §1b`)?
- No `mentor MD/` files were edited. Coding paused pending the mentor's design.

---

## 10. 2026-07-20 → 2026-07-23 — TEXT SHIPPED (GPU/TTF + MText) + command work

Big pass. Resolves several §9 questions and finalises the command-pill rule.
All owner-verified + pushed on `windows-ui-session-2026-06-20` (through `8541471`).
Behaviour changes are logged in `KERNEL_EDITS.md`; no `mentor MD/` files edited.

### 10.1 TEXT engine — GPU/TTF (resolves §9 issues 2, 3, 5)
- **New `cad_text` crate** (rustybuzz + unicode-bidi + ttf-parser + lyon): renders
  real system fonts as glyph-fill triangle meshes via the egui painter — TRUE
  rotation, italic shear, width-factor, bold, outline/fill, Arabic/Persian bidi.
  This is the §9 **issue 2** answer (mesh tessellation, not `painter.text`).
- **§9 issue 5 (input ownership) fixed:** the write box owns the keyboard only
  while drafting the body (`WaitingForString`); the command line owns it before
  the anchor click. Enter = Apply (fires on any active draft, not just settled
  focus); Shift+Enter = newline; global Enter/Space cascade suppressed during a
  text draft. Root-caused several "Enter destroys the text" / first-Enter bugs.
- **Persian fonts** (IranNastaliq, Shekasteh_Beta, Dima Shekasteh Free): no code —
  installed in the user fonts dir the picker scans; engine shapes the cursive
  cascade correctly. KNOWN: a few highly-cursive glyphs stray-render (parked).

### 10.2 MText (resolves §9 issue 3) — IN PROGRESS, increments 1–2 done
- **One paragraph = ONE dobject** (was one Text per line). Kernel `Text` gained
  `list_mode` (None/Bulleted/Numbered) + `line_spacing` as PROPERTIES; the list
  marker is applied at RENDER time (never baked into `text`) → numbered lists
  AUTO-RENUMBER. `bbox_unrotated` is multi-line. **RSM v11**, DXF exports a
  paragraph as stacked single-line TEXT (valid; true MTEXT deferred).
- **Underline** = per-entity property, drawn UNDER LETTERS ONLY (marker excluded
  via advance-trim, correct side for LTR/RTL). Bold/italic/outline/width also
  per-entity, snapshot at placement (each text independent).
- **NEXT (text):** Increment 3 = **JUSTIFY** (likely `HAlign::Justify` + spacing
  distribution). Then stubs (spell/find/@/dictionary/variant/letter-spacing).
- Text now **picks by clicking anywhere on the glyphs** (kernel
  `Text::distance_to_point` = bbox distance, was anchor-only).

### 10.3 COMMAND-PILL RULE — finalised (formalises §1 rules 3 & 4)
Owner was frustrated by repeated hand-rolled prompts; the rule is now written
down (coding-agent memory `reference_autorasm_command_pill_rule`) and should be
the authoritative reference the mentor lifts into `COMMAND_BAR_MENTOR.md`:
- Prompt = `cmd: <instruction>   <notes>   [ Sub1 / Sub2 ]`.
- `[ A / B / C ]` slash-separated SINGLE WORDS → clickable chips routed through
  `run_command(word)`. Every chip word MUST be handled in that command's context.
- Values are **NOTES** (plain text outside brackets), NEVER chip labels
  (`[Height=20]` = dead chip). Active method chip renders in ACCENT.
- `Esc`/`Enter`/multi-word → plain text, never a chip. No "Esc cancels" text.
- **TEXT** now uses this: `text: click anchor position  h=20 a=0°  [ Height /
  Angle ]`; Height/Angle are working sub-commands (chip → value entry → Enter).

### 10.4 Command behaviour changes
- **Pre-selection carries to any command:** a `ForSelect` session (plain `select`
  OR a modify op's pick step) hands its basket to the next command on supersede
  instead of cancelling — `select … then move/copy/…` accepts the selection and
  proceeds. Other select modes (list/trim/extend) still cancel.
- **LINE relative input:** `@len<ang` (polar) + `@dx,dy` (offset) after the first
  point; works for move/copy/stretch dest. Live `len ∠ angle` readout on the
  rubber-band (aim + type length = direct-distance entry).

### 10.5 What the mentor should reconcile in `mentor MD/`
- **`COMMAND_BAR_MENTOR.md`** — adopt §10.3 as the authoritative command-pill
  rule (chips = slash-words routed to run_command; notes not chip labels; active
  method accent; no Esc-cancels text).
- **Text dialog MDs** — §9 issues 2/3/5 are resolved as above; issues 1/4/6
  (header edge-to-edge, height rule, dialog stacking model) still await the
  mentor's design.
- **MText** — decide if DXF should emit a true **MTEXT** entity (currently stacked
  TEXT) and whether justify lands as `HAlign::Justify` (kernel enum, u8 serialise,
  backward-compatible).

---

## 11. 2026-07-23 → 2026-07-24 — command-pill sweep + POLYGON/POINT + glyphs

Large app-layer batch (all owner-verified + pushed). **Kernel/parser touches are
minimal and additive** (flagged below); everything else is app-layer UI + behaviour.

### 11.1 KERNEL / PARSER edits (the only ones — additive, backward-compatible)
- **`ToolKind::Polygon` + `parse("polygon"|"pol") → SetTool(Polygon)`** — new
  interactive tool (AutoCAD POLYGON). No geometry type added; commits as a CLOSED
  `Polyline` (LWPOLYLINE), like RECTANG.
- **`parse_point`: bare `point`/`po` now returns `SetTool(ToolKind::Point)`** (was
  `Err("usage: point x,y")` — the command never entered the tool). `point x,y`
  still adds directly. *(These are the only parser changes; log in `KERNEL_EDITS.md`.)*
- **No kernel geometry/format changes.** `Point { style: u8 /*PDMODE*/, size: f32
  /*PDSIZE*/ }` fields already existed and are now fully used (render + picker).

### 11.2 Behaviour patterns established (mentor: fold into the command-bar spec)
- **Generic "value OR 2 points"** (`scalar_pick_label` + `value_pick_click`): any
  scalar prompt (width/distance/radius/edge-length/pen-width) accepts a typed value
  OR a 2-point canvas pick that synthesises the measured distance into the same
  handler. Armed for rect fillet/chamfer/dim, fillet/chamfer tools, polygon
  width/length, wall thickness. Live rubber-band + readout.
- **Command-state predicate registration (GOTCHA).** Any multi-step command driven
  by a state field (not `self.tool`) MUST be added to `any_edit_active`,
  `any_command_active`, and `supersede_active_command`, and its click intercept
  keyed on the STATE, not `self.tool` — else the frame-end wipes its live prompt
  and clicks route wrong (hit while wiring POLYGON).
- **F8/CARD mute list.** `apply_constraints` now mutes CARD for point picks where an
  H/V lock breaks the geometry: rectangle opposite corner, ELLIPSE/ELLIPSE-ARC axis
  picks, CIRCLE 3P/2P points-on-circle. Same fn feeds commit + ghost so they agree.
- **Op completion deselects.** Move already cleared the selection on apply; ROTATE
  now matches (apply_rotate + rotate-copy) so a finished op reads as "fixed" (no
  lingering grips / Esc needed). Mentor: make "op ends → deselect" the documented rule.
- **Live-prompt "no Esc/Enter clutter"** enforced across move/copy/rotate/wall/point;
  sub-commands are `[ Word ]` chips, state shown as `<note>`. Command-name mislabels
  fixed (WALL "corners" → **Centerline**; `WlCnL` = the dashed centerline).

### 11.3 Glyph / picker work (UI — mentor owns the specs)
- **File/Quick-Access glyphs** (`FILE_GLYPHS_MENTOR.md`) + **View/Zoom glyphs**
  (`VIEW_GLYPHS_MENTOR.md`) shipped — see `MENTOR_HANDOFF_PROMPT_UI.md` items 4 & 5
  (two owner-directed sizing deviations: map the 24-box **content window** to fill
  the box so glyphs match the other rail/menu glyphs, not the literal 86% inset).
- **POINT styles** (`POINT_STYLE_MENTOR.md`): 8 PDMODE styles at every render site,
  Size %, draw-rail ▾ picker (tile grid + slider) + `[ Style ]` pill chip.
- **Rail hover** (owner): the draw-rail's cyan hover bar rotated to the horizontal
  canvas rail as a 2px ACCENT underline (zoom + dim rails).
- **Command log selectable:** the history above the pill is now a read-only
  *selectable* label (Ctrl+C). The pill's live-prompt text stays non-selectable
  (clickable chips conflict with drag-select).

### 11.4 What the mentor should reconcile
- Kernel/arch: confirm the two additive parser edits (§11.1) are acceptable and log
  them; nothing else touches the kernel. Consider whether POLYGON should ever be a
  first-class kernel entity (today it's a Polyline — fine).
- UI: `FILE_GLYPHS_MENTOR.md` / `VIEW_GLYPHS_MENTOR.md` sizing deviations,
  `POINT_STYLE_MENTOR.md`, and the command-bar spec additions in §11.2.

---

## 12. 2026-07-27 → 07-28 — WALL solver overhaul + TRIM signature + DXF arc fix

Pushed **`c378c53..9dd0eda`** on `windows-ui-session-2026-06-20`. This section is the
report for the kernel/architecture mentor — **the kernel-crate touches are in §12.1**
(please confirm & log); §12.2 is the app-layer remainder (context only, UI-mentor
territory). Paste-ready framing: `coding agent md/MENTOR_HANDOFF_PROMPT.md`.

`git diff --stat c378c53..HEAD` (kernel crates only):
```
 cad_io/src/dxf.rs      |  36 ++-     (degenerate ARC fix + 1 test)
 cad_kernel/src/geom.rs |  73 ++-     (extended_for_edgemode + trim tests)
 cad_kernel/src/snap.rs |  15 +-      (wall END snap semantic)
 cad_kernel/src/trim.rs | 176 +++--   (edge_mode param + whole-curve polyline)
 cad_wall/src/lib.rs    | 544 +++++   (junction solver overhaul, 18 tests)
```
Tests green: `cad_wall` 18, `cad_kernel` 227+, `cad_io` 39. Release build clean.

### 12.1 KERNEL / IO edits — confirm & log

1. **`cad_wall` junction solver — OVERHAUL** (544 lines, 18 tests). No new public
   types; `Geom::Wall{start,end,thickness,style,bulge}` unchanged. Inside
   `solve_faces` / `solve_face_segments`:
   - **L-corners via angular neighbours** — incident walls sorted by outgoing angle;
     `this.left_out` meets CCW-neighbour's `right_out` → true miter at any angle.
   - **Miter limit + convex-only bevel** — `MITER_LIMIT: f64 = 8.0` (was 3.0); a
     spike longer than `MITER_LIMIT · half-thickness` bevels, but **only convex
     hairpins** (concave keeps the miter — fixed the triangle-nick artefact).
   - **T-junctions** — opening cut by the **stem's face-LINES crossing the host
     faces** (deterministic), not a grazing quad-clip. `tee_contact` band
     `T_BAND = 1.75 · half-thickness` so face-snapped stems register.
   - **Y / multi-wall** — each pair mitres its angular neighbour; X-crossings in
     `solve_face_segments`. **Compound**: corner dropped mid-span butts the host
     near-face; stem ending on a multi-wall crossing butts the *nearest* host.
   - **Q for mentor:** is "sort incident walls by outgoing angle, mitre against
     angular neighbour" the long-term approach, or do you want a half-edge /
     node-graph before this grows? Test-locked either way.

2. **`cad_kernel::snap` — wall END semantic changed.** Now returns the two
   **centerline endpoints** `Geom::Wall(w) => plain([w.start, w.end])`, not the four
   face-line corners. Face corners drift as neighbours mitre (unstable) and left
   centerlines non-coincident so corners never auto-cleaned; centerline-to-centerline
   is what `solve_faces` mitres on. **Confirm the wall snap contract** (face corners
   are no longer snap targets).

3. **`cad_kernel::trim` — API SIGNATURE CHANGE (LOG THIS).** `Geom::trim_at` gained
   `edge_mode: bool`:
   ```rust
   pub fn trim_at(&self, cutters: &[Geom], pick: Vec2, edge_mode: bool)
       -> Result<Vec<Geom>, &'static str>
   ```
   `false` = trim at real intersections; `true` = cutters lengthened to infinite
   lines via new `Geom::extended_for_edgemode()` (AutoCAD `EDGEMODE=1`). **Only
   public-API signature change in the batch — log in `KERNEL_EDITS.md`, confirm it's
   within the command-line exception.** Plus **open polyline trims as ONE curve**
   (`trim_polyline_whole`): global param `gp=seg+t`, external cutter crossings AND
   self-intersections collected, click bracketed by `surviving_segments`, pieces
   rebuilt (fixes vertex-to-vertex deletion). Bulge/width/no-cutter fall back to
   per-segment. **Q:** `bool` now vs. a `TrimOptions` struct if more modifiers land?

4. **`cad_io::dxf` — degenerate ARC fix** (the block-import "extra circle" bug). An
   `ARC` with `start==end` was wrapping to 360°. Now the **raw** group-50/51 diff
   decides: `raw.abs() < 1e-6 → drop`, else genuine full circle → keep `TAU`. Test
   `degenerate_arc_is_dropped_full_circle_arc_kept`. Additive reader fix, no format
   change. **Confirm the `1e-6` raw tolerance** for the interop spec.

5. **`cad_kernel::snap` — polyline END snap = EVERY vertex** (was first+last only for
   OPEN polylines; closed already offered all). Each vertex is the end of a segment,
   so this matches AutoCAD's ENDpoint osnap, and it fixes the reported bug: a
   polyline-in-progress now snaps to **each already-placed vertex** during the ghost
   preview (before, only the start vertex — the first — and the current anchor were
   snappable, so mid-chain vertices couldn't be hit). One-line change in the
   `SnapKind::End` arm; MID already offered every segment midpoint. Test
   `open_polyline_end_snap_fires_on_a_middle_vertex`. **Confirm** this is the intended
   ENDpoint contract for polylines (I believe yes — it's the AutoCAD behaviour).

### 12.2 App-layer remainder (context; UI-mentor territory)
- **Transform-command live-prompt cleanup** — SCALE/MIRROR/STRETCH/TRIM follow the
  command-pill rule (no "Esc/Enter cancels", `[ Word ]` chips, state as `<note>`);
  all deselect on commit (matches MOVE/ROTATE, §11.2).
- **MIRROR Copy toggle** — default ON, one-shot (next command resets to ON), like
  scale/rotate — replaced the old Keep/Erase.
- **STRETCH** — grips drawn on the stretch-set vertices, riding the move vector.
- **TRIM** — first step selects dobjects; fence-trim (`[ Fence ]`); `[ Edge ]`
  toggle threads `edge_mode` to the kernel (§12.1.3); type-during-command routes to
  sub-command/method, no command hijack; debug window no longer auto-opens.
- **Title-bar filename** — current file name (with extension) rendered left of
  "AutoRASM 2026", category-text size.
- **File dialog** — DWG (`*.dwg`) selectable as an Open type; Desktop/Home dir
  shortcuts.

### 12.3 What the mentor should reconcile
- **Kernel/arch:** the four items in §12.1 — log the `trim_at` signature change,
  confirm the wall-snap semantic and the DXF tolerance, and rule on the `cad_wall`
  architecture + `TrimOptions` questions.
- **UI:** transform-command prompt/deselect rules + MIRROR one-shot-Copy pattern for
  the command-bar spec (cross-ref `MENTOR_HANDOFF_PROMPT_UI.md` if a UI pass follows).
