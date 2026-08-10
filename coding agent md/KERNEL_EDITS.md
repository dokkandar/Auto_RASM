# KERNEL_EDITS — command-line / tool-state changes by the coding agent

> **Why this file exists.** The command engine layer — the parser
> (`cad_kernel::parser`), the `run_command` dispatch, and the per-command
> state machines (`self.tool`, `dim_draft`, `zoom_state`, the modify `*_state`
> fields, select sessions) — is normally **off-limits** to the coding agent;
> UI/app-layer work only. The owner granted a **standing exception for
> command-line work**: the agent MAY edit that layer *when the change is about
> the command line's behaviour*, on the condition that **every such edit is
> logged here** — what changed, why, where, the risk, and how it was verified.
>
> This is a change log, not a design doc. UI-design authority still lives in
> `mentor MD/` only. Read newest entry first.

---

## Entry 072 — `plot` / `print` command + Ctrl+P → Plot dialog

- **Date:** 2026-08-03
- **Area (command line):** `cad_kernel/src/parser.rs` — new `Command::Plot`
  variant + `name()` arm + parse mapping `"plot" | "print" → Ok(Command::Plot)`.
  `cad_app/src/app.rs` — `run_command` arm `Command::Plot => { open the Plot
  dialog }`; a global **Ctrl+P** binding (Ctrl+Shift+P stays the command
  palette) that calls `run_command("plot")`; an Esc/cancel-all reset of the new
  `plot_win_pick` state; a Window-area 2-point pick added to the canvas click
  chain (mirrors the DIST `WaitingForP1/P2` pattern). `cad_cli/src/main.rs` —
  `Command::Plot` added to the "editing op ignored" arm (keeps the CLI
  compiling; no interactive plot in the harness).
- **Also (additive, not command-line):** `cad_app` now depends on `cad_plot`
  (Section B); the Plot dialog builds a `PlotConfig` and calls
  `cad_plot::plot(&doc, table, &cfg)`. Read-only on the doc — no mutation, no
  undo. The output PDF path + `.pst` load reuse the shared file dialog via
  small target flags (`plot_pdf_browse`, `plotstyle_pst_io`).
- **Why command-line touch is in scope:** the WP (PRINT_PLOT §5 / Section C-1)
  directs adding the `plot` command + Ctrl+P to open the dialog; the mentor
  guardrail requires logging it here.
- **Risk:** low/additive. New Command variant exhaustively handled in cad_app
  and cad_cli. The click-chain branch only fires when `plot_win_pick != 0`
  (set solely by the parked Plot dialog) and is cleared on Esc.
- **Verification:** `cargo build --workspace` green; `plot`/Ctrl+P opens the
  dialog; OK writes a PDF and reports the path in history. Owner verifies the
  produced PDF in-app (C-1).
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 071 — `plotstyle` / `pst` command → Plot Style Table Editor

- **Date:** 2026-08-03
- **Area (command line):** `cad_kernel/src/parser.rs` — new `Command::PlotStyle`
  variant + `name()` arm + parse mapping `"plotstyle" | "pst" | "stylesmanager"
  → Ok(Command::PlotStyle)`. `cad_app/src/app.rs` — `run_command` match arm
  `Command::PlotStyle => { open the editor }` (opens the dockable editor;
  no geometry, no undo).
- **Also (additive, not command-line):** `cad_kernel::Document` gains a
  `plot_styles: PlotStyleTable` field (per-doc CTB table, RSM-persisted in A4);
  RSM reader already spreads `..Document::default()` so it defaults cleanly on
  old files. `cad_kernel/src/plotstyle.rs` expanded to the full 12-property CTB
  `PlotStyle` (serde-able) — see commit `feat(kernel): full plot style…`.
- **Why command-line touch is in scope:** the WP (`WP_PLOT_STYLE_EDITOR_PROMPT`
  A2) directs adding the `plotstyle` command to open the editor, and the mentor
  guardrail requires logging it here.
- **Risk:** low/additive. New Command variant is exhaustively handled in
  cad_app; `cad_cli`'s Command match is separately (pre-existing) non-exhaustive
  and already flagged for a standalone fix — this entry does not change that.
- **Verification:** `cargo test -p cad_kernel` green (254); `cargo build
  -p cad_app -p cad_io -p cad_plot` green. Owner verifies `plotstyle` opens the
  editor in-app (A2).
- **Status:** parser + kernel done; cad_app arm + editor land in A2.

## Entry 070 — Layer Manager rebuild (WIP, iterating on glyphs)

- **Date:** 2026-08-01
- **Area:** `cad_app/src/app.rs` (`render_layer_panel` fully replaced ~13818),
  new `cad_app/src/layer_glyphs.rs` (generated), `main.rs` (`mod layer_glyphs`),
  generator `coding agent md/svg2snip.py`.
- **Spec:** `mentor MD/LAYER_DIALOG_MENTOR.md`. App-layer only, no kernel edits.
- **Done:** all-inline wide table (~672px) on a custom `egui::Window`
  (title-bar off, `#34414B` header band + Close-×, no chevron/grip); borderless
  hover-only toolbar (New/Set-current/Delete = ink paper-stack + big bottom-right
  badge) + 240px search; sticky column header; rows with 21px owner glyphs, 24px
  gaps, 24px L/R margins, current cyan check in Status, white names, color
  swatch+code, linetype sample, lineweight bar+mm, every cell edits in place
  (swatch→ACI picker, linetype/lineweight→dropdowns, name→rename, toggle→flip).
- **Glyphs — KEY LEARNING:** egui's built-in path fill is a CONVEX FAN → mangles
  concave shapes (×, snowflake, bulb). SOLUTION: rasterise the owner SVGs with
  **resvg** (already a dep, logo-only before) into cached textures. Pipeline:
  `svg2snip.py` parses the SVGs, splits each into its two states by x-region,
  maps source colours → §4 tokens, emits token-coloured SVG snippets into
  `layer_glyphs.rs`; `ensure_layer_glyph_textures` rasterises each once via
  `raster_layer_glyph`; `blit_layer_glyph` aspect-fits them per cell. Toolbar
  recomposes stack + big badge from `layer status rev2.svg`. Check/close are
  white glyphs tinted (accent / muted→danger). Gotcha fixed: a stroke *path* must
  emit `<path stroke=…>`, NOT `<polyline points=…>` (broke the current-check).
- **Status:** IMPLEMENTED, LOCAL — mid-iteration with the owner on glyph
  size/badges/lock+plot legibility. NOT owner-verified. Resume next week: confirm
  the latest glyph pass, then finish + reconcile the spec doc.
- **Verification:** `cargo build/test -p cad_app` green (121 tests).

## Entry 069 — Hatch boundary hover-highlight

- **Date:** 2026-08-01
- **Area:** `cad_app/src/app.rs` — new `render_hatch_hover_highlight` (called next
  to `render_hatch_live_preview`), + `pulse_animation_active`.
- **Owner request:** in HATCH, while a boundary INPUT method is armed, the
  boundary under the cursor should be highlighted so the user sees what a click
  will designate.
- **Change:** while `hatch_select_armed` → highlight the dobject under the cursor
  (`nearest_entity_under`); while `hatch_pick_point_armed` → highlight the
  smallest enclosing closed region + its islands (`find_smallest_containing_
  closed_scoped` + `collect_islands_inside_scoped`). Pulsing ACCENT outline via
  `draw_dobject`. Added the two armed flags to `pulse_animation_active` so the
  cue animates smoothly (30 fps repaint).
- **Verification:** `cargo build --release -p cad_app` green; `cargo test -p
  cad_app` 121 pass. Owner to verify.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 068 — Hatch dialog stops clashing with other commands

- **Date:** 2026-07-31
- **Area:** `cad_app/src/app.rs` — the per-frame `any_edit_active` prompt keeper,
  and the in-hatch keyword intercept in `run_command_inner`.
- **Owner report:** with the Hatch box open, starting/reentering other commands
  clashes. Dump 1 showed the command prompt oscillating `hatch: …` ⇄ `(cleared →
  idle)` every frame (~2700 events). Dump 2 (after the first fix) showed typed
  `select` being hijacked into `hatch: select boundary` even though the hatch
  prompt was idle.
- **Fix 1 (flicker):** Hatch is a live-prompt dialog — `render_hatch_dialog`
  RE-SETS its prompt every frame while `hatch_running`. `any_edit_active` (which
  wipes the prompt when no recognized command is active) didn't list
  `hatch_running`, so the two fought → set/clear flicker that also stomped other
  commands' prompts. Added `|| self.hatch_running` to `any_edit_active`.
- **Fix 2 (keyword hijack):** the `select`/`pick`/`apply`/`undo` intercept was
  gated on `hatch_dialog_open` (box merely open), so a typed `select` was grabbed
  by hatch even when it was idle. Re-gated on `hatch_running` (hatch actively
  prompting, chips visible). The dialog's Select/Pick GLYPHS re-arm via
  `arm_hatch_method` directly, and the chips only render while running — so the
  hatch flow is intact, but typed commands with an idle box now run normally.
- **Fix 3 (Enter repeat-last with box open):** empty-Enter blocked repeat-last
  whenever `hatch_dialog_open`; the Enter-commit was gated the same way. Re-gated
  both on `hatch_running` — with the box open but idle, empty Enter now repeats
  the last command (while actively hatching, Enter still commits the boundary).
- **Fix 4 (couldn't deselect during hatch):** while the hatch Select method was
  armed, an empty-area click did nothing, so a pre-hatch normal selection stayed
  stuck highlighted (owner clicked empty 8× to no effect). Empty-area click now
  clears `selection`/`selected` (boundary clicks unaffected — they use
  `hatch_boundary`).
- **Verification:** `cargo build --release -p cad_app` green; `cargo test -p
  cad_app` 121 pass. Owner to verify.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 067 — ERASE live-prompt cleanup

- **Date:** 2026-07-31
- **Area:** `cad_app/src/app.rs` — the `Command::DeleteSelected` empty-basket
  prompt.
- **Owner request:** ERASE prompt should read `erase: select dobjects` (was
  `erase: select dobjects to delete, Enter to commit  [Esc=cancel]`) — drop the
  "to delete" / "Enter to commit" / "[Esc=cancel]" text.
- **Change:** `set_prompt("erase: select dobjects")`.
- **Enter-repeat:** owner also flagged "enter doesn't repeat the command". Traced
  the mechanism — `erase` IS recorded as `last_command` (run_command_inner, no
  exclusion) and the idle empty-Enter branch re-runs it, so Enter on the empty
  command line should repeat ERASE (and Enter during the select commits it). Left
  as-is pending a repro that shows the Enter press (the dump only showed the verb
  re-typed).
- **Verification:** `cargo build --release -p cad_app` green. Owner to verify.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 066 — DIVIDE / MEASURE in the Modify menu + a flyout panel

- **Date:** 2026-07-31
- **Area:** `cad_app/src/app.rs` — the Modify menubar dropdown (2 rows), the
  `Command::{Divide,Measure}` arms (now open the flyout), the curve-pick click
  handler, `apply_divide`/`apply_measure` (points now take the current color +
  layer), the typed-value shortcut, and a new `render_divmeasure_dialog` /
  `divmeasure_panel_body` / `close_divmeasure_dialog` on the DIALOG_STANDARD
  shell + its 5 dock hooks + `dock_order`. New fields `divmeasure_open`,
  `divmeasure_dock_state`, `divmeasure_is_measure`, `divmeasure_count`,
  `divmeasure_dist`.
- **Owner request:** add Divide + Measure to the Modify category bar, and a
  flyout for the command with: count/distance, point type + size, and point
  color / layer.
- **Change:**
  - **Modify menu** gets `Divide…` + `Measure…` rows (own group before Array),
    each `run_command`s the verb → opens the flyout.
  - **Flyout** (Inspector panel, dockable): Divide/Measure method glyphs, a
    `Pick curve ⌖` button (arms `ptdist_state`; the canvas click stores the
    curve, no longer prompts for a typed value), a value box (segments / segment
    length), the 8-tile PDMODE point-type grid + a size % box (writes
    `current_point_style`/`current_point_size`), and color + layer spec bars
    (`hatch_spec_bar` → `AciPickRequest::CurrentColor` / a layer popup). Apply
    (greyed until a curve is picked) runs `apply_divide`/`apply_measure` with the
    chosen style/color/layer, then closes. Typing a value still works as a
    shortcut (also closes the flyout).
- **Risk:** low–moderate. New dialog reusing the array/hatch shell + existing
  pickers; the placement math (`apply_*`) is unchanged apart from stamping
  color/layer onto the new points.
- **Follow-up (owner refinements):**
  - **Pre-selected dobject seeds the curve** — running divide/measure with a
    selection uses `selection.first()` as the curve (skip the pick); the flyout's
    Select glyph re-picks another (one at a time).
  - **Select-glyph toggle** replaces the "pick curve" button (hatch-style, accent
    while armed), with the **value box beside it** and no section label.
  - **Color + layer** compressed onto ONE line, two columns.
  - **Live ghost** — `divmeasure_positions` + a render block draw the would-be
    points with `paint_point_style` at the real `point_half_px` size, so value +
    style + size preview on the curve.
  - **Canvas click applies** when a curve is picked + the flyout is open.
  - Point size uses the same %-of-view repr as the point picker (visually
    matches). NOTE still-open: point size/style are runtime-only (no env
    var) → don't persist across app launches; owner flagged this — a PtSz/PtMode
    env var is the fix (deferred).
- **Verification:** `cargo build --release -p cad_app` green; `cargo test -p
  cad_app` 121 pass. Owner to verify in-app.
- **Follow-up 2 (owner refinements) — bigger flyout rework:**
  - Layout: **divider** after the method glyphs; **Select glyph (left) + value box
    (right)** as two aligned columns (value box = the layer box width); color +
    layer already one line; **removed the bottom hint**.
  - **point / block accordion** replaces the PARAMETER heading — two hoverable
    toggles (accent when active); `point` opens the PDMODE grid + size, `block`
    opens a block-name dropdown (`doc.blocks`). New field `divmeasure_use_block`.
  - **Block mode** places `Geom::BlockRef` instances at each mark; **Point mode**
    places styled `Point`s (both take the current color/layer).
  - **group** / **break** hoverable toggles (accent when on); `break` splits the
    curve at the marks via `Geom::split_at` (loop keep-tail), and its **remove
    marks** sub-toggle drops the marks so only the split curve remains. New
    fields `divmeasure_group/break/remove`.
  - **Measure arrange-on-path** (Left/Middle/Right glyphs) — `divmeasure_anchor`
    feeds `divmeasure_positions` (measure branch now anchors the run).
  - All commit paths (Apply / canvas click / typed value) route through one new
    `apply_divmeasure(obj_idx)`; the old single-purpose `apply_divide`/
    `apply_measure` were removed (superseded).
- **Verification:** green; `cargo test -p cad_app` 121 pass. Owner to verify.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 065 — DIVIDE / MEASURE commands (glyphs + wiring)

- **Date:** 2026-07-30
- **Area:** `cad_app/src/app.rs` — `GlyphKind::{Divide,Measure}` + their
  `draw_cmd_glyph` arms + `icon_for` + `MODIFY_CMDS`; new `PtDistribState`
  enum + field; `run_command_inner` intercept (start + value); the canvas
  object-pick; `apply_divide` / `apply_measure`; free helpers
  `point_at_arclen` / `geom_is_closed_loop`; `in_object_pick_phase`; resets.
- **Glyphs (POINT_STYLE_MENTOR §7, done first as design-only, now surfaced):**
  DIVIDE = object bar + end caps (tone) with 3 EQUAL marker dots (accent);
  MEASURE = object bar + end caps with 3 LEFT-STEPPED dots + a dimension cue
  under the first step. Markers = accent (cyan on rail / tone in menus); line +
  bars + cue always tone; 0.75 stroke; 24-box → ±12 envelope.
- **Commands:** `divide`/`div` and `measure`/`me` are **real parser verbs**
  (`cad_kernel::parser` `Command::Divide` / `Command::Measure` + `canonical_name`;
  handled in the app's `match parsed`). NOTE: the first attempt intercepted them
  before the parser like `array`, but that failed — a prompt-based command (vs a
  persistent dialog flag) needs the parser to recognise the verb or the
  command-line submit clears the prompt on the "unknown command" parse. Only the
  typed COUNT/DISTANCE value entry is still intercepted before the parser (a bare
  number would otherwise read as a coordinate). Flow: pick a curve → type a segment
  COUNT (divide) / segment LENGTH (measure) → POINT dobjects placed in the
  current point style along the curve by ARC LENGTH (reuses `sample_path_points`).
  Divide: open curve → n−1 interior marks, closed loop → n marks. Measure:
  stepped from the start end until the remainder is shorter than the step.
  Now in `MODIFY_CMDS` so the rail "+" / palette expose them with the glyphs.
- **Risk:** low. Additive command + arc-length placement reusing shipped
  sampling; no geometry mutated (only POINT dobjects appended, undoable).
- **Verification:** `cargo build --release -p cad_app` green; `cargo test -p
  cad_app` 121 pass. Owner to verify in-app: `divide` → pick a line/arc/pline →
  type N → N−1 evenly-spaced points; `measure` → pick → type length → stepped
  points; glyphs render on the rail/palette.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 064 — ARRAY dialog rebuilt on the DIALOG_STANDARD shell + POLAR method

- **Date:** 2026-07-30
- **Area:** `cad_app/src/app.rs` — the array dialog (was an inline `egui::Window`),
  now `render_array_dialog` + `array_panel_body` on the dock shell; new
  `generate_polar_array`; the array rail dispatch; the click handler (centre
  pick); `snap_phase_active`; the dock plumbing (dock_order / dock_cfg /
  dispatch_dock_body / close_dock_panel / dock_panel_open_docked). New state:
  `array_polar`, `array_dock_state`, `array_center`, `array_count`,
  `array_fill_deg`, `array_rotate_items`, `array_pick_center`. New glyphs
  `array_linear_glyph` / `array_polar_glyph`.
- **Owner request:** restyle the Array dialog to our design (Hatch as reference)
  and add a **Polar** method alongside Linear.
- **Change:**
  - The bare "Rectangular Array" window is replaced by an **Inspector panel** on
    the DIALOG_STANDARD shell (rail header, grip→Close, dockable L/R, 264 wide) —
    mirrors `render_hatch_dialog`. Two **method glyphs** at top (Linear grid /
    Polar ring), active = accent, exactly like Hatch's Select/Pick row.
  - **Linear** section = columns / rows / dx / dy in `hatch_num_box` value boxes.
  - **Polar** section = centre X/Y (+ "Pick centre ⌖" arms a snapped canvas
    click), item count, **fill angle** on the shared `hatch_angle_dial` (+ an
    editable °-box), and a "rotate items" checkbox. Count/total preview + Apply
    (greyed until a source is picked; Apply keeps the panel open).
  - `generate_polar_array` reuses `duplicate_dobjects` with `g.rotated(centre,
    k·step)`; full-circle uses step = fill/count, a partial fan uses
    fill/(count−1) (AutoCAD convention). "rotate items = off" revolves each
    copy's bbox-centre around the pole without spinning.
  - The rail's Linear/Polar sub-methods set `array_polar` then open the dialog.
- **Risk:** low–moderate. Self-contained dialog + a new generator; the existing
  rectangular `generate_array` and its budget guards are unchanged. The polar
  math reuses the shipped `Geom::rotated`.
- **Verification:** `cargo build --release -p cad_app` green; `cargo test -p
  cad_app` 121 pass. Owner to verify in-app: Array opens as the docked/floating
  inspector panel; Linear vs Polar glyphs switch the params; polar centre pick
  snaps; Apply generates the ring; "rotate items" on/off differ.
- **Follow-up (same day) — owner refinements:**
  1. **Typed `array` was "unknown command"** — it's a UI special, never a parser
     command; the rail's `run_command("array")` hit the parser too. Added an
     intercept in `run_command_inner` (before `parse`) so typing/rail/menu all
     open it.
  2. **Third method: PATH.** `array_polar: bool` → `array_method: ArrayMethod
     {Linear, Polar, Path}`. New `generate_path_array` + free `sample_path_points`
     (per-type curve sampler → dense polyline → arc-length distribution; align
     rotates each copy to the path tangent). New `array_path_glyph`; rail flyout
     gains "Path".
  3. **Centre pick shows the pickbox/crosshair** (`array_pick_center` added to
     `in_click_only_phase`); the path pick shows the pickbox (`array_pick_path`
     in `in_object_pick_phase`).
  4. **Live ghost preview** — while the panel is open with sources, the would-be
     copies (all three methods) ghost dashed and update on every param change
     (capped at 400 for speed); polar shows a centre ✛.
  5. **No centre coordinates** — the polar centre X/Y boxes are gone; centre is
     pick-only.
  6. **Group toggle** — "group the result" collects the sources + new copies into
     one `self.groups` entry after Apply.
- **Follow-up 2 (same day) — owner refinements:**
  - **Canvas click = APPLY** (was: deselected sources → felt like cancel + the
    ghost vanished). New `apply_array()` (shared by the Apply button + a canvas
    click) generates, optionally groups, optionally removes sources, then closes.
    A click while the dialog is open with sources committed the array.
  - **Path options:** `keep source (copy)` toggle (off → sources removed, only
    copies remain — shared with all methods), `measure (fixed distance)` vs
    divide spacing (`array_path_dist`), and a Left/Middle/Right **anchor** for
    measure mode. Shared helper `path_array_placements` drives generate + ghost.
  - **Count label fixed** — showed the whole-document total (confusing "8 total");
    now shows "N new · M item(s) in array".
  - **Removed** the "Apply keeps the panel open · grip → Close" hint (Apply now
    closes).
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 063 — Grip-drag no longer window-selects + BREAK select-first flow

- **Date:** 2026-07-30
- **Area:** `cad_app/src/app.rs` — the canvas gesture classifier + grip-drag
  arming + window-marquee preview; the `Command::Break` arm, `QueuedOp::Break`
  (new enum variant + handler), and the break-point click.
- **(1) Dragging a grip showed a window marquee.** Root cause: the grip DRAG
  path armed only when `!pending_release_swallow`, which is set on every press
  and stays set through a slow press→pause→drag — so the drag fell through to
  the window-selection intent, and the marquee preview (which never checked the
  grip state) drew regardless. Fix: compute `press_on_grip` from the stashed
  press world pos (is it within `GrpHvR` of a selected dobject's grip?). Then
  (a) `drag_intent_is_window &&= !press_on_grip`, (b) grip-drag arms when
  `(!pending_release_swallow || press_on_grip)`, (c) the marquee preview is
  suppressed when `press_on_grip || grip_drag.is_some()`. A drag that starts on
  a grip now reliably moves the grip; empty-space drags still window-select.
- **(2) BREAK required a pre-selection + had no live prompt.** Clicking the
  glyph on an empty basket only logged "empty basket — select first". Fixed to
  the universal selection model (like Move/Copy/Align): empty basket →
  `begin_selection(ForSelect)` + `queued_op = Break` + prompt "break: select
  dobjects"; on Enter the `QueuedOp::Break` handler enters
  `BreakState::WaitingForPoint` with "break (N): click cut point"; the cut-point
  click applies and clears the prompt. Snap already active (`break_state` is in
  `snap_phase_active`).
- **Risk:** low. (1) narrows the window-intent by one guard + adds a reliable
  arm condition; empty-space selection unchanged. (2) mirrors the established
  select-first pattern already used by five other commands.
- **Verification:** `cargo build --release -p cad_app` green (2m29s);
  `cargo test -p cad_app` 121 pass. Owner to verify in-app: drag a grip → it
  moves (no marquee); empty-space drag still window-selects; `break` on empty
  basket opens a select session with a live prompt, then the cut-point click.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 062 — Hot-grip editing: click a grip → red + rubber band → click to relocate

- **Date:** 2026-07-30
- **Area:** `cad_app/src/app.rs` — new field `hot_grip: Option<GripDrag>`, the
  canvas click_fired handler, the grip-render block, the Esc cascade, and a
  clear at the top of `run_command_inner`.
- **Owner request:** with a dobject selected (no command), CLICKING a grip should
  turn it RED (persisting), show a rubber band, and a SECOND click relocates it —
  instead of today's drag-only path (no persistent colour, no rubber band).
- **Change (AutoCAD hot-grip flow, added ALONGSIDE the existing drag path):**
  - **Arm:** in pointer-mode idle with `GrpEnb`, a plain click within `GrpHvR` of
    a selected dobject's grip sets `hot_grip = Some(GripDrag{idx, role, origin})`
    and consumes the click (no select). (Raw cursor used for the hit-test so
    snapping can't shift the pick.)
    - **Relocate:** the next click commits `with_grip_moved(role, click_world)`
    (osnap/CARD/grid honoured), snapshots for undo, clears `hot_grip`.
  - **Render:** the hot grip's anchor draws RED (`tc::DANGER`) and a red rubber
    band tracks the cursor; the moved-geometry ghost reuses the existing
    `with_grip_moved` preview (now driven by `active_grip = grip_drag OR
    hot_grip`). Hover-highlight suppressed while any grip edit is active.
  - **Cancel:** Esc clears `hot_grip`; a typed/chip command clears it too.
  - The one-gesture **drag** path is unchanged (still works).
- **Risk:** low–moderate. New state is pointer-mode-only and gated on `GrpEnb`;
  arming requires a click landing ON a grip; relocation reuses the same kernel
  `with_grip_moved` the drag path already commits. (The old click-grab warp bug
  was a plain click silently arming a stretch that a later stray click applied —
  avoided here: the red grip + rubber band make the mode explicit, and Esc / any
  command cancels it.)
- **Verification:** `cargo build --release -p cad_app` green (2m15s);
  `cargo test -p cad_app` 121 pass. Owner to verify in-app: select a dobject →
  click a grip (turns red, rubber band appears) → move → click to relocate; Esc
  cancels; drag still works.
- **Follow-up (same day):** owner reported osnap didn't work for the relocation
  click. Root cause: `snap_phase_active` (the gate that computes `snap_hit`)
  listed `grip_drag` but not `hot_grip`, so running osnap / overrides were dead
  during a hot-grip edit. Fix: add `|| self.hot_grip.is_some()`. Now the snap
  marker draws and `click_world` (relocation + ghost) snaps to END/MID/CEN/…
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 061 — JOIN live-prompt: drop Enter/Esc + select chips, add `[ Layer ]` toggle

- **Date:** 2026-07-30
- **Area:** `cad_app/src/app.rs` — `Command::Join` prompt, a new JOIN sub-command
  intercept in `run_command_inner`, the pill builder's select-mode branch,
  `accent_chips`, `apply_join`. New field `join_layer_current: bool`.
- **Owner request (JOIN prompt):**
  1. Remove the "Enter to apply" and "[Esc=cancel]" text (both still work).
  2. Remove the selection-method chips from the pill — but the selection
     methods themselves stay (drag window/crossing, typed w/c/f/last/…).
  3. Add a `[ Layer ]` sub-command that works like offset's Layer: ON → the
     merged dobject adopts the CURRENT layer's specs; OFF (default) → each
     source dobject's specs are preserved (the merged piece inherits the
     first-selected style, as before).
- **Change:**
  - Prompt is now just `join: select dobjects to merge`; the pill's `running`
    select-mode branch special-cases `token == "join"` to append `   [ Layer ]`
    instead of `select_choices_bracket()`. Other select-mode ops (move/copy/…)
    are unchanged.
  - `run_command_inner` intercepts the full word `layer` while
    `queued_op == Join && select_mode != Off` and toggles `join_layer_current`
    (echoed to history). Placed before the offset intercept + the main parser so
    it isn't taken as the LAYER command; only the full word (the chip), not `l`
    (which stays the `last` selection method).
  - `apply_join`: ON → `d.style = Style::on_layer(active)`; OFF → inherit the
    first-selected style. The chip lights accent when on (join branch of
    `accent_chips`). `join_layer_current` resets to false on each `join` start.
- **Risk:** low. Prompt/display + one gated intercept + a style branch in the
  merge loop; selection function and merge geometry untouched.
- **Verification:** `cargo build --release -p cad_app` green (2m37s);
  `cargo test -p cad_app` 121 pass. Owner to verify in-app: JOIN pill shows only
  `[ Layer ]` (no Enter/Esc, no method chips), drag/keyboard selection still
  works, Layer lit accent when on, ON → merged piece on current layer.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 060 — Toggle-accent generalized to ALL commands + SPLINE offset

- **Date:** 2026-07-30
- **Area:** `cad_app/src/app.rs` — the pill's `accent_chips` builder. Plus
  `cad_kernel/src/modify.rs` — `Geom::offset` Spline arm + new
  `offset_spline_samples`.
- **(1) Toggle accent = rule for EVERY command.** The `accent_chips` list (chips
  rendered in accent while their on/off state is ON) previously covered only
  Trim (fillet/chamfer) + Erase/Layer (offset). It now collects every live
  toggle: **Edge** (`env.EdgMod`, trim/extend), **Copy** (mirror/rotate/scale,
  each guarded by its own `*_copy` + active state), and **Through** (offset
  Through mode), alongside Trim/Erase/Layer. Only one command runs at a time so
  the labels can't collide. Exclusive "current method" chips (circle CR/3P/2P/TTR,
  hatch, fillet/chamfer Poly) keep going through `active_method` (same accent).
  Companion rules from #058 (pickbox-on-select, red rejection lines) already
  span all commands.
- **(2) SPLINE offset implemented.** Was `Err("… not implemented")`. The true
  parallel of a NURBS isn't a NURBS, so — mirroring the ellipse path —
  `offset_spline_samples` tessellates the curve (96–512 samples by span), shifts
  each sample along its finite-difference normal (sign from the first sample via
  `side`), and returns a smooth open **Polyline**. A refit back to a Spline is a
  future refinement. Kernel test `offset_spline_returns_a_parallel_polyline`
  checks every vertex sits ~dist from the source curve.
- **Risk:** low. (1) is display-only (accent colour). (2) is an additive kernel
  arm reusing the existing tessellate + normal-offset pattern; other Geom offsets
  untouched.
- **Verification:** `cargo build --release -p cad_app` green (2m25s);
  `cargo test -p cad_app` 121 pass; `cargo test -p cad_kernel` 243 pass (+1).
  Owner to verify in-app: Copy/Edge/Through chips light accent when on; offset a
  spline → a parallel curve appears on the clicked side.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 059 — OFFSET Layer toggle: adopt-current vs preserve-original + accent, multi-toggle chip accent

- **Date:** 2026-07-30
- **Area:** `cad_app/src/app.rs` — `offset_layer_src` renamed to
  `offset_layer_current` (semantics + default flipped), `apply_offset_single`
  layer logic, the `l`/`layer` toggle message, the pill accent setup, and
  `render_prompt_inline`'s last param `trim_on: Option<bool>` → `accent: &[&str]`
  (+ its two callers).
- **Owner request:** "when layer is ON the offset adopts specs of the CURRENT
  layer; when OFF preserve specs of the ORIGINAL dobject. Layer active = chip
  text accent."
- **Change:**
  1. **Semantics + default.** `offset_layer_current`: `true` (ON) = result adopts
     the CURRENT layer — `new_d.style = Style::on_layer(active)` (fresh style,
     everything ByLayer, so it takes the layer's colour/linetype/lineweight);
     `false` (OFF, **new default**) = preserve the original dobject's full style
     (the kernel already copies source style, so OFF is a no-op). NOTE this flips
     the old default, which put results on the CURRENT layer — offsets now
     preserve the source's specs unless Layer is toggled on.
  2. **Accent.** The `Layer` chip lights ACCENT when ON, like `Erase`/`Trim`.
     Because Erase and Layer can be on together, the single `active_method`
     couldn't carry both — so `render_prompt_inline`'s Trim-only `trim_on:
     Option<bool>` became a general `accent: &[&str]` (list of currently-ON
     toggle labels). The pill builds `accent_chips` = ["trim" if TrmMd] +
     ["erase"/"layer" if offset & on]. `active_method` still carries the single
     exclusive method (circle CR/3P/2P/TTR, hatch, fillet/chamfer poly).
- **Risk:** low–moderate. The chip-accent refactor is mechanical (2 callers). The
  default-behavior flip is intentional and owner-requested; the toggle + apply
  paths are otherwise unchanged.
- **Verification:** `cargo build --release -p cad_app` green (2m20s);
  `cargo test -p cad_app offset` pass. Owner to verify in-app: Layer chip lit
  accent when on; ON → result on current layer w/ its specs; OFF (default) →
  keeps original dobject's layer/colour/linetype; Erase + Layer both lit together.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 058 — Three cross-command rules: red rejections, offset combined-start, pickbox-on-select

- **Date:** 2026-07-30
- **Area:** `cad_app/src/app.rs` — the command-log painter (`dispatch`-side
  history block), new free fn `is_reject_line`, `refresh_offset_prompt`, the
  offset sub-command intercept + `Command::Offset` start + canvas click handler,
  the Esc/Enter cascades + `reset_*`, new method `in_object_pick_phase`, and the
  drafting-cursor overlay. New field `offset_dist_combined: bool`. Plus
  `cad_kernel/src/modify.rs` — self-crossing offset rejection (Entry 057 pairs).
- **(1) Rejection lines render RED (rule for ALL commands).** The command log
  was one uniformly-muted selectable block. It now builds a per-line
  `LayoutJob`: a line whose first non-space char is the shared `!` marker (any
  command's error, e.g. `! offset: edges cross …`) paints in `tc::DANGER`; other
  lines stay muted. Still one selectable block (drag-select + Ctrl+C intact).
- **(2) OFFSET combined first step.** On command start the distance pick is
  auto-armed (`offset_dist_combined = true`): the FIRST canvas click **hit-tests**
  — hits a dobject → offset it with the current distance; misses → begins the
  2-point distance measure. Typing a value still works. After the first
  interaction `combined` clears; mid-command the distance changes only via the
  explicit `[ Dist ]` chip (a PURE 2-point measure, `combined = false`, so its
  clicks never offset a dobject). Prompt at start: `select dobject, or 2 points
  to set distance`. Esc/Enter during the combined step exit offset (nothing to
  back out to); during an explicit pick they cancel only the pick.
- **(3) Pickbox on SELECT (rule for ALL commands).** New `in_object_pick_phase()`
  classifies the current step as select-an-object vs place-a-point (covers
  `select`, trim/extend target picks, fillet/chamfer, matchprops, lengthen,
  picking_source, blockdiff, and offset's source pick incl. combined start —
  but NOT offset side / explicit distance picks). The drafting-cursor overlay
  now draws the **pickbox alone** (following the raw cursor) in a select phase
  and the **pickbox + full crosshair** (at the snapped point) when placing a
  coordinate. `select` sessions aren't in `in_click_only_phase`, so the trigger
  is `in_click_only_phase || in_object_pick_phase()`.
- **Risk:** low–moderate. (1) is pure paint. (3) is pure paint keyed off a new
  read-only classifier. (2) reshapes offset's first-step input but is additive
  around the existing object/side flow; all offset reset paths clear the new
  field.
- **Verification:** `cargo build --release -p cad_app` green (2m42s, pre-existing
  warnings only); `cargo test -p cad_app` 121 pass / 3 ignored; kernel suite 242.
  Owner to verify in-app: red error text; offset start (pick object vs 2-point vs
  type; `[Dist]` mid-command); pickbox during any select phase, crosshair when
  placing points.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 057 — OFFSET live-prompt cleanup + distance-by-two-points pick

- **Date:** 2026-07-30
- **Area:** `cad_app/src/app.rs` — `refresh_offset_prompt`, the offset
  sub-command intercept in `run_command_inner`, the `Command::Offset` start
  arm, the offset canvas-click handler, the Esc + Enter cascades, `reset_*`,
  the pill builder's `active_method`, and a new offset-distance pick preview.
  New state: `enum OffsetDistPick { Off, WaitingP1, WaitingP2(Vec2) }` + field
  `offset_dist_pick`.
- **Owner request:** give OFFSET the fillet/chamfer treatment —
  1. Phase text `select object to offset` → **`select dobject`** (no "object").
  2. **Through / Erase / Layer** become clickable **chips**
     (`[ Dist / Through / Erase / Layer ]`); typed `t`/`e`/`l` still work.
  3. **Erase** is a toggle — its chip lights **ACCENT when ON** (via
     `active_method = Some("erase")`), mirroring the lit Trim chip. Through
     mode shows in the header badge (`<through>` vs `<d=…>`); Layer stays a
     plain cycle chip.
  4. Drop **`u=undo`** from the pill text (the typed `u` undo still works) and
     drop the advertised **`Esc`** (Esc always cancels globally).
  5. **Distance** has TWO input paths: type a value **or** click two points on
     the canvas (d = |P2−P1|). The `[ Dist ]` chip (word `dist`, also `d`/
     `distance`) with no inline value arms `OffsetDistPick::WaitingP1`; a typed
     number still sets it and disarms the pick. No verbose "type or pick" note
     in the pill — just `click first point` / `click second point`.
- **Behaviour details:**
  - New prompt: `offset <d=5>: select dobject   [ Dist / Through / Erase / Layer ]`.
  - Two-point pick intercepts the canvas click **before** object-picking; a
    live amber rubber-band P1→cursor with a `d=…` readout mirrors rectangle
    Width's picker. Coincident points leave the distance unchanged.
  - Esc / Enter while a pick is armed cancel **only the pick** (offset keeps
    running); a second Esc/Enter exits offset as before.
  - `offset_dist_pick` is reset on command start, full cancel, exit, and the
    global `reset_*`.
- **Risk:** low — additive sub-state; the object-pick and side/through flows,
  the in-command `u` undo, and the ghost preview are untouched. The typed
  distance path is unchanged apart from also disarming the pick.
- **Verification:** `cargo build --release -p cad_app` green (2m31s, 9 pre-
  existing warnings). Owner to verify in-app: chips clickable, Erase lights
  accent when on, `[Dist]` → type or two-point both set the distance with the
  live readout, `select dobject` wording.
- **Status:** implemented, local — awaiting owner in-app verification.

## Entry 056 — CHAMFER mirrors the FILLET rules (prompt, always-loop, dobject, line-decides-corner)

- **Date:** 2026-07-29
- **Area:** `cad_app/src/app.rs` — `refresh_chamfer_prompt`, `chamfer_dist_too_big`,
  the chamfer sub-command intercept + two-step distance entry in `run_command`,
  the chamfer completion loop (canvas click handler), the empty-Enter/Space
  cascade, the `Command::Chamfer` start arm, and a new chamfer ghost preview.
  Plus `cad_kernel/src/fillet.rs` — `chamfer_geoms` corner selection.
- **Change (mirror of Entry #055 for chamfer):**
  1. **Minimal pill.** `chamfer <d=2>: click first dobject   [ Dist / Trim / Poly ]`
     (or `<d=2,3>` when d1≠d2, and `pick pline` in poly mode). No trim/multi/poly
     STATUS. Distances echoed to history on start/change; "distance too large"
     messages go to HISTORY, not the pill.
  2. **Always loops** — ends only on Enter / Space / Esc (the `m`/`multiple`
     sub-command is a no-op guard; `chamfer_multiple` gate removed from both
     completion sites).
  3. **Chips:** `Dist` / `Trim` / `Poly` (added `dist` + `poly` words). A bare
     NUMBER at the main prompt sets both distances directly. Distance-entry
     prompts trimmed to `chamfer: type first/second distance <d>` (dropped the
     "(Enter=…)/[Esc=cancel]/two-points" text).
  4. **dobject** wording ("Click second dobject").
  5. **LINE pick decides the corner** (kernel): `chamfer_geoms` now picks the
     corner nearest the SEGMENT's pick via the new shared `corner_ref` helper (a
     line spans both corners, so its pick is the reliable side signal) — same
     principle as fillet's segment-weighted `solve_fillet`. NOTE: chamfer's
     `walk_from_corner` does NOT extend an arc, so a line-pick corner that lands
     OFF the arc's extent still can't be chamfered (pre-existing trait; fillet
     extends, chamfer doesn't).
  6. **Live ghost preview** — `ChamferState::WaitingForSecond` previews the
     chamfer bridge line + trimmed/extended objects (and the same-polyline corner
     via `chamfer_polyline_corner`), mirroring the fillet preview.
- **Risk:** low–moderate, mostly app-layer; the one kernel touch (`corner_ref`)
  is additive and covered by a new test. `cargo test -p cad_kernel` green (237).
- **Verification:** release build clean (2m27s). Owner to verify in-app.
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 055 — FILLET live-prompt cleanup: always-loop, minimal pill, dobject wording

- **Date:** 2026-07-29
- **Area:** `cad_app/src/app.rs` — `refresh_fillet_prompt`, the fillet sub-command
  intercept in `run_command`, the fillet completion loop (canvas click handler),
  the empty-Enter/Space cascade, and the `Command::Fillet` start arm.
- **Problem (owner spec):** the fillet pill was cluttered —
  `fillet (r=0.5, trim, multi, POLY): click FIRST object (or two segments of a
  polyline)  [t=trim, m=multi, p=poly, r=radius, Esc]` — showing trim/multi/poly
  STATUS, a "multiple" mode that shouldn't exist (fillet should just keep
  running), coordinate-pick verbiage, and the word "object" (AutoRASM has only
  **dobjects**).
- **Fix:**
  1. **Always loops.** Completing a fillet (corner, line-pair, or Poly) always
     re-arms `WaitingForFirst(r)` — the `fillet_multiple` gate is gone. The user
     ends the command with **Enter / Space / Esc** (Esc already cancelled;
     Enter/Space at the main prompt now END instead of re-issuing). The `m` /
     `multiple` sub-command is a harmless no-op (kept only so `m` can't fall
     through and start MOVE/MIRROR mid-fillet).
  2. **Minimal pill.** New prompt: `fillet: click first dobject   [ Radius /
     Trim / Poly ]` (and `click second dobject` / `pick a polyline to round ALL
     its corners`). No trim/multi/poly status. Radius/Trim/Poly are the only
     chips; current radius is echoed to history on start + on change (pill no
     longer carries `r=`).
  3. **Sub-command chips.** `Poly` chip added (`Some("poly")` now matches
     alongside `polyline`); `Radius`/`Trim` already matched. Clicking a chip
     routes through the existing `run_command` intercept (case-insensitive).
  4. **dobject wording.** "click FIRST object" → "click first dobject", "Click
     SECOND object" → "Click second dobject", per the standing dobject-terminology
     rule (now explicitly covering command-line text).
  5. **Trim default** is already `TrmMd = true` (settings.rs) — matches the
     owner's "default trim = 1"; no change needed.
- **Scope:** FILLET only. CHAMFER still has its own `chamfer_multiple` single/
  multiple mode + status pill (unchanged) — mirror later if the owner wants
  parity.
- **Risk:** low, app-layer command-line only. No geometry/kernel change; the
  fillet apply paths (`apply_fillet*`) are untouched. Enter/Space end-of-command
  reuses the existing empty-cmd cascade; there's no double-handling (the cmd-box
  Enter only fires on non-empty text).
- **Verification:** `cargo build --release -p cad_app` green (2m19s, warnings
  only). Owner to verify in-app: run `fillet` → pill reads "fillet: click first
  dobject  [ Radius / Trim / Poly ]"; pick two dobjects → corner rounds and it
  immediately asks for the next; keeps going corner after corner; Enter, Space,
  OR Esc ends it; `[ Radius ]`, `[ Trim ]`, `[ Poly ]` chips work; no
  "object"/"multi"/"trim status" text in the pill.
- **Status:** implemented, local — awaiting owner in-app verification.

### Revision (same day) — owner test feedback on the fillet pill

After the first cut the owner tested and asked for:
- **Radius shown in the pill.** Prompt is now `fillet <r=10.3669>: click first
  dobject   [ Radius / Trim / Poly ]`. New `Self::fmt_r` gives a compact number
  (≤4 decimals, trailing zeros trimmed) so a pick-distance radius like
  `10.366879810378665` reads `10.3669`.
- **"Radius too large/smaller" messages go ABOVE the pill, not inside it.** The
  full reason was already `history.push`ed at every call site; `fillet_radius_too_big`
  no longer copies it into the pill — the pill just reads `fillet: type a smaller
  radius <r>`. (Fixes the giant one-line message filling the command pill.)
- **Radius accepts directly.** A bare NUMBER typed at the main fillet prompt now
  sets the radius immediately (new guard arm in the sub-command intercept) — no
  need to click Radius / type `r` first. Applies on the single Enter that submits
  the number.
- **Cleaner radius-entry prompt.** Dropped `(Enter = keep)` and `[Esc=cancel]`
  (and the "or click two points" clause) → just `fillet: type radius <r>`. The
  keep-on-empty-Enter and Esc-cancel behaviours are unchanged, just not spelled
  out.
- **Poly phase text** shortened to `pick pline` (was "pick a polyline to round
  ALL its corners").

---

## Entry 054 — EXTEND gains TRIM's target-phase sub-commands (Fence / Edge / Window / Crossing)

- **Date:** 2026-07-29
- **Area:** `cad_app/src/app.rs` — `run_command` (trim/extend edge-mode toggle +
  target-phase sub-command intercept), `finalise_selection` (ForBoundaryEdges),
  the canvas input handler (fence-drag, drag-box, two-click fence, extend
  target-click guard), and the drag-box preview. New helpers `extend_target_prompt`,
  `apply_extend_fence`, `apply_extend_window`. Also drops the stale "or Fence"
  text from `trim_target_prompt`.
- **Problem (owner-requested):** TRIM's target phase had Fence + a Window/Crossing
  drag-box + an `[ Edge ]` toggle + a live `[ Fence / Edge ]` chip row; EXTEND's
  target phase had none of it (click-a-target-end only) and showed no command-line
  prompt at all once boundaries were chosen.
- **Fix — EXTEND target phase now mirrors TRIM exactly:**
  1. **Prompt.** New `extend_target_prompt()` → `"extend: select dobjects to
     extend   <edge …>   [ Fence / Edge ]"`, set from `finalise_selection` on both
     the explicit-boundary and empty-Enter-all paths (was silent).
  2. **`f` / `fence` sub-command** (typed or the `[ Fence ]` chip): the existing
     `in_trim_target || in_ext_target` intercept now arms the fence for extend too
     (was `if in_trim_target` only); prompt reads "extend: fence — click first
     point". The mid-command swallow message reads "still extending…" in extend.
  3. **`e` / `edge` toggle** already flipped `EdgMod` for either state; it now also
     refreshes the **extend** prompt (was trim-only).
  4. **Fence execution** (two-click AND press-drag): both dispatch sites route to
     the new `apply_extend_fence` when `extend_state` is a target phase, extending
     every object the fence crosses (grows the end nearest the crossing). Mirrors
     `apply_trim_fence`, minus the cutter-index bookkeeping — extend mutates in
     place, so boundary indices never shift.
  5. **Window/Crossing drag-box:** the target-phase drag-box handler + its live
     blue/green preview now fire for `extend_state` too, calling new
     `apply_extend_window` (= `apply_extend_fence` over the 4 box edges).
  6. **Fence-click routing:** the extend target-click branch is now guarded by
     `!self.fence_armed` (as trim already was) so a click with the fence armed
     falls through to the fence handler instead of extending a single target.
- **Behaviour parity note:** `apply_trim_fence`/`apply_trim_window` were unchanged;
  the fence-drag path (previously always `add_fence_selection`) now correctly
  routes to trim/extend fence inside those target phases — a latent no-op fix for
  trim, and the intended behaviour for extend.
- **Risk:** low–moderate, app-layer only. No kernel/geometry change; reuses the
  verified `apply_extend_pick` and the same `fence_armed`/`press_pos` gesture
  plumbing trim already ships. The one broadened outer `if` (drag-box) now enters
  for any qualifying drag but no-ops unless trim/extend is active, so the normal
  window-select handler below is unaffected (`trim_window_consumed_click` stays
  false).
- **Verification:** `cargo build --release -p cad_app` green (2m30s, warnings
  only). Owner to verify in-app: run `extend`, pick boundaries (or Enter=all) →
  pill shows "select dobjects to extend  [ Fence / Edge ]"; click a target end
  extends; `[ Fence ]` then two clicks / a drag extends every crossed object; a
  drag-box (L→R blue window / R→L green crossing) extends everything it crosses;
  `[ Edge ]` toggles implied-boundary extension and the pill reflects it.
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 053 — a main Undo reverts the WHOLE previous command in one step

- **Date:** 2026-07-28. **Area:** `cad_app/src/app.rs` — undo-stack grouping
  (`do_undo`, `run_command` command-start, new `finalize_cmd_undo_group`).
  Owner-reported.
- **Bug:** commands that snapshot per result (TRIM/EXTEND/OFFSET/FILLET/CHAMFER
  and any multi-pick run) pushed one undo snapshot per pick. After the command
  ended, a MAIN `undo` popped them one at a time — so undoing a 5-cut TRIM took
  five Undos. Owner: a main Undo should revert the *whole* previous command in
  one shot (step-by-step is only for the in-command "U" sub-command).
- **Fix.** New `finalize_cmd_undo_group()` truncates the undo stack back to the
  command's `cmd_undo_base + 1` — keeping the single pre-command snapshot and
  dropping the intermediate per-result ones, so the command becomes one undo
  entry. Called (a) in `run_command` when a fresh top-level command begins
  (collapse the PREVIOUS command), and (b) at the top of `do_undo` **guarded by
  `!any_command_active()`** (collapse the most-recent command right before a
  main undo). The guard preserves in-command "U": `command_internal_undo` calls
  `do_undo` with the command still active, so the collapse is skipped and
  stepping stays result-by-result. Also fixes the keyboard `Command::Undo` path
  since the collapse lives inside `do_undo`.
- **Risk.** Low. Truncation clamps to `undo_stack.len()` (safe if the
  UNDO_STACK_CAP front-eviction shifted indices). Redo is unaffected — the
  collapsed result is stashed on the redo stack by the subsequent pop.
- **Verified.** `cargo test -p cad_app draw_undo` (4 pass — default apps have no
  `cmd_undo_base`, so `finalize` is a no-op and per-object undo is unchanged);
  release build clean; owner to verify TRIM multi-cut → one Undo in the GUI.

---

## Entry 052 — command line must not run while a modal file dialog is open

- **Date:** 2026-07-21. **Area:** `cad_app/src/app.rs` — command-line pill
  submit + focus, and the global Enter/Space cascade. Owner-reported.
- **Bug:** with the Save As / Open dialog up, typing a filename like `text`
  ran the TEXT command. The command-line `TextEdit` **re-requests focus every
  frame** when nothing else is focused, so it stole focus from the dialog's
  filename field; the typed word landed in `self.cmd` and Enter ran it.
- **Fix.** (a) Command-line submit is gated `&& self.file_dialog.is_none()` so
  Enter/Space can't dispatch while the dialog is up. (b) `file_dialog.is_some()`
  added to `modal_textedit_active` so the pill stops stealing focus back from
  the filename field (same mechanism already used for `layer_rename`). (c) The
  global Enter/Space cascade trigger also gated `&& self.file_dialog.is_none()`
  (alongside the existing font-popup gate).
- **Risk:** low; purely narrows when the command line acts. `--release` green.
- **Status:** local; owner to verify (name a file `text`/`line` in Save As →
  no command runs).

---

## Entry 051 — Fence/Window/Cross selection methods + select-step pill + Enter-repeat fix

- **Date:** 2026-07-20. **Area:** `cad_kernel/src/parser.rs` (tokens/enum) +
  `cad_app/src/app.rs` (select handlers, click/drag pipeline, pill display,
  `run_command` last-command). Owner-verified live ("all looks good").
- **Selection methods as sub-commands** (work for EVERY command that opens a
  select step — select + copy/move/rotate/scale/mirror/stretch/align/…):
  - **Window** and **Cross(sing)** already existed as typed commands
    (`armed_window_inside = Some(true/false)` forces the mode over drag
    direction); now surfaced as pill chips. Added `cross` as an alias of
    `crossing` (the chip label lowercases to `cross`).
  - **Fence — NEW.** `Command::SelectFence`, token `fence` only (NO `f` alias —
    `f` is Fillet, a main command; the chip sends the full word, gated to a live
    session so it never collides). Two clicks (or one drag) define a line;
    `add_fence_selection` adds every dobject the segment crosses. Exact crossing
    via kernel `intersect()` for line/arc/circle/ellipse/ellipsearc/polyline
    (avoids the long-diagonal bbox false-positive); `seg_crosses_bbox` on the
    resolved bbox for point/text/dim/spline/hatch/block/wall. Spatial-index cull
    by the segment bbox. New state `fence_armed` + `fence_first`; reset in
    `begin_selection`/`cancel_selection`/Esc. Amber dashed **rubber-band**
    preview from the first point to the cursor.
  - The pill row is now `[ Window / Cross / Fence / All / Before / None / Remove
    / AddMode ]`.
  - **Supersede exemption extended** (KERNEL_EDITS #049) to include
    `SelectWindow | SelectCrossing | SelectFence | SelectLast`, so clicking a
    method chip during a `move`/`copy`/… select step mutates the live selection
    instead of cancelling the op + queued state.
- **Select-step now shows IN the pill** (`select_method_step`): while a method
  is armed the pill shows the live step — `window/crossing: click FIRST |
  OPPOSITE corner`, `fence: click FIRST | SECOND point` — in place of the
  generic "select dobjects" (was only in the history above). Display-only.
- **Enter-repeat fix (owner-reported).** `run_command` set `last_command` on
  ANY successful parse, so a method/sub-command chip clicked mid-select became
  the Enter-repeat target (idle Enter ran `SelectWindow`/… instead of the real
  command). Now the nine select sub-commands (`all/before/none/remove/addmode/
  window/cross/fence/last`) are EXCLUDED from `last_command`; the comment there
  always intended this ("never a sub-command") — the guard was just missing.
- **Prompt de-clutter.** Removed the trailing "Enter to continue" / "[Esc=cancel]"
  (and stretch's "Enter when done") from the select-step prompts of copy / move
  / rotate / scale / mirror / stretch / align — the pill now reads e.g.
  `move: select dobjects` (+ the sub-command row).
- **NOT in this entry (render-only, no command-line state):** selection
  highlight changed from a white dashed overlay to a pulsing **grey** dobject
  (kept the blink), and the pulse slowed 1.4 Hz→0.5 Hz at ~30 fps. See
  PROJECT_REVIEW.
- **Risk:** low. Methods reuse the proven window add/remove + O(1) dedup path;
  fence is additive; the `last_command` guard only narrows what gets recorded.
  `cargo build --release` green. Local commit; not pushed at write time.

---

## Entry 050 — stale command pill on supersede + Select/pointer glyph reflects in command bar

- **Date:** 2026-07-20. **Area:** `cad_app/src/app.rs` — `supersede_active_command`
  (prompt ownership), `Command::Copy`/`Command::Mirror` handlers, and
  `dispatch_base` (the `pointer` rail glyph). Owner-reported, from a live dump.
- **Bug 1 (stale pill).** Run `stretch` (sets `current_prompt = "stretch:
  crossing window …"`), then start `mirror` from a glyph. Mirror ran correctly
  (`queued_op Stretch → Mirror`), **but the pill kept showing STRETCH**.
  - **Root cause.** `supersede_active_command` reset every command-mode field
    but **never cleared `current_prompt`**. Copy/Mirror announced their select
    step with `history.push` (not `set_prompt`), so nothing overwrote the old
    prompt — the pill derives its chip NAME from the prompt's leading token, so
    it kept painting the superseded command.
  - **Fix.** (a) `supersede_active_command` now calls `self.clear_prompt()` at
    the end — reached only **past** the `if !active { return; }` guard, i.e.
    only when a genuinely running command is being abandoned (idle/bare
    pickfirst early-returns and is untouched). (b) Copy and Mirror now use
    `set_prompt("copy|mirror: select dobjects, Enter to continue [Esc=cancel]")`
    instead of `history.push`, matching Move/Rotate/Scale — so the pill reads
    COPY/MIRROR and carries the #049 select sub-command row.
- **Bug 2 (Select/pointer glyph invisible).** The rail's Select glyph (label
  "Select", action key `pointer`) ran `dispatch_base("pointer")` → `self.tool =
  Tool::None` — plain idle. It began **no** select session, so it showed
  nothing in the command bar and offered no sub-command row.
  - **Fix.** `"pointer" => self.run_command("select")` — starts the same select
    session as typing `select` (supersede in `execute` already dropped any draw
    tool first). Now the glyph reflects in the pill with `[ All / Before / None
    / Remove / AddMode ]`; the finalised basket persists as a pickfirst
    selection for the next command. Note: like typed `select`, this starts a
    FRESH basket (`begin_selection` clears `selection`).
- **Preserved.** Idle Enter-repeat (prompt cleared → not "running" at idle),
  Shift/Alt click add/remove, and the #049 select-sub-command exemption are all
  untouched.
- **Risk:** low. Prompt-clear only fires when superseding an active command;
  the supersede unit tests (`mod supersede_tests`) assert command-mode fields,
  not `current_prompt`, and the bare-pickfirst test early-returns before the
  clear. `cargo build --release` green. Owner to verify: stretch→mirror shows
  MIRROR; Select glyph shows the choices row; idle Enter still repeats.
- **Status:** implemented, local — awaiting owner in-app verification. Not pushed.

---

## Entry 049 — SELECT sub-command choices on the command line (all/before/none/remove/addmode)

- **Date:** 2026-07-20. **Area:** `cad_app/src/app.rs` — pill display
  (`render_prompt_inline` chip builder) + `run_command`'s pre-dispatch
  supersede. Owner-verified in a live dump. UI display + one anti-hijack
  exemption; no change to what any command does.
- **Why.** A long-standing behaviour regressed away: while a command's *select
  dobjects* step is active, the command line used to offer the selection
  sub-commands **[ All / Before / None / Remove / AddMode ]** as clickable
  chips. Owner asked to bring them back — for `select` **and** the operation
  commands (copy / move / rotate / mirror / erase / …) — **without** breaking
  (a) idle Enter = repeat-last-command, and (b) Shift+click = add /
  Alt+click = remove to the running selection.
- **The trap (why the first attempt, commit `20a05c2`, was reverted).** Writing
  the choices into `current_prompt` made `running` true at idle, which killed
  the "no command running → Enter repeats last command" gate. So this is
  **DISPLAY ONLY** — `current_prompt` is never mutated.
- **Changes.**
  1. `select_choices_bracket()` → the single source of the clickable row
     `"[ All / Before / None / Remove / AddMode ]"`. Each word is a real parser
     token, so `render_prompt_inline` lowercases a clicked chip and routes it
     through `run_command` (chips already tagged `[Menu("pill chip")]` by #048).
  2. Pill builder: `select` (owns no prompt) shows the bracket via the
     `select_mode != Off` branch. The operation commands **own** `current_prompt`
     (`"move: select dobjects, Enter to continue"`), so their chip is built in
     the `else if running` branch — there the bracket is **appended to the
     rendered `rest`** while `select_mode != Off` (guarded against double-append).
     Once selection ends (`select_mode → Off`, e.g. move waits for base point)
     the bracket disappears on its own.
  3. **Supersede exemption (the functional fix).** `run_command`'s pre-dispatch
     `supersede_active_command()` treats an active selection as a command to
     cancel (`active` includes `select_mode != Off`). So clicking/typing a
     select sub-command *while selecting* was cancelling the very selection
     session (and any queued op like Move) → the session ended. Fix: skip the
     supersede when `select_mode != Off` **and** the parsed command is one of
     `SelectAll | SelectPrevious | SelectNone | SelectRemoveMode | SelectAddMode`.
     Now the sub-command mutates the live selection and the session (and
     `queued_op`) survive.
- **Preserved (owner's two constraints, both re-verified in the dump).**
  Idle Enter still repeats the last command (`current_prompt` untouched at idle);
  Shift+click still adds (`click_select(shift=true)` → +1) and Alt+click still
  removes (`alt=true` → −1). Enter during a select step still commits/ends the
  step exactly as before.
- **Verify (owner dump, 2026-07-20):** `select` → clicked `all` (SelectAll,
  `select_mode` stayed `ForSelect`), `remove`+click (−1), shift-click (+1),
  alt-click (−1), `none`, `addmode`+click, then Enter ended cleanly; a `move`
  run showed the row during its select step and `before` (SelectPrevious) ran
  from a chip. Owner: "ALL WORKS GOOD."
- **Risk:** low. Display path can't affect state; the exemption only *narrows*
  when supersede fires (and only for the five select tokens while already
  selecting). Local commit only; not pushed.

---

## Entry 048 — Session Recorder: capture command-line prompt + command source

- **Date:** 2026-07-20. **Area:** `cad_app/src/app.rs` + `cad_app/src/dbg_recorder.rs`
  — recorder/tool-state. Owner-verified in a live dump. Additive; no behaviour change.
- **Why.** The dump showed WHICH command ran but not what the command line
  *displayed* (prompts, sub-command choices) nor whether a command was typed vs
  pressed from an icon/rail/chip. Owner: "keep everything going in the command line."
- **Changes.**
  1. New `DbgEvent::PromptChange { text }` + formatter `⌨ PROMPT ▸ <text>`
     (`(cleared → idle)` on empty). Emitted from `set_prompt`/`clear_prompt`
     **only when the text actually changes** (a tool re-setting the same prompt
     per frame can't flood the dump).
  2. `run_command_inner` no longer hardcodes `CmdSource::Typed` — it consumes a
     new `next_cmd_source: Option<CmdSource>` (taken unconditionally so it can't
     leak to the next command), defaulting to `Typed`. Set it at the non-typed
     dispatch points: `FlyAct::Run` → `Menu("rail/icon")`, pill chip click →
     `Menu("pill chip")`. So `CmdRun` prints `[Typed]` / `[Menu("rail/icon")]` /
     `[Menu("pill chip")]`.
- **Verify (owner dump):** `⌨ PROMPT ▸ move …: click BASE point`, `⌨ PROMPT ▸
  pline: click next [Arc / Close / …]`, `(cleared → idle)`; and a clicked
  `Close` chip logged `[Menu("pill chip")]`. Works.
- **Known (pre-existing, NOT this change):** `CmdRun` shows the PARSER result even
  when a tool INTERCEPT handles the word (e.g. pline `close` → "unknown command"
  though it closed). Separate fix if wanted: log the intercept outcome.
- Local commit only; not pushed.

---

## Entry 047 — `add_window_selection` dedup: O(N²) `Vec::contains` → O(1) `HashSet`

- **Date:** 2026-07-20. **Area:** `cad_app/src/app.rs` — `add_window_selection`
  (select session). Pure perf; selection contents + order unchanged.
- **The hotspot (P-Test-measured).** The built-in P-Test's per-step timing
  pinned a window-select of **465,360 dobjects at 18,644 ms** — 140× a move, the
  #1 cost in the whole 1.5M workflow. Root cause: per-hit dedup
  `if !self.selection.contains(&i) { push }` = a linear scan of the growing
  basket for every hit → `∑ N ≈ N²/2 ≈ 1.1e11` compares. The `want_remove` arm
  had the same shape (`iter().position()` + `Vec::remove`). Candidate gather
  (`query_bbox`, one call) was never the cost.
- **The fix.** Mirror the basket in a `HashSet<usize>` for O(1) membership; adds
  still `push` in candidate order (identical Vec); removes update the set and the
  Vec is rebuilt once via `retain` (O(N), order-preserving). O(N²) → O(N).
  `insert()`==`!contains`, `remove()`==`position().is_some()` → byte-identical
  selection; no crossing/inside/visibility/`changed`-count change.
- **Verify:** rerun the P-Test — `⏱ P-Test[select]` drops from 18.6 s to tens of
  ms; basket count still 465,360. Findings + semantics argument for the mentor in
  `kernel mentor MD/SELECTION_ONSQ_FINDINGS_MENTOR.md` (awaiting ruling).
- **Follow-up:** audit other hot `Vec::contains` in pick/selection paths for the
  same pattern.

---

## Entry 046 — nearest_param perf: best-of-4 seeds, ONE Newton (FIX 5 correction)

- **Date:** 2026-07-18. **Area:** `cad_kernel/src/geom.rs` —
  `Ellipse::nearest_param`. Pure perf; keeps FIX 5's (G9) correctness.
- **The regression (owner-reported "way slow" at 1.5M).** B16 FIX 5 made
  `nearest_param` run Newton from FOUR seeds and keep the globally-closest refined
  foot. `nearest_param` (via `distance_to_point`) is on the PICK hot path
  (`nearest_entity_under` loops it over every candidate inside the zoom-scaled
  query tolerance `10/scale` — thousands of candidates when zoomed out on a big
  drawing) and the snap path. Measured on the demo ellipse: **single-seed 184 ns
  → four-seed 756 ns (4.1×).** App.rs was unchanged between "fast last night" and
  "slow today", so the delta was purely this kernel path.
- **The fix.** Pick the closest of the four candidate start angles by RAW distance
  (4 cheap `point_at`, no Newton), then run Newton ONCE from that basin.
  **Measured 256 ns** — 1.4× the old baseline, down from 4.1×. Still escapes the
  wrong-local-root basin (the real G9 bug: a far major vertex shadowing a near
  minor vertex — a ~9-unit error). At a near-symmetric query the two minor-vertex
  feet differ by ~0.002 (geometrically irrelevant), so refining only the closest
  basin is correct in every case that matters.
- **Test:** `nearest_param_returns_global_not_local_foot` kept, made SIGN-AGNOSTIC
  (asserts "near a minor vertex, NOT the major" rather than a specific ± side) —
  the actual bug. Still fails-before against single-seed (same 4-seed set → same
  discrimination). 224 kernel + workspace green, debug + `--release`.
- **Not touched:** `newton_roots_periodic`'s 8→16 seed bump (FIX 2) is on the
  conditional Per/Tan SNAP path, not the always-on pick path, and this session
  was select/move (no snap) — left as a possible follow-up lever if drawing/snap
  ever reads slow, rather than modifying mentor-approved FIX 2 without evidence.
- **Status:** implemented, local, committed. Owner runtime verify pending
  (picking / clicking at 1.5M should feel like "last night" again).

---

## Entry 045 — concentric arc-join across the 0°/360° seam, G6 (B16b)

- **Date:** 2026-07-17. **Area:** `cad_kernel` — `math.rs` (`circular_union`
  promoted + made overlap-safe), `join.rs` (`arcs_form_a_chain`,
  `merge_concentric_arcs` rewritten; new `arc_intervals` helper), `trim.rs`
  (`circular_union` moved out; 2 call sites re-pathed). Algorithmic (wrap/seam),
  NOT numerical — no scale-tolerance work.
- **The bug (G6).** Both join helpers normalised each arc's start into `[0, τ)`,
  sorted by start, and swept low→high — treating 0° as a hard wall. A chain that
  wraps the seam (arc 350°→10° + arc 10°→30° = a contiguous 350°→30°) sorted as
  `[B(10,30), A(350,370)]` looked like a 320° gap → "not a chain", no merge.
- **The fix — SHARE the existing technique, don't reinvent.** `trim.rs` already
  had `circular_union` (gap-rotation: find a point in a gap, rotate origin there
  so nothing wraps, merge, rotate back). Both helpers now route through it.
- **Homed in `math.rs`** as `pub(crate) fn circular_union` (mentor rec — a general
  angular-interval utility; `join` depending on `trim` internals is worse than
  both depending on a shared util). `trim.rs`'s two call sites now use
  `crate::math::circular_union`; the module doc-comment updated.
- **⚠️ THE TRAP — handled.** Dropped `circular_union`'s `total >= τ` early-return.
  That shortcut ("sweeps sum to a full turn ⇒ full circle") is valid only for
  DISJOINT inputs (trim's split pieces); join's user arcs can OVERLAP, and there
  the shortcut FALSELY reports a full circle (e.g. 0°→200° + 100°→300° sum 400°
  but cover 300°). Fullness now comes SOLELY from the gap path (`if !found ⇒
  full`), correct for overlapping AND disjoint. **Verified trim unaffected:**
  full workspace 217 kernel / all suites green — for disjoint inputs `sum ≥ τ ⟺
  no gap`, identical answer.
- **Second disjoint-only assumption — YES, there was one (mentor-caught,
  `c17cd26`→this).** My initial claim of "none" was WRONG: I only traced a SINGLE
  nested inner, where the merge happens to absorb the false-gap wrap. With TWO
  inners straddling the false-gap origin (outer 0°→300° + 10°→15° + 20°→25°), the
  per-interval gap-finder picks a false gap BETWEEN the inners, the rotation
  strands one inner on the wrong side, and it survives as a spurious 2nd interval
  → `arcs_form_a_chain` returns FALSE for a true single [0,300] cover → JOIN
  refuses. **Fix:** the gap-finder now tracks a RUNNING `cover_end =
  cover_end.max(a[i].0 + a[i].1)` and tests `next_start - cover_end`, so it finds
  the REAL gap (330°). For DISJOINT inputs `cover_end == end_i` at every step ⇒
  identical to before ⇒ **trim's suite is the guard, and stayed green.** Covered
  by `nested_triple_with_two_inners_is_a_single_cover` (fails-before against the
  per-interval finder).
- **`arcs_form_a_chain`** maps to a bool as: `full || merged.len() == 1` — a
  single merged interval OR the full circle is a chain; ≥2 intervals ⇒ a real gap
  ⇒ not a chain. Strict SUPERSET of the old behaviour (every non-wrapping chain it
  accepted still collapses to one interval — regression test
  `adjacent_non_wrapping_arcs_still_chain`).
- **`merge_concentric_arcs`** on `full` → `Arc` with `sweep = τ`; on a single
  `(s, len)` → `Arc { arcs[0].center, arcs[0].radius, s, len }`; on ≥2 intervals →
  `None` (don't fabricate a span — merge is only called after the chain check).
- **eps unchanged:** `JOIN_EPS` and `circular_union`'s internal eps are both
  `1e-6`, so the touching threshold didn't shift. `JOIN_EPS`'s value untouched
  (scope fence — no numerical work).
- **Tests (`join::concentric_arc_join_tests`, 6), fails-before verified twice:**
  wrap chain 350°+10° → chain, merge 350°/40° (FAILS on old low→high logic); two
  half-arcs → full τ; **overlap 0°→200°+100°→300° → 300°, NOT full** (FAILS if the
  `total ≥ τ` shortcut is reintroduced — the trap guard); real gap → not a chain,
  no merge; non-wrap 0°+30° → 60° (regression); nested overlap → outer 300°.
  Suite: 217 kernel + workspace green, debug + `--release`.
- **Scope fence honoured:** `JOIN_EPS`/`scaled_tol`/B16 residuals untouched; the
  `sort_by(...partial_cmp...unwrap())` NaN-panic left as-is (C3/B30); elliptical-
  arc joins out.
- **Status:** implemented, local, committed — **not pushed**. Owner verified
  (2026-07-17): JOIN on two concentric arcs merges them into one arc.

---

## Entry 044 — kernel numerics scale-relative tolerances, B16 (finishes B15)

- **Date:** 2026-07-17. **Area:** `cad_kernel` — `math.rs` (`newton_roots_periodic`),
  `snap.rs` (`per_to_ellipse`, `tan_to_ellipse`), `intersect.rs`
  (`intersect_circle_ellipse`, `intersect_ellipse_ellipse`, `intersect_line_line`),
  `construct.rs` (`arc_chord_length`, `arc_three_points`), `geom.rs`
  (`Ellipse::nearest_param`). Pure geometry — no command/tool-state. Same family
  as B15 (`8e3120a`); this closes the two `TODO(B16)`s and three siblings.
- **FIX 1 (snap residuals → char²).** `per_to_ellipse` / `tan_to_ellipse` passed a
  fixed `1e-6` residual to `newton_roots_periodic`. Both residuals are a product
  of two length vectors (PER: `(E−from)·E'` a dot; TAN: `(from−E)×E'` a cross) →
  **length²**, so the accept threshold is now `1e-6·char²` matching G1. **`char =
  a.max(from.dist(el.center))`**: the residual product bounds `|E'|` (~a) *and*
  `|E(t)−from|` (grows with the anchor distance — `from` is a user click, possibly
  far), so a `semi_major`-only char under-scales for a distant anchor. Both
  `TODO(B16)` comments deleted; a note records the length² scaling so it isn't
  "simplified" back to a constant.
- **FIX 2 (G7 — `newton_roots_periodic`).** (a) **Dedup:** new `dedup_tol`
  parameter — an absolute param tolerance is a scale-DEPENDENT world tolerance
  (world sep ≈ `|E'|·Δt ≈ a·Δt`), so the old fixed `1e-4` rad merged roots
  `1e-4·a` apart — 100 world units at `a=1e6`. Each caller now passes
  `scaled_tol(a)/a` (world→param via the derivative magnitude), INDEPENDENT of
  `residual_tol`. (b) **Seeds:** raised 8→16 and phase-shifted by half a step
  (`(i+0.5)/n·τ`) so seeds don't sit on the exact symmetric grid where stationary
  points hide. Doc-comment extended in B15's voice.
- **FIX 3 (G5 — `arc_chord_length`).** `if f(lo) < 0.0` → `<= 0.0`: at `ratio==1`
  (chord==arc_length, a straight line) `f(lo)==0` slipped through and
  `radius=arc_length/θ` exploded to ~1e10. Plus a `θ < 1e-6` floor for the
  one-ULP-away near-miss (`ratio = 1−1e-15`, `f(lo)≈1e-15`) that would otherwise
  land θ≈1e-7.
- **FIX 4 (G8 — relative parallel/collinear).** `intersect_line_line`
  (`denom = |d1||d2|sinθ`) and `arc_three_points` (`d ≈ 2·area`, length²) gate the
  parallel/collinear test on a RELATIVE threshold — the raw absolute EPS MISSED
  degeneracies at large non-axis-aligned coords (noise `~coord²·ε` exceeds EPS),
  and it FALSELY flagged short segments / small triangles at clean angles.
  **CORRECTION (mentor ruling, 2026-07-17):** the first cut used
  `scaled_tol(len·len)`, but `scaled_tol`'s `.max(1.0)` floor makes the threshold
  ABSOLUTE (`1e-6`) for sub-unit length products — a *regression* that called
  short segments / small triangles degenerate. Now a bare relative
  `PARALLEL_SIN_EPS · |a| · |b|` (new `math.rs` const, `1e-9` — a dimensionless
  sine tolerance, no floor), which tests `|sinθ|` directly and is scale-free for
  tiny AND huge operands. `d` in `arc_three_points` is unchanged (still the
  circumcenter denominator) — only the threshold changed.
- **FIX 5 (G9 — `Ellipse::nearest_param`).** The foot-of-perpendicular `f` has up
  to 4 stationary points; single-seed Newton could return a LOCAL nearest (a trim
  then cuts at the wrong place, silently). Now seeds 4 candidates a quarter-turn
  apart and keeps the globally closest converged foot.
- **`intersect_ellipse_ellipse` (:409) is UNCHANGED in residual** — it keeps the
  FIXED `1e-6` because its residual is the DIMENSIONLESS ellipse-implicit (B15's
  sharpest call). It DID get a real param-space `dedup_tol` (a different quantity
  from the residual — conflating them is the trap).
- **Tests + fails-before discipline.** Every fix has a test at large scale that
  FAILS with the fix reverted (verified by reverting each core and re-running):
  FIX1 `per/tan_..._on_large_ellipse_at_scale` (a=1e6 @ 1e10 → fixed-1e-6 returns
  empty); FIX3 straight-line + near-miss → None not 1e10 arc; FIX5 wrong-local-root
  → global foot. FIX2 dedup tests exercise the new param directly. **FIX4
  (corrected)** has tests against BOTH revert targets, verified: short ⟂ segments
  L=1e-5 intersect (fails vs original EPS AND vs bdd2319 scaled_tol); L=1e-4 ⟂ +
  small right-angle legs 1e-4 build/intersect (fail specifically vs bdd2319 —
  pin the `.max(1.0)` regression); collinear spanning ~1e12 → None (fails vs the
  original EPS). Suite: **217 kernel / workspace all green, debug + `--release`.**
- **⚠️ THREE HONEST FINDINGS FOR THE MENTOR** (see report):
  1. **FIX 1 only binds for LARGE ellipses.** Measured: for a small ellipse the
     Newton residual stays < 1e-6 at ANY coordinate scale (up to 1e14), so
     char²-scaling is a no-op there; it only rejects real feet when the ellipse
     itself is large (a=1e6), where the residual derivative is big. The fix is
     still correct (right classification) but its practical reach is narrower than
     B15's circle∩ellipse (squared-distance residual, much larger derivative).
  2. **`char = a.max(dist)` vs `a` alone never differed observably** in any tested
     config — it's theoretically-motivated belt-and-braces, kept but not
     demonstrably necessary.
  3. **[RESOLVED by the mentor's FIX 4 correction.]** The original "no
     fails-before test for FIX 4a" was a *symptom* of the `scaled_tol` mis-choice:
     with the bare `PARALLEL_SIN_EPS` form the discriminator is trivial — SHORT
     perpendicular segments (L=1e-5) that the old EPS calls parallel now
     intersect. Clean fails-before tests exist for both sites and BOTH revert
     targets (see below). The earlier "sub-µrad crossing" worry is moot: the
     relative form only calls truly-parallel (`|sinθ| < 1e-9`) inputs parallel, so
     a genuine crossing at any representable angle is kept.
- **Scope fence honoured:** G6 (concentric arc-join, B16b), B20, and all
  `cad_app`/`cad_io` left untouched.
- **Status:** implemented, local, committed — **not pushed**. Owner verified the
  REGRESSION path (2026-07-17): PER/TAN snap on a normal ellipse lands correctly,
  and trim/extend against an ellipse cuts at the picked point — i.e. the everyday
  case (the real risk, since FIX 1/FIX 5 touch it) is undisturbed. Still
  unverified by owner (optional, hard to trigger): large-coordinate / large-ellipse
  snap where the fix actually changes behaviour. FIX 4a ruling still pending.

---

## Entry 043 — sel_mask: O(1) selection lookup in the draw loop (3D_Factory bf50412)

- **Date:** 2026-07-17. **Area:** `cad_app/src/app.rs` — `CadApp.sel_mask` (new
  field), the per-frame rebuild after the viewport candidate query, and the four
  draw-loop read sites. Render/highlight path (tool-state adjacent → logged).
- **Provenance:** reimplemented BY HAND from 3D_Factory `bf50412`
  (`dokkandar/simLUX` @ `3d-factory`, remote `factory`, fetch-only). **Their
  commits do NOT cherry-pick** — unrelated history (fresh `git init`, no merge
  base) plus a 3D-laden diff context (`factory::FactoryState`,
  `light3d_renderer`, `active_view`) that cannot anchor here. All 7 recommended
  cherry-picks were probed and ALL conflicted. Design taken, code re-written.
- **The bug.** `self.selection.contains(&i)` is a LINEAR SCAN of a `Vec`, and the
  CPU draw loop ran it **per drawn dobject, per frame**, at **four** sites
  (previously :30769, :30849, :30906, :31074). Cost was O(drawn × selected).
- **The fix.** `sel_mask: Vec<bool>`, rebuilt ONCE per frame right after the
  candidate query; the draw test becomes
  `self.sel_mask.get(i).copied().unwrap_or(false)` — O(1). The allocation is
  REUSED (`clear` + `resize`, no realloc).
- **INVARIANT (documented on the field):** the mask is rebuilt from
  `self.selection` after the candidate query and read ONLY inside the draw loop.
  **Nothing between those points may mutate `selection`** — verified by
  inspection over that range at the time of writing. If a future edit mutates the
  selection mid-render, the mask goes stale and highlights the wrong dobjects.
- **Scope — the other 5 `selection.contains()` sites were deliberately LEFT**
  (:5303, :5366, :7820, :7900, :8038). They are not in the per-frame multiplier.
  **Note for a follow-up (NOT this entry):** `add_all_to_selection` (:7900) is
  itself **O(n²) in document size** — `for i in 0..len { if
  !selection.contains(&i) }` — with no selection needed to trigger it. 3D_Factory
  did not flag this one; it's a one-shot hang rather than a per-frame one.
- **⚠️ MEASUREMENT CORRECTION — their headline is a DEBUG number.** Measured here
  via the ported bench (`sel_mask_tests::selection_lookup_mask_vs_linear_scan`):

  | build | 141,766 drawn × 52,650 selected | mask | ratio |
  |---|---|---|---|
  | **release (what we ship)** | **1,583 ms** | 0.13 ms | **12,029×** |
  | debug (their documented cmd — no `--release`) | 70,559 ms | 2.12 ms | 33,223× |
  | *their reported figure* | *24,591 ms* | *1.34 ms* | *18,360×* |

  Profiles are identical (`lto=true, codegen-units=1`; neither repo overrides
  `[profile.dev]`), so the gap is build config + machine: our debug **brackets
  their number from above** and our release **from below** → their bench is
  **debug-tier on a ~2–3× faster machine**. Whether their real-app 21,815 ms
  dump was likewise a debug run, or a release run where interleaved draw work
  evicts the 421 KB selection `Vec` from cache (the isolated bench keeps it hot),
  is **undetermined** — both are plausible and I did not verify their app's build.
  **In OUR release build the same scan costs ~1.6 s, not ~21.8 s.** Still a
  catastrophic frame (~94 frames' worth) and still worth fixing; the *asymptotics*
  (O(drawn × selected) → O(1)) are build-independent, which is the real argument.
  **Systematic caveat for the rest of that report:** their other absolute figures
  (index rebuild 417 ms, undo clone 78 ms) are likely debug-tier too — expect
  materially smaller release numbers. Ratios hold; absolute urgency shifts.
- **Scale note:** measured at 1.5M dobjects / 52k selected. Owner sessions this
  week show **3–8 dobjects**, so this is insurance against real drawings, not a
  change anyone will feel today.
- **Tests:** `sel_mask_tests::mask_agrees_with_linear_scan` (runs in CI — the
  mask must answer EXACTLY what `contains()` answered, incl. an out-of-range
  probe returning false rather than panicking) + the `#[ignore]`d bench above.
  Suite **79 passed**; kernel 203 (untouched); `--release` 0 errors.
- **Risk:** low. Pure lookup swap; identical semantics by construction and by
  test. The one failure mode is the staleness invariant above.
- **Status:** implemented, local, committed — awaiting owner runtime verify
  (selection highlight still correct on click / window-select / alt-remove, CPU
  and GPU paths, incl. a selected hatch).

---

## Entry 042 — rotate/scale/mirror carry a hatch's boundary (finishes #040)

- **Date:** 2026-07-17. **Area:** `cad_app/src/app.rs` — transform target
  resolution (tool state). Finishes what `eb4e36c` (Entry #040) started.
- **The gap.** #040 made a hatch carry its boundary, but wired it into
  `apply_move` ONLY. Rotate / scale / mirror still iterated `self.selection` raw,
  so they stayed no-ops on a hatch — a hatch has NO geometry of its own (it IS
  its boundary), so `Geom::Hatch::{rotated,scaled,mirrored}` are kernel no-ops
  and the fill only follows if the boundary transforms. #040's own doc-comment
  already said "any transform (move/rotate/scale/mirror) of a hatch must also
  transform them" — this makes that true.
- **Rename.** `move_targets_with_hatch_boundaries` →
  `transform_targets_with_hatch_boundaries` (it is no longer move-specific).
  Helper logic UNCHANGED — it was mentor-verified: resolves selection +
  selected-hatch boundary handles, de-dups via `seen` (so hatch+boundary can't
  double-transform), skips dangling handles.
- **Wired into the three IN-PLACE paths** (all three resolved targets
  identically — `for &i in &self.selection` → `get_mut(i)` — so no re-anchor was
  needed): `apply_rotate`, `apply_scale`, and `apply_mirror`'s
  `keep_original == false` branch. Each now uses the widened set exactly as
  `apply_move` does. Hatch and boundary stay SEPARATE dobjects — nothing merged.
- **COPY branches deliberately NOT widened** (owner ruling, agreed):
  `apply_rotate_or_copy`/`apply_scale_or_copy` + `apply_mirror`'s
  `keep_original` branch still build sources from `self.selection` →
  `duplicate_dobjects`. A hatch copied alone still references the ORIGINAL
  boundary (`duplicate_dobjects` only remaps handles INSIDE the duplicated set)
  — the semantic the dokkandar merge documented, matching AutoCAD. Now covered
  by a regression test so it can't drift.
- **History count.** The in-place paths reported `self.selection.len()`; they now
  report `targets.len()`, i.e. what was ACTUALLY transformed (a lone selected
  hatch reports 2 — the hatch and the boundary that moved with it). Reporting the
  selection count would contradict the transform. `apply_mirror` computes `n`
  per-branch: copies count from the selection, the in-place flip from the
  widened set. (`apply_move` pushes no history line, so nothing to match there.)
- **Tests (`cad_app::hatch_transform_tests`, 5):** rotate/scale/mirror of a
  lone hatch each transform the boundary; **dedup** — hatch AND boundary both
  selected rotates the boundary exactly ONCE (90° CCW: (4,0)→(0,4); twice would
  land (-4,0)); rotate-copy of a lone hatch adds exactly one dobject, a Hatch
  still referencing the ORIGINAL boundary handle, original left in place.
  Suite 78/78; `--release` 0 errors.
- **Note for future test authors:** `CadApp::default()` seeds a 6-dobject DEMO
  document (line/circle/arc/ellipse/point/polyline). Assert on indices returned
  by the fixture, never on whole-document type counts.
- **Risk:** low, and strictly a bug fix — the in-place transforms previously did
  nothing visible to a hatch.
- **Status:** implemented, local, committed — awaiting owner runtime verify
  (hatch → rotate/scale/mirror, fill follows; hatch+boundary → once, not 2×).

---

## Entry 041 — hot paths use the spatial-index candidates (Perf #3/#6)

- **Date:** 2026-07-17. **Area:** `cad_app/src/app.rs` — `paint_line_corner_fills`
  (+ new `line_corner_buckets`), the CPU render call site, and the
  `picking_source` hover-preview block. Render / pick tool-state. (Farzad Perf
  #3, #6; #8 verified & REJECTED.)
- **Perf #3 — corner fills rescanned the whole doc every CPU frame.**
  `paint_line_corner_fills` did `for e in &self.doc.dobjects` (all N) then
  filtered to wide visible Lines — while the viewport candidates were already
  computed at the call site. Now takes `candidates: &[usize]` and iterates those
  (`for &i in candidates { let Some(e) = self.doc.dobjects.get(i) ... }`). EVERY
  filter (visible / layer renders / `Geom::Line` / `w > 2.0`) and the
  corner-bucketing/hull logic are unchanged — only the iteration set shrinks from
  N to viewport-visible. **Note:** `candidates` was being MOVED into
  `candidate_iter` (`candidates.into_iter()`), so it was NOT live at the call
  site; changed to borrow (`Box<dyn Iterator<Item=usize> + '_>` +
  `candidates.iter().copied()`) — same set/order, ownership only. The
  map-building was split into `line_corner_buckets(rect, candidates)` so it's
  testable without an egui `Painter`.
- **Perf #6 — hover pick was an O(N) scan that ignored visibility.** The
  `picking_source` hover block hand-rolled `for (i, e) in
  self.doc.dobjects.iter().enumerate()` over the whole doc every hover frame and
  did **not** check `style.visible` — so it could preview-highlight a dobject the
  render loop never drew (render/pick parity violation, same class as
  KERNEL_EDITS #022). Replaced with the canonical
  `self.nearest_entity_under(world, tol_world)`, which narrows via
  `index.query_near`, skips invisible dobjects, and carries the hatch-fill /
  BlockRef fallbacks. **Parity bonus:** the `picking_source` CLICK already used
  `nearest_entity_under` with the same `10.0/scale` tolerance (~:30092), so the
  hover preview and the actual click now agree — they disagreed before. Index
  captured first, then drawn (the `&self` borrow is fine — both borrows immutable).
- **Perf #8 — VERIFIED & REJECTED, nothing changed.** Farzad calls the per-shape
  viewport-bbox recheck (`if emax.x < v_min.x || emin.x > v_max.x || …`, ~:30650)
  "redundant after query_bbox". It is NOT. Confirmed in `cad_kernel/src/spatial.rs`:
  (a) `query_bbox` returns **cell-level** candidates — cells are larger than
  objects, so false positives are inherent; (b) its **≥80%-coverage fast path**
  (`if cells_t > 0 && (cells_q * 5) >= (cells_t * 4)`) returns
  `(0..self.n_entities).collect()` — **every entity in the document**, unfiltered
  — and that fires whenever the view covers most of the grid (i.e. zoomed out, a
  very common case). In that path the per-shape bbox recheck is the ONLY viewport
  filter; removing it would draw every dobject = a serious perf regression. Item
  closed (same outcome as his Perf #5).
- **Tests (`cad_app::perf_candidate_tests`, 3):** a wide line outside the
  candidate slice contributes no corner bucket (+ a control proving the slice is
  what excluded it); a HIDDEN dobject under the cursor is not hover-picked; a
  visible one is (positive control). Suite 73/73; kernel 203 (untouched);
  `--release` 0 errors.
- **Risk:** low. #3 is behaviour-identical with a smaller iteration set. #6 is a
  correctness improvement (stops highlighting invisible dobjects) that also
  aligns hover with the click.
- **Status:** implemented, local, committed — awaiting owner runtime verify
  (large drawing, CPU mode smooth while panning with many wide lines; pick-hover
  responsive and never highlights a hidden dobject).

---

## Entry 040 — move a hatch now moves its boundary (app-level, kernel-sanctioned)

- **Date:** 2026-07-17. **Area:** `cad_app/src/app.rs` — `apply_move` + new
  `move_targets_with_hatch_boundaries`. Tool-state / modify. (Owner-reported.)
- **Problem:** selecting a hatch and `move`-ing it did NOTHING — the hatch
  appeared selected (real `SEL [n]`) but never moved, which read as a "fake
  selection." Root cause: a `Hatch` has no geometry of its own — it references
  its boundary dobjects by handle — so `Geom::Hatch::translated` (geom.rs:1100)
  is a documented no-op. The kernel comment (geom.rs:625-629) states the intended
  model AND the fix: "Hatch transforms are NO-OPS … the hatch follows its
  boundary dobjects … To 'move a hatch', select its boundary too (or **do that
  automatically at the app level — TODO follow-up**)."
- **Fix (fulfils that TODO):** `apply_move` now moves the selection PLUS the
  boundary dobjects of any selected hatch (resolved via `doc.index_of_handle`,
  de-duplicated against the selection). Helper `move_targets_with_hatch_
  boundaries`. The hatch and its boundary stay **SEPARATE dobjects** — nothing is
  merged/unified (per owner's explicit constraint); the transform just widens to
  cover the boundary so the fill follows.
- **Scope:** MOVE only (the reported op). Rotate/scale/mirror have the SAME
  kernel no-op and still need the same treatment — flagged as a follow-up (each
  applies a different transform, so they can't share `apply_move`'s translate
  loop directly, but can reuse the `move_targets_with_hatch_boundaries` index
  set).
- **Not B24.** B24 (Entry 039, hatch render-cache invalidation) is correct and
  unrelated — this is transform semantics.
- **Tests (`cad_app::hatch_move_tests`, 2):** select only the hatch → boundary
  translates + both stay separate dobjects; select both → boundary moves exactly
  once (de-dup). Suite 70/70; `--release` 0 errors.
- **Status:** implemented, local, committed — awaiting owner runtime verify
  (select a hatch, move → fill moves; boundary + hatch remain 2 dobjects).

---

## Entry 039 — hatch cache: invalidate on geometry, not selection (B24)

- **Date:** 2026-07-17. **Area:** `cad_app/src/app.rs` — `hatch_cache`
  invalidation (`ensure_index` + the per-frame hatch block ~:30249). Render /
  tool-state invalidation. (Kernel-review GP1/GP9; foundation for the perf
  cluster.)
- **Problem:** the hatch-fill cache was cleared by
  `if std::mem::take(&mut self.gpu_dirty) { self.hatch_cache.clear(); }` in the
  render frame — but `gpu_dirty` is set by BOTH geometry AND selection/highlight.
  So clicking / box-selecting / deselecting on a dense-hatch drawing re-generated
  every hatch and stuttered — the exact freeze the cache exists to prevent (GP1).
- **Invariant (the spec):** clear `hatch_cache` ONLY when doc geometry changes
  (a dobject that is/bounds a hatch was added/deleted/moved/edited); NEVER on a
  pure selection / highlight / camera change.
- **Option chosen: B (piggyback on the spatial-index rebuild).** Cleared the
  cache inside `ensure_index` on the rebuild path (right after `index_dirty =
  false`), and REMOVED the `take(gpu_dirty)` clear in the hatch block. Rationale:
  `index_dirty` is a **load-bearing** geometry-change signal — the spatial index
  MUST rebuild on any geometry mutation or hit-testing breaks, so it is already
  set reliably at every geometry site (verified: the hatch new-AND-edit paths
  both set `index_dirty`, `apply_hatch` :7220/:7236; moving a boundary sets the
  trio). Option A (a new `hatch_geom_dirty` flag swept through ~56 `index_dirty`
  sites) has identical COVERAGE but far more touch-points and a real risk of
  missing a site → stale hatch. B is 2 edits, no sweep. Verified `ensure_index`
  (~:30218) runs before the hatch block (~:30249) in the frame.
- **`gpu_dirty` preserved for its render job:** still set by selection/geometry
  and reset in the GPU render callbacks (:30418/:30930); its only *reader* was
  the removed line, so it is now a set-but-unread flag kept for the future
  instance-highlight update (per task). The per-frame hatch-gen budget,
  keep-alive repaint, and APX skip are untouched.
- **Tests (`cad_app::hatch_cache_invalidation_tests`, 2):** GP1 — populate cache,
  selection change (`gpu_dirty`, not `index_dirty`) → `ensure_index` leaves the
  cache; GP9 — populate cache, geometry change (`index_dirty`) → `ensure_index`
  clears it. Suite 68/68 green; `--release` 0 errors.
- **Scope / NOT changed (→ B25):** instance-buffer caching (farzad #1), gating
  the unconditional `request_repaint` (farzad #2). B24 is only the
  hatch-invalidation split.
- **Risk:** low. Strictly narrows WHEN the cache clears (geometry only), so it
  can only reduce regeneration — and the one tricky case (hatch pattern edit in
  place) sets `index_dirty`, so it still invalidates.
- **Status:** implemented, local, committed — awaiting owner runtime verify
  (dense-hatch box-select/click/Esc → no stutter; move a hatch boundary → fill
  updates, no stale fill).

---

## Entry 038 — chamfer: no zero-length bridge + validate the first pick

- **Date:** 2026-07-17. **Area:** `cad_app/src/app.rs` — chamfer bridge consumer
  (apply_chamfer_general/_lines) + fillet/chamfer first-click handler. Tool-state.
  (The pure-kernel `ChamferOut.bridge → Option<Geom>` change is geometry, logged
  in the commit, no entry needed; this entry covers the APP-side edits per the
  task.) Farzad §4 (mentor-narrowed).
- **FIX 1 — zero-length chamfer bridge.** `chamfer_geoms`/`chamfer_lines` built
  `bridge: Geom::Line{tp1,tp2}`; at d1≈d2≈0 both tangent points collapse to the
  corner, so the bridge was a **zero-length line** dobject. Kernel: changed
  `ChamferOut.bridge` to `Option<Geom>` (mirrors `FilletOut::arc == None` for
  r=0) — `None` when `(tp1−tp2).len() < EPS`. **App consumers** (`apply_chamfer_
  general` ~19500, `apply_chamfer_lines` ~19611) now only `doc.push` a `Some`
  bridge: `if let Some(bridge_geom) = out.bridge { … }`. g1_new/g2_new still trim
  to the sharp corner, so d1=d2=0 = clean sharp corner, no stray segment.
  (`apply_chamfer_corner`/`_poly_all` don't touch `ChamferOut`.)
- **FIX 2 — first-pick validation (was MISSING).** The canvas handler advanced
  `FilletState/ChamferState::WaitingForFirst → WaitingForSecond` on any hit
  (~29662 / ~29703) with NO geom-type check, so a Text/Spline/Circle/… first
  pick was silently accepted and only errored on the SECOND click. Added a free
  helper `geom_is_filletable(g) = matches!(g, Line|Arc|Polyline|Wall)` and gate
  both advance sites on it; an invalid pick pushes a status message
  ("can't fillet/chamfer a {kind} — pick a line, arc, polyline, or wall.") and
  STAYS in WaitingForFirst. Accepts Line/Arc/Polyline (== `geom_piece_ctx`) plus
  Wall — Wall is included deliberately to preserve today's wall behavior (it
  routes to the kernel's "Walls use the Line path" message), not reject walls
  early.
- **STALE items (confirmed, NO change):** (a) "chamfer doesn't support Walls" —
  `geom_piece_ctx` (fillet.rs:~382) errors with "Walls use the Line path"; walls
  are handled via that path. (b) "chamfer_lines lacks collinear check" — not the
  live path (the app routes through `chamfer_geoms`), and collinear there hits
  "objects do not meet" (fillet.rs:~491). Both left untouched.
- **Tests:** kernel — `chamfer_zero_distance_has_no_bridge` (d1=d2=0 → bridge
  None, both sides meet the corner) + `chamfer_nonzero_distance_has_bridge`
  (d1=d2=5 → Some); app — `geom_is_filletable_only_line_arc_polyline_wall` (the
  full click path isn't unit-testable, so the validation predicate is tested
  directly). cad_kernel 201, cad_app 66, `--release` 0 errors.
- **Risk:** low. FIX 1 removes a degenerate dobject (strictly fewer stray
  entities); FIX 2 only blocks a first pick that would have failed on the second
  click anyway, now with a clearer message.
- **Status:** implemented, local, committed. FIX 2 owner-verified (Text/Spline
  first pick shows the reject message). See follow-up below.
- **Follow-up (owner testing, 2026-07-17):** owner reported "chamfer doesn't work
  when d1=0; it shouldn't ask for d2 — auto-set d2=0." Two app-side additions:
  (1) **Distance flow** — in both chamfer distance-entry handlers (WaitingD1 at
  ~4436 typed + ~27026 Enter/keep), a first distance `< EPS` now auto-sets d2=0,
  skips the D2 prompt, and goes straight to picking (AutoCAD-style: distance 0 =
  sharp corner). (2) **Force trim at 0/0** — a d1=d2=0 chamfer is a sharp corner
  that only exists by trimming the two objects to their meeting point (bridge is
  now `None`); with no-trim mode that was a silent no-op ("doesn't work"), so
  `apply_chamfer_general`/`_lines` now force `trim = TrmMd || (d1<EPS && d2<EPS)`.
  Build/tests green; awaiting owner re-verify.

---

## Entry 037 — async hatch worker: cancel = drop the result (I-3)

- **Date:** 2026-07-16. **Area:** `cad_app/src/app.rs` — hatch background-op
  cancel/supersede/panic paths. Tool-state / async. (Kernel-review A1/A2/A3;
  `kernel mentor MD/Background_Ops_Pattern.md` I-3.)
- **Problem:** the async hatch-trace worker could materialize a **cancelled or
  superseded** `Success` into `self.doc`, violating the Background-Ops invariant
  "cancel = drop the result." `hatch_worker = None` was set only at spawn-replace
  + poll-disconnect; Esc set `op_cancel` but not the worker; `supersede_active_
  command` touched neither; and a panicked worker (channel `Disconnected`) made
  the hatch silently vanish instead of falling back.
- **Shared helper (proposed + added):** `fn cancel_hatch_worker(&mut self) ->
  bool` — sets `op_cancel` **and drops the receiver** (`hatch_worker = None`),
  returns whether a worker was running. Dropping the receiver is the actual fix:
  `poll_hatch_worker` early-returns when `hatch_worker` is None, so an
  undrained `Success` can never apply. Single-sources the three cancel sites.
- **A1 (Esc):** after the existing `op_cancel.store(true)` in the global Esc
  handler, call `self.cancel_hatch_worker()`. A completed-but-undrained result
  can't apply post-Esc.
- **A2 (supersede):** call `self.cancel_hatch_worker()` at the **top** of
  `supersede_active_command`, BEFORE the `if !active { return; }` guard.
  **Deviation from the prompt** (which said "after the early-return"): there is
  no `Tool::Hatch` and no hatch field in the `active` guard, so a lone in-flight
  trace leaves `active == false` — a cancel placed after the early-return would
  be unreachable for the exact A2 repro. Placing it first is correct and a
  cheap no-op when idle.
- **A3 (panic → fallback):** (1) the spawned thread body now runs inside
  `std::panic::catch_unwind(AssertUnwindSafe(..))`, RETURNS a `HatchWorkerResult`,
  and does exactly one `tx.send` outside the guard; a panic becomes a `Failure`
  (with the downcast message). Sound because the body only READS the doc
  snapshot (I-1) — nothing half-written. (2) `poll_hatch_worker`'s `Disconnected`
  arm now yields a `Failure` (flows into the match) instead of a silent clear, so
  the cheap-path (auto-islands) fallback runs.
- **Scope / deliberately NOT changed:** no generation/epoch token (dropping the
  receiver is sufficient; only residual is a harmless same-frame Esc race).
  Deferred to B22b: worker `JoinHandle` (A4), `op_cancel` Ordering (A5),
  shared-cancel orphan (A6), recorder unbounded/desync (A8/A9).
- **Tests (`cad_app::hatch_cancel_tests`, 3):** helper drops receiver + sets
  flag; helper no-op when idle; `supersede_active_command` cancels an in-flight
  worker (A2, with a dummy `HatchWorker` over an `mpsc::channel`). A1/A3 are
  review-verified (Esc drives the big global handler; panic path needs a real
  thread) — both route through the tested helper / the Failure fallback.
- **Risk:** low. Cancel now strictly drops more (can't apply a stale result);
  panic degrades to the existing cheap-path fallback instead of vanishing.
  `cargo build --release` green; `cargo test -p cad_app` 65/65 green.
- **Status:** implemented, local, committed — awaiting owner runtime verify
  (Esc just as a trace finishes → no hatch drop-in; new command mid-trace → no
  late hatch).

---

## Entry 036 — undo-robustness: error-rollback derived state + underlay cache

- **Date:** 2026-07-16. **Area:** `cad_app/src/app.rs` — new `rollback_doc`
  helper + 15 modify-op error paths; `do_undo` / `do_redo`. Tool-state / undo.
  (Farzad Bugs §2. The third §2 item — hatch-preview snapshot interleave — is
  DEFERRED as B13b and NOT touched here.)
- **FIX 1 — error-rollback left derived state stale.** 15 modify-op error paths
  (offset / trim ×3 / extend ×3 / fillet ×4 / chamfer ×4) rolled back a failed
  op with the inline `if let Some(prev) = self.undo_stack.pop() { self.doc =
  prev; }`. That restores `self.doc` but leaves the spatial index, GPU buffers,
  and cached `intersections` keyed to the *aborted* mutation — so hit-tests /
  draws could serve WRONG results until the next real mutation dirtied them.
  Added `fn rollback_doc(&mut self)` (next to `do_undo`) that pops the snapshot
  AND does `intersections.clear(); index_dirty = true; gpu_dirty = true;`, and
  replaced all 15 inline sites with `self.rollback_doc();`. **All 15 were the
  identical single-line form** `{ self.doc = prev; }` — none had extra cleanup
  *inside* the block, so none needed extra-line preservation; the trailing
  `history.push` / `return false` / `fillet_radius_too_big` statements sit
  *after* the block and are untouched. Deliberately did NOT touch the offset-`u`
  branch (~4867, B12/Entry 035) or `do_undo`/`do_redo` (those already set the
  flags) — `rollback_doc` is error-unwind only and creates NO redo entry.
- **FIX 2 — `do_undo`/`do_redo` didn't refresh the underlay texture cache.**
  `underlay_tex` is keyed by `underlay_sig` (a cheap signature: image count +
  `Arc::as_ptr(&img.data)` + `insert.x`, computed by `sync_underlay_textures`).
  Because a snapshot `clone()` preserves the raster `Arc` identity, an undo/redo
  can restore a *different* image set whose recomputed signature collides
  (Arc-pointer ABA — a freed image's address reused), leaving the sync's
  early-return path serving stale textures. `do_undo` can't call
  `sync_underlay_textures` inline (it needs `&egui::Context`), so both `do_undo`
  and `do_redo` now set `self.underlay_sig = u64::MAX` after restoring the doc —
  a poison value the recomputed real sig won't match, forcing a rebuild on the
  next frame's sync. Cost: an undo/redo re-decodes underlays once; negligible
  when no raster underlays are loaded (the common case), accepted per the task.
- **Block-lookup cache:** the task asked to verify whether a persistent
  block-lookup cache exists. **It does not** — blocks live in
  `self.doc.blocks.blocks` (inside the `Document`) and are looked up live via
  `doc.blocks.find(name)`; undo restores the whole `doc`, so there's no separate
  app-side cache to invalidate. Noted and skipped, as instructed.
- **Tests (`cad_app::undo_fix_tests`, +2):** `rollback_doc_invalidates_derived_state`
  (after `rollback_doc`, `index_dirty == true` and `intersections` empty);
  `undo_redo_invalidate_underlay_sig` (`do_undo` and `do_redo` both set
  `underlay_sig == u64::MAX`). Suite 62/62 green.
- **Risk:** low. FIX 1 strictly *adds* invalidation on an error path (can only
  make derived state fresher, never staler); FIX 2 forces a cache rebuild that
  was previously skipped. `cargo build --release` green; `cargo test -p cad_app`
  green.
- **Status:** implemented, local, committed — awaiting owner in-app verify
  (a failed fillet/trim/offset then a pick near the aborted region hit-tests
  the ORIGINAL geometry; undo/redo across a raster-underlay import/detach shows
  the correct underlay immediately).

---

## Entry 035 — undo-correctness: layer ops / offset `u` / parametric solve

- **Date:** 2026-07-16. **Area:** `cad_app/src/app.rs` — `render_layer_panel`,
  the offset `u` sub-command (~4864), and the `do_solve` block (~35996).
  Tool-state / undo. (Farzad Bugs §2.)
- **FIX A — layer ops had no undo.** Add-layer, delete-layer (+ its dobject
  remap), the 👁/❄/🔒 visible/freeze/lock toggles, and layer color / linetype /
  rename all mutated `self.doc` with **no** `snapshot_doc()`, so a layer change
  couldn't be undone (and a later Ctrl+Z jumped past it). Placement:
  - Add / delete: `self.snapshot_doc()` immediately **before** the
    `layers.add(..)` / `layers.remove(..)` mutation (once per user action).
  - Toggles: the checkbox writes happen **inside** `layers.get_mut(id)`, so
    `snapshot_doc()` (a `&mut self` method) can't be called there — the borrow
    is live. Deferred the mutation via a new `toggle_change: Option<(LayerId,
    u8, bool)>` (0=visible/1=frozen/2=locked) captured in the loop, then applied
    **after** the loop with one snapshot in front.
  - Color / linetype: already deferred (`color_change` / `linetype_change`
    vecs) — snapshot **before** each drain, guarded `if !…is_empty()` so it
    fires only when a change is actually pending (not every frame).
  - Rename (deferred `rename_commit`): snapshot only when the rename **will
    change** the name (non-empty, differs from current, not a duplicate) — a
    no-op / rejected rename must not take a wasted undo entry or clear redo.
  - **NOT snapshotted:** pure active-layer selection (`new_active`) — it's a UI
    selection, not a doc mutation.
- **FIX B — offset in-command `u`.** The offset sub-command branch (~4864) did
  `self.doc = self.undo_stack.pop()` with no redo push and no selection clear.
  Hardened it to mirror `do_undo` (bounded `redo_stack.push(self.doc.clone())`
  before restoring; then `selection.clear()` / `selected = None`).
  **Finding for the mentor:** this branch is **shadowed** — a typed `u` during
  offset is caught by the `u` intercept at ~3791 → `command_internal_undo`
  section 3 (`committed_active`, ~3418), which already calls `do_undo()` (redo
  preserved + selection cleared). The 4864 branch is only reachable while
  `tool == Polyline`, so in practice FIX B's bug was already handled correctly
  on the live path; the 4864 edit is defensive hardening of the legacy branch.
  The regression test pins the **live** path.
- **FIX C — parametric solve nuked redo every solve.** `do_solve` took
  `before = doc.clone()`, then **unconditionally** `snapshot_doc()` (which
  clears redo) on *every* solve, and on a conflict did `doc = before;
  undo_stack.pop()` — restoring the doc but never the redo it had already
  wiped. Removed the unconditional snapshot and the conflict-path pop. Now:
  conflict → `self.doc = before;` (no snapshot); success → snapshot the
  **pre-solve** state (bounded undo push of `before` + `redo_stack.clear()`)
  **only if** `param_editor::geom_signature(&self.doc) != geom_signature(&before)`
  — i.e. only when the solve actually moved geometry. A no-op solve now leaves
  undo/redo untouched.
- **Tests (`cad_app::undo_fix_tests`, 4):** layer add undoable; layer
  visibility toggle undoable; offset `u` (live path) pushes redo + clears
  selection; parametric guard detects geom change via `geom_signature`. All
  green (60/60 in the bin suite).
- **Risk:** low. FIX A adds snapshots at previously-unguarded mutation sites
  (strictly more undo granularity, no behaviour lost); FIX B is defensive on a
  shadowed branch; FIX C removes redo-clobbering and only snapshots on real
  change. `cargo build --release` green; `cargo test -p cad_app` green.
- **Status:** implemented, local, committed — awaiting owner in-app verify
  (layer add/toggle/rename undoable; offset `u` still returns to "Select
  object" and can offset again with redo intact; solve then Ctrl+Z/Ctrl+Y
  round-trips; a no-op solve doesn't kill a pending redo).

---

## Entry 034 — WP1.9 / B11: per-command undo for drawing tools

- **Date:** 2026-07-15. **Area:** `cad_app/src/app.rs` — new `add_dobject_undoable`
  helper + a snapshot at LINE/WALL chain-start. Tool-state / undo.
- **Bug (Farzad §2, P0):** drawing tools committed with NO undo snapshot
  (`add_dobject` doesn't snapshot), so drawing several objects then Ctrl+Z reverted
  them ALL to some earlier unrelated snapshot. Modify ops already snapshot once at
  op start; draws didn't.
- **Design (AutoCAD-like, per spec):** exactly ONE `snapshot_doc()` per finished
  drawing operation, before the first mutation. NOT inside `add_dobject` (LINE
  commits per-segment; that would give per-segment undo + fight the mid-draw "U").
- **Placement:**
  - **`add_dobject_undoable(geom, origin)`** = `snapshot_doc()` + `add_dobject`.
    Switched the **16 single-commit draw sites** to it: circle (center-radius),
    rectangle (2-corner + W×H), point, ellipse, ellipse-arc, arc, the polyline
    commit paths (open finish + typed/Enter/auto Close), the spline commit paths
    (finish + Close), single-line text, dimension, and command-line `add`.
  - **LINE + WALL are chained** (a segment per click) → snapshot at **chain START**
    (first click, `pending.is_empty()`), per-segment `add_dobject` stays PLAIN → one
    Ctrl+Z reverts the whole run.
  - **Multi-line text** (`commit_text_dialog`) snapshots ONCE before its per-line
    loop; `commit_text_line` stays plain → one undo per Apply.
  - **Left PLAIN (already snapshot / must not double-count):** `flow_finish_circle`
    (TTR/2P/3P), `apply_insert` + `place_parametric_insert` (all snapshot already),
    and everything **hatch** (manages its own undo, KERNEL_EDITS #021).
- **Preserved:** mid-draw "U" (`command_internal_undo`, pre-commit only); Esc/
  supersede committing a PLINE/SPLINE draft is one undoable op; `snapshot_doc`
  clears redo.
- **Judgment calls (flagged):** WALL treated like LINE (chained → chain-start
  snapshot; the spec listed only LINE but Wall chains identically); multi-line
  text Apply = one undo. Both follow the "one snapshot per finished operation"
  invariant.
- **Tests (`draw_undo_tests`):** 3 circles → 3 undos (3→2→1→0); multi-segment LINE
  → one undo removes the whole line; polyline → one undo; draw-after-op → undo
  removes only the last draw. `cargo build --release` 0 errors; `cargo test -p
  cad_app` 56 passed.
- **Status:** implemented, build + tests green. Runtime handed to owner.

---

## Entry 033 — command-hijack: supersede now cancels parked BLOCK/INSERT + menu bypass

- **Date:** 2026-07-15. **Area:** `cad_app/src/app.rs` — `supersede_active_command`
  (active-guard + reset) and `flyout_activate` (`FlyAct::Run` / `FlyAct::Insert`).
  Command-line / tool-state. (WP0.1 / WP1.1-C1 / WP1.2-C2 / #010.)
- **Bug:** `supersede_active_command`'s active-guard AND reset both OMITTED
  `block_def_state` and `insert_state`. So a parked BLOCK (`WaitingForBase`) or
  INSERT (`WaitingForPoint`) survived starting a new command, and the new command's
  first canvas click was **hijacked** into the block/insert. Separately (#010), menu
  actions call `run_command` directly (unlike rails/palette, which go through
  `execute` → `supersede_active_command` first), so a menu command issued while a
  tool was active was swallowed as that tool's sub-command (its interceptor runs
  before `run_command`'s own late supersede).
- **Fix:**
  - **C1:** add `|| self.block_def_state != BlockDefState::Off` to the guard;
    `self.block_def_state = BlockDefState::Off;` in the reset.
  - **C2:** add `|| self.insert_state != InsertState::Off` to the guard;
    `self.insert_state = InsertState::Off;` in the reset (resets the whole state —
    `WaitingForPoint` is the leak).
  - **#010:** `FlyAct::Run` / `FlyAct::Insert` now call
    `self.supersede_active_command();` BEFORE `run_command`, matching `execute`.
- **Boundary preserved (KERNEL_EDITS #002):** supersede still does LESS than Esc —
  early-return-when-idle (bare pickfirst `select`→`move` basket untouched),
  `commit_active_draw()` keeps in-progress PLINE/SPLINE drafts, and it does NOT tear
  down dialogs/hatch/block-editor/files or emit per-op history. Edits ADD only
  block/insert.
- **Anti-drift test (WP0.1):** `mod supersede_tests` — sets each command-owning
  state (Line tool / offset / block WaitingForBase / insert WaitingForPoint / active
  select_mode) on a fresh app individually and asserts supersede → idle (a missing
  guard/reset entry now fails `cargo test`); plus a lock that a bare pickfirst
  selection survives supersede.
- **Risk:** low-medium — central command-lifecycle path; guarded by the new test +
  the existing 49. `cargo build --release` 0 errors; `cargo test -p cad_app` 51 passed.
- **Status:** implemented, build + tests green. Runtime repros handed to owner.

---

## Entry 032 — WP6.5b: window/crossing selection of a HATCH used a degenerate bbox

- **Date:** 2026-07-15. **Area:** `cad_app/src/app.rs` — `add_window_selection`
  candidate test + new `resolved_hatch_bbox` helper. Selection parity. Surfaced by
  testing the hatch-copy merge (follow-on to #031); pre-existing.
- **Bug (from a session dump):** a Hatch's spatial-index bbox is **degenerate** —
  `bbox=(0,0)→(0,0)` — because a `Hatch` stores only `boundary_handles`, no
  geometry, so the kernel `bbox()` is a point at the origin. `add_window_selection`
  used `dobjects[i].bbox()` for the inside/crossing test, so a hatch was "selected"
  only when the window happened to cover the **origin**, not the hatch's real area:
  crossing usually missed it, window sometimes caught it, and a hatch OUTSIDE the
  window got highlighted (its `(0,0)` fell inside). Copied/rotated/mirrored hatches
  had the same degenerate bbox → only pointer-pick (which resolves the boundary)
  worked.
- **Fix:** mirror the existing **BlockRef** arm (which already resolves its real
  extent because the kernel bbox is just the insertion point). New
  `resolved_hatch_bbox(&self, h)` unions the vertices of `resolve_hatch_loops(h)`
  (the same boundary resolution the renderer uses); `add_window_selection` now
  matches `Geom::Hatch(h) => self.resolved_hatch_bbox(h)`. `geom_enters_window`
  already returns `true` for Hatch, so a correct bbox fixes BOTH inside and
  crossing modes. Falls back to the kernel box if no boundary resolves.
- **Note:** the spatial index (`UniformGrid::build`) still stores the kernel
  (degenerate) bbox for Hatch/BlockRef, so a *fresh* index could exclude a hatch
  far from the origin from the candidate set — but edits mark the index dirty
  (candidates → all dobjects), which is the common path; matches the existing
  BlockRef behaviour. A resolved-bbox index build is a larger follow-up if needed.
- **Risk:** low — one match arm + a read-only helper reusing `resolve_hatch_loops`.
  `cargo build --release` 0 errors.
- **Status:** implemented, release build green. Runtime verify handed to owner.

---

## Entry 031 — WP6.5: basket/window-selected HATCH now shows the selection highlight

- **Date:** 2026-07-15. **Area:** `cad_app/src/app.rs` central paint loop.
  Selection/render parity. Pre-existing gap surfaced by hatch-copy testing — NOT a
  merge regression.
- **Bug:** a hatch selected via window/crossing (into `self.selection`) rendered
  with NO highlight though it was selected (Del removed it). The basket branch
  (`if in_selection || is_fillet_first || is_chamfer_first || is_offset_src`)
  rendered each member with `draw_dobject` + `draw_dobject_dashed` then `continue`d
  — but a `Geom::Hatch` has no stroke outline so both draw nothing, and the branch
  skipped the hatch's own `render_hatch_fill` below. Only the single-pick path
  (`self.selected == Some(i)`) routed a hatch to `render_hatch_fill` in the
  highlight colour, and `add_window_selection` sets `self.selected = None`.
- **Fix (two minimal edits, both in that loop):**
  1. Basket condition → `&& !matches!(e.geom, Geom::Hatch(_))` so a basket hatch
     falls THROUGH to the hatch renderer instead of the no-op dashed overlay.
  2. `let color = if self.selected == Some(i) || in_selection` so the fall-through
     hatch is drawn by `render_hatch_fill` in the highlight colour (255,200,80).
- **Untouched:** the non-hatch basket path (keeps the pulsing dashed overlay — a
  non-hatch still `continue`s out before the colour line) and the pointer-select
  path (already correct).
- **Risk:** low — hatch-only render branch; `cargo build --release` 0 errors.
- **Status:** implemented, release build green. Runtime verify handed to owner
  (window-select a hatch + a copied one → highlight; pointer-select still
  highlights; Del still removes; unselected hatch fills normally).

---

## Entry 030 — WP6.4: extension tracking (EXT/OTRACK) + draw-commit fix [merge]

- **Date:** 2026-07-15. **Source:** dokkandar `eb8259c` + `dd9e74e`, brought via
  the merge (below); verified/reconciled against our divergent tree.
- **What:** `TrackAnchor{origin,dir}` + `track_anchor` field + acquire (`from_line_
  end`, END-snap on a Line during a point-pick) + consume (`track_project`) +
  green dashed guide render. Priority **osnap > extension-track > CARD > grid >
  raw**.
- **Our-tree reconciliation (verified post-merge):**
  - The `from_line_end` **1e-6 phantom guard** (geom.rs-adjacent, app.rs:733)
    survived — END hits from phantom sources (in-progress pline/block) carry an
    index from the wrong slice; the guard rejects them.
  - **BOTH** shadowed `click_world` bindings resolve through `track_project`: the
    preview/edit path (app.rs:28601 `.or_else(track_project)`) AND the draw-branch
    path (app.rs:29365 `track_project(world).unwrap_or_else(apply_constraints)`).
    The §4.4 fix (dd9e74e) makes the COMMITTED draw point use the tracked ray, not
    the raw pointer — confirmed present on the second binding in our merged tree.
- **Risk:** low — additive snap step; no per-kind radius change. Release build green.
- **Status:** merged + verified. Runtime check (draw A→B, new LINE, hover B, move
  out → lands on the ray) handed to owner (§6 checklist).

---

## Entry 029 — WP6.3: array memory-budget guard + APX auto-switch [merge]

- **Date:** 2026-07-15. **Source:** dokkandar `eb8259c` (merge). **Area:**
  `generate_array` (app.rs ~20996) + `const ARRAY_MEM_BUDGET_BYTES` (~34154, 1.5 GB).
- **What:** before the array fill loop, compute `ceiling = ARRAY_MEM_BUDGET_BYTES /
  size_of::<DObject>()`; if the requested count exceeds it, **refuse gracefully**
  ("! array DROPPED — …× … ≈ N MB exceeds the … MB budget") through the history
  channel, doc untouched — instead of an OOM force-close. Ceiling tracks the struct
  size at call time.
- **Risk:** low — pure pre-check; independent of the future polar-array work.
- **Status:** merged + verified present. Runtime check (absurd grid → refusal, no
  crash) handed to owner.

---

## Entry 028 — WP6.2: `duplicate_dobjects` hatch remap (6 paths) + mirror winding [merge]

- **Date:** 2026-07-15. **Source:** dokkandar `eb8259c` (`duplicate_dobjects` + the
  6 copy-path calls) via the merge; **mirror fixes WP1.6/WP2.3 authored here**.
- **What (merged):** free fn `duplicate_dobjects(&…)` does the two-pass old→new
  **hatch boundary-handle remap** so a copied hatch points at the copied boundary,
  not the original. Wired into all **six** copy paths — gate
  `grep -c "duplicate_dobjects(&"` == **6** (apply_copy / apply_rotate_or_copy /
  apply_scale_or_copy / apply_mirror keep-branch / commit_paste / generate_array).
  Its output pushes through the now-dumb `Document::push` (Entry 027) so copies are
  never re-stamped. Block-editor `btr` explode deliberately untouched.
- **Mirror-winding fixes folded into the mirror path (`cad_kernel/geom.rs::mirrored`):**
  - **WP1.6 [M-P1]:** Polyline arm now negates each per-vertex bulge (`-v.bulge`) —
    reflection reverses arc winding (matches the Wall arm). Was: bulge copied
    unchanged → mirrored arcs curved the wrong way.
  - **WP2.3 [M-P4]:** EllipseArc arm negates `start_param` + `sweep_param` — the
    reconstructed minor axis (`major'.perp()·ratio`) flips sign under reflection, so
    param θ→−θ; negating preserves the reflected endpoints and sweeps the mirror-
    image side. Was: params unchanged → arc on the wrong quadrant.
- **Risk:** medium — copy behaviour + kernel geometry. `cargo test -p cad_kernel`
  187 passed; release build green.
- **Status:** merged + fixes applied. Runtime hatch-copy-on-6-paths + mirror-bulge
  checks handed to owner (§6 checklist).

---

## Entry 027 — WP6.1 / §5: move the current-specs stamp OUT of `Document::push`

- **Date:** 2026-07-15
- **Area:** `cad_kernel/src/document.rs::push` (kernel) + `cad_app/src/app.rs`
  (`stamp_fresh_style`, `add_dobject`, the hatch commit) + the 3 kernel push tests.
- **Why (DOKKANDAR_MERGE_SPEC §4, owner Fix A):** `push` stamped `current_color/
  linetype/lineweight` + inherited the active layer, inferring "brand-new draw"
  from the STYLE SIGNATURE (fully-default = fresh). A default-styled **COPY** has
  the identical signature, so copy/paste/array/mirror silently re-coloured the
  copy the moment the user set a current colour with nothing selected. `push`
  can't see caller intent — wrong layer to decide fresh-vs-derived. Must land
  before Change #1 (`duplicate_dobjects`), whose output flows through `push`.
- **Change:** `Document::push` is now a **pure append** (stamp + inherit removed).
  New app-layer `CadApp::stamp_fresh_style(&mut Style)` applies current-specs +
  active-layer to a still-fully-default style, called ONLY from the **fresh
  interactive-draw** commits.
- **Call-site audit (required, done):** all `Document::push` / `add_dobject`
  callers classified —
  - **FRESH (stamp):** `add_dobject` (every interactive line/circle/arc/…/text/
    point draw) + the **hatch fill** commit (`apply_hatch`, app.rs ~7140).
  - **DERIVED / loaded (no stamp — the fix):** the 6 copy paths (`apply_copy/
    rotate/scale/mirror`, `commit_paste`, `generate_array`), `apply_offset*`,
    `apply_explode`, `apply_trim_pick`, `apply_fillet_*`, `apply_join`,
    `apply_block_create`, block-task-recorder temps, `poll_hatch_worker`'s
    synthetic invisible boundary (explicit layer + `visible=false`), pedit,
    hatch-trace, DXF load, param-editor, the `default()` demo seed. AutoCAD-correct.
  - Ambiguous → no stamp (none needed after classification).
- **Tests:** `push_inherits_active_layer` → renamed `push_is_pure_append_no_layer_
  inherit` (asserts push does NOT inherit); `invisible_layer_hides_dobject` +
  `locked_layer_blocks_selection_but_renders` now set the layer explicitly.
- **Risk:** medium — kernel contract change touching every push. Mitigated by the
  full audit + `stamp_fresh_style` only stamping a still-default style. `cargo
  build` green; `cargo test -p cad_kernel` 187 passed.
- **Status:** implemented, builds + kernel tests green. Precedes the dokkandar
  merge (WP6.2–6.4).

---

## Entry 026 — TEXT: dockable editor panel replaces the "Enter text" popup

- **Date:** 2026-07-14
- **Area:** `cad_app/src/app.rs` — the TEXT command flow + the panel.
  - **`Command::Text` handler:** the interactive (`text`, no string arg) path now
    OPENS the dockable Text panel and seeds it (sticky style, height = `env.TxHt`,
    oblique from style); the prompt becomes "click anchor to place the text". The
    scripted `text "Hello"` quick-path (pending_text → commit on click) is
    UNCHANGED.
  - **`(Tool::Text, 1)` click:** interactive path no longer opens a popup — it
    just sets `text_input_dialog_anchor` on the already-open panel and focuses the
    content box (re-opens+seeds only if the panel was somehow closed). Scripted
    quick-path unchanged.
  - **Panel state machine:** `render_text_input_dialog` is now an Inspector-style
    dock (`DockConfig{ id:"text", rail_header, collapsible, dock R/alt L, 276 }`)
    rendered AFTER the left rails (so a LEFT-dock lands between rails and canvas).
    Apply/Enter → `commit_text_dialog` places one Text dobject per non-empty line
    (stacked by 1.5×height) then STAYS OPEN and re-arms (`text_draft =
    WaitingForPosition`, anchor cleared) for the next anchor click; Esc / grip →
    Close end the command (`close_text_dialog`). New helpers `commit_text_line`
    (carries `h_align`), `seed_text_dialog_from_style`.
  - The cmd-line body-capture fallback (`WaitingForString` while
    `text_input_dialog_open`) already defers to the dialog — untouched.
- **Why command-layer:** the panel is the command's I/O surface, so wiring it
  required editing the TEXT tool-state transitions (this log's purpose).
- **New state:** `text_dialog_dock_state`, `text_dialog_oblique_deg`,
  `text_dialog_halign` (reuses the existing `text_input_dialog_*` fields for
  anchor/body/style/height + the auto-select-newest-style machinery).
- **Scope (default, pending owner confirm):** functional = Style/New/Set-current,
  Font (standard/monospace, writes style), Height, Oblique (writes style), Layer,
  Color, alignment **L/C/R** (→ `Text.h_align`). Stubbed (visible, disabled) =
  Variant, Line-spacing, Tracking, lists, Justify, abc-underline, Spell-check, @,
  find, Edit-Dictionary. Content is single-line-per-`\n` (true MTEXT = future
  kernel work).
- **Risk:** low-medium — only the TEXT command/tool path changed; kernel Text
  creation reuses the existing `add_dobject` path. `cargo check` green.
- **Status:** implemented, builds green; **awaiting owner test.**

---

## Entry 025 — HATCH: decoupled boundary set + live command-bar prompt

- **Date:** 2026-07-14
- **Area:** `cad_app/src/app.rs` — new `hatch_boundary` / `hatch_select_armed` /
  `hatch_running` state; `arm_hatch_method`, `commit_hatch`, `cancel_hatch_panel`,
  `hatch_add_to_boundary`, `hatch_toggle_boundary`, `hatch_prompt`; the canvas
  click router (Select toggle / Pick designate), the run_command in-hatch
  subcommand router (`select`/`pick`/`apply`/`u`) + the empty-Enter cascade + Esc
  block; the command-bar `active_method`; selection hit-tests unchanged.
  `cad_app/src/dock.rs` — `paint_close_flyout` (screen-space grip → Close click).
- **Owner feedback (evolves #024):**
  - The hatch boundary must be **decoupled from general selection** — fed ONLY by
    the dialog's armed method (Select toggles a dobject, Pick adds a region) or a
    **pickfirst** selection captured at open. Other commands' selection must never
    become a hatch boundary, and the box can stay open alongside them.
  - **Apply keeps the box OPEN**; **Esc EXITS the command** (clears the live
    prompt + boundary, disarms) but leaves the box open; the box closes **only**
    from the grip → **Close** (which was broken on the floating panel — fixed with
    screen-space click detection).
  - **`U` / undo** pops the last designated boundary (caught before the global
    command-internal-undo, which would otherwise do a doc undo).
  - **Live command-bar prompt** per the COMMAND_BAR rule: a **HATCH** chip +
    `[Select / Pick / Undo / Apply]` clickable keywords (routed back through
    run_command), armed method in accent, live boundary count. Driven by a
    `hatch_running` flag so the empty-Enter/repeat-last machinery can't clear it.
  - A method is **armed by default** on open (picking active immediately); the
    **last-used method persists** to the next run (default Pick point). The prompt
    text reflects the active method ("select boundary dobject(s)" vs "click inside
    a boundary region").
- **Supersedes** #024's "designate into `self.selection` / Apply closes" — the
  live-preview render + no-confirm-panel + closed-spline (#023) all stand.
- **Risk:** medium — reworks the hatch input routing + command-bar prompt + the
  empty-Enter cascade guard. Selection hit-tests untouched. Build green.
- **Status:** implemented, builds green, **owner-verified** (2026-07-14).

---

## Entry 024 — HATCH: unified two-step commit (designate → adjust → Apply/Enter)

- **Date:** 2026-07-13
- **Area:** `cad_app/src/app.rs` — `arm_hatch_method` (rewritten), new
  `commit_hatch` + `hatch_add_to_boundary`, `apply_pick_point_hatch` →
  `designate_pick_point` (cheap-path + trace-worker terminals now designate, not
  commit), the pick-point canvas-click handler, the empty-Enter cascade, and an
  **Apply** button in `hatch_panel_body`.
- **Owner feedback (supersedes part of #021):** in Select you could tweak params
  live, but Pick **committed on the first click** (no chance to adjust), and it
  was **unclear how to finish** — Enter did nothing (the plain pickfirst
  selection never armed a selection *session*, so `finalise_selection` was a
  no-op) and clicking away lost the preview without ever committing.
- **New model (owner-approved "unified two-step"):** both methods only
  **DESIGNATE** a boundary into `self.selection` and show the live preview — they
  do NOT commit. Select = click objects (pickfirst counts); Pick point = click
  inside region(s), accumulating (cheap path synchronously; the async trace
  worker now adds its materialised boundary to the selection instead of pushing a
  hatch). Params stay adjustable, the preview updates live, and **Apply (button)
  or Enter** commits `apply_hatch` (undo via its own snapshot), then clears the
  boundary and keeps the panel open for another. **Esc** cancels.
- **Supersedes:** #021's "click = apply / pick-point stays armed / commit on
  click." The live-preview render + no-confirm-panel from #021 stand.
- **Risk:** medium — reworks the pick-point terminals + Enter cascade + async
  worker tail. Cheap path + Select are robust; the async-trace designate leaves
  its invisible boundary polyline in the doc if the user cancels (harmless, and
  now unselectable per #022). Build green.
- **Status:** implemented, builds green, awaiting owner verification.

---

## Entry 023 — HATCH: closed splines are valid boundaries

- **Date:** 2026-07-13
- **Area:** `cad_app/src/app.rs` — new `spline_is_effectively_closed` helper;
  `closed_dobject_polygon`, `resolve_hatch_loops`, `apply_hatch` boundary
  decisions, the two pick-point containment scans
  (`collect_closed_containing_scoped`, `find_smallest_containing_closed_scoped`),
  the island-candidate scan (`collect_islands_inside_scoped`), and the live-
  preview boundary check (`render_hatch_live_preview`).
- **Symptom (owner):** selecting a **closed spline** and running Hatch did
  nothing — no fill, no preview.
- **Cause:** every hatch boundary path accepted only closed **Polyline / Circle /
  Ellipse**; `Geom::Spline` fell through to "not a closed boundary", so it was
  never turned into a loop.
- **Change:** a spline counts as a closed boundary when it has ≥3 control points
  and its first ≈ last control point (`< 1e-3`; the CAD "Close" appends the first
  control point). Such splines are now tessellated via the kernel's
  `Spline::tessellate(64)` into the loop polygon (with the duplicate closing
  sample dropped) — the SAME polygon the renderer/PIP tests use, so fill, hover
  preview, and containment all agree. Works for Select and Pick-point (incl.
  spline islands).
- **Risk:** low — additive geom arms mirroring the Polyline/Circle/Ellipse cases;
  reuses existing tessellation + PIP. Build green.
- **Status:** implemented, builds green, awaiting owner verification.

---

## Entry 022 — SELECTION: hidden dobjects are no longer pickable (render/pick parity)

- **Date:** 2026-07-13
- **Area:** `cad_app/src/app.rs` — `nearest_entity_under` (click hit-test: main
  candidate loop + Hatch-fill fallback) and `add_window_selection` (window/crossing
  candidate loop).
- **Symptom (owner session dump):** clicking / window-selecting picked
  **invisible** dobjects — specifically the **synthetic hatch-boundary polylines**
  the trace path materialises with `style.visible = false`. A crossing window over
  one hatched region selected 5 stacked such boundaries `[3,7,9,11,13]`; single
  clicks landed on invisible dobjects the user couldn't see.
- **Root cause:** the render loop skips `!style.visible`
  (`if !e.style.visible || !layers.renders(...) { continue }`), but the SELECTION
  hit-tests (`nearest_entity_under`, `add_window_selection`) did **not** — so
  hidden dobjects were pickable though never drawn. A render/pick inconsistency.
- **Change:** both selection paths now `continue` on `!style.visible` (individual
  visibility only — layer on/off/frozen selection behaviour is unchanged). You can
  no longer click- or window-select what isn't rendered.
- **Related:** the *count* of these invisible boundaries was amplified by Entry
  021 (pick-point stays armed → repeated clicks stack hatches, each trace hatch
  leaving one synthetic boundary). The armed-vs-one-shot behaviour is a separate
  design question raised with the owner; this entry only fixes selectability.
- **Risk:** low–medium — narrow guard (individual `visible` flag) in the two pick
  paths; matches the render rule exactly. Build green.
- **Status:** implemented, builds green, awaiting owner verification.

---

## Entry 021 — HATCH: live on-canvas preview + no confirm panel (panel-driven)

- **Date:** 2026-07-13
- **Area:** `cad_app/src/app.rs` — `apply_hatch` tail, the async trace worker
  `Success` tail (`poll_hatch_worker`), the `QueuedOp::Hatch` Enter arm, the
  pick-point canvas-click handler, plus two new methods (`current_hatch_pattern`,
  `render_hatch_live_preview`) and one overlay call in the canvas paint.
- **Request (HATCH_DIALOG_MENTOR §5, owner made it REQUIRED):** the rebuilt
  Hatch panel must show a **live preview on the boundary** that updates when ANY
  parameter changes (pattern / scale / angle / colour); **click = apply, Esc =
  cancel**; **remove the post-apply confirm-preview panel.**
- **Changes:**
  - **Live preview (`render_hatch_live_preview`)** — a non-mutating canvas
    overlay drawn every frame while the Hatch panel is open, over the current
    boundary: the **selection** (Select mode) or the smallest closed region under
    the cursor + auto-islands (Pick-point mode, cheap path). It builds a throwaway
    `Hatch` from the panel's live pattern/scale/angle/colour and reuses
    `render_hatch_fill` — so the preview and the eventual commit can't disagree.
  - **No confirm panel** — `apply_hatch` and the trace-worker `Success` branch no
    longer set `hatch_confirm_open`; instead they **promote the pre-hatch
    `hatch_preview_snap` onto `undo_stack`** (exactly what the old Confirm button
    did) so a single Ctrl+Z reverts the fill. Pick-point **stays armed** across
    clicks (removed the pause-on-apply), so each click hatches the next region.
  - **Live params at commit** — Enter (Select) and each pick-point click set
    `pending_hatch_pattern = current_hatch_pattern()` first, so mid-session
    tweaks are honoured.
- **Scope note / partial:** the pick-point **preview** covers the *cheap path*
  (a click inside a closed dobject) — the async **trace path** (boundaries formed
  by chained open primitives) is NOT previewed on hover, but it still hatches
  correctly on click. Extending the hover preview to traced boundaries (extracting
  a non-mutating resolver from the async worker) is a follow-up. Preview uses
  full-doc `find_smallest_containing_closed_scoped(None)`; on very large docs a
  viewport-scoped variant would be cheaper (follow-up).
- **Risk:** medium — touches the shared hatch commit/undo path and the async
  worker tail. Mitigated: undo now goes through the same snapshot the confirm
  path promoted; the confirm panel code is simply never opened (left in place,
  inert). Build green.
- **Status:** implemented, builds green, awaiting owner verification.

---

## Entry 020 — SPLINE: live-prompt Close / Undo sub-commands (like PLINE)

- **Date:** 2026-07-09
- **Area:** `cad_app/src/app.rs` — `current_hint` spline arms, a new
  `spline_close()` method + its `run_command` interception, the
  `command_internal_undo` spline arm, and `spline_flow_tests`.
- **Request:** SPLINE live prompt — remove "Esc cancels", add **Undo** and
  **Close** sub-commands that behave like PLINE.
- **Changes:**
  - Prompt: dropped "Esc cancels" / vertex-count noise. Now `[Undo]` (from the
    2nd point) and `[Close / Undo]` (from the 3rd), matching PLINE's chip style.
  - **Undo** already existed (`command_internal_undo` pops the last control
    point); added a prompt refresh so the chip row updates as points drop.
  - **Close** (new): `c`/`close` intercepted before the parser (so it doesn't
    leak to Copy); needs ≥3 control points; appends the first control point so
    the curve returns to its start, commits a closed spline, and exits the tool
    to idle — same end-behaviour as PLINE Close (#009). (`Spline` has no `closed`
    flag, so closure = wrap the first control point; C0 join, like PLINE.)
- **Durability:** `spline_flow_tests` — Close-needs-3-then-exits + Undo-pops.
  Both pass.
- **Risk:** low — additive sub-commands mirroring PLINE. Build green.
- **Status:** implemented, builds green, awaiting owner verification.

---

## Entry 019 — RECTANGLE: Width accepts a typed value OR two picked points

- **Date:** 2026-07-09
- **Area:** `cad_app/src/app.rs` — `RectSub` (new `WidthP2(Vec2)`), the typed
  value-entry, the canvas-click handler, `rect_set_prompt`, the preview, tests.
- **Request:** at the Width step the user can either type the value or pick two
  points (distance = width); clicking the first point auto-asks for the second,
  and typing is still accepted at any moment.
- **Implementation:** at `RectSub::Width` a canvas click captures the 1st point
  (→ `WidthP2(p1)`); the next click sets `rect_width = |p2−p1|`. These clicks are
  intercepted before the corner-placement path so they don't start a rectangle.
  A typed number sets the width in either state. Prompt reads "type line width,
  or click two points" / "click the SECOND point". Live rubber-band from p1 to
  the cursor shows the running `w=…`.
- **Durability:** `width_accepts_a_typed_value`,
  `width_typed_value_works_mid_two_point_pick`. 13 rect_tests pass.
- **Risk:** low — additive; a new click branch guarded by `rect_sub`. Build green.
- **Status:** implemented, builds green, awaiting owner verification.

---

## Entry 018 — RECTANGLE: corner style is per-command (latest wins); only width persists

- **Date:** 2026-07-09
- **Area:** `cad_app/src/app.rs` — Fillet/Chamfer handlers, `rect_settings_tag`,
  `SetTool(Rectangle)` start, global Esc handler, `rect_tests`.
- **Owner rule (supersedes #016's independent-persistence):** keeping both a
  fillet and a chamfer value was confusing (especially with Dimension). New
  model:
  - Setting fillet **clears** chamfer and vice-versa — only the LATEST corner
    style is active; Dimension follows it.
  - A **fresh** `rectangle` command (re-run) and Esc reset fillet/chamfer to 0.
    Only pen **width** persists across commands.
  - The pill tag shows only the active corner value (no `*`), plus width. So a
    fresh command shows just `<w=…>` (if set); the fillet/chamfer value appears
    only within the same command after it's set.
- **Durability:** replaced the persist-independently test with
  `latest_corner_style_wins_and_clears_the_other` and
  `fresh_command_resets_corner_but_keeps_width`. 11 rect_tests pass.
- **Risk:** low — state-lifetime + display; geometry untouched. Build green.
- **Status:** implemented, builds green, awaiting owner verification.

---

## Entry 017 — RECTANGLE: sub-command entry no longer traps Esc / restart

- **Date:** 2026-07-09
- **Area:** `cad_app/src/app.rs` — global Esc handler, the `SetTool(Rectangle)`
  start, and the `run_command` rectangle value-entry block.
- **Bug (owner):** selecting Width then pressing Esc left `rect_sub == Width`; the
  tool exited but the entry lingered, so re-running `rectangle` started stuck
  "enter line width". Worse, typing `rectangle` to escape was itself *eaten* as a
  bad width value (the value-entry `return`ed on any input).
- **Fixes:**
  1. Esc now clears `rect_sub` + `rect_dim` (persisted style stays).
  2. `SetTool(Rectangle)` (fresh command) clears `rect_sub` + `rect_dim`.
  3. A recognized command verb typed mid-entry (parses via
     `cad_kernel::parser`, not a number/`x,y`) abandons the sub-command and
     dispatches normally, instead of being trapped as a bad value.
- **Durability:** `restarting_command_clears_pending_subcommand`; 10 rect_tests
  pass.
- **Risk:** low — cancel/dispatch paths; covered by the test. Build green.
- **Status:** implemented, builds green, awaiting owner verification.

---

## Entry 016 — RECTANGLE: fillet + chamfer values persist independently; Dimension is two-click

- **Date:** 2026-07-09
- **Area:** `cad_app/src/app.rs` — corner storage refactor (new `RectMode`
  enum; `rect_fillet` / `rect_cham` fields replace the single `rect_corner`),
  `rect_geom`, Fillet/Chamfer handlers, `rect_settings_tag`, `rect_set_prompt`,
  `try_finalise` rectangle arms, the rubber-band preview, and `rect_tests`.
- **Bug (owner dump):** the corner was one enum (`Fillet(r)` OR `Chamfer(d1,d2)`),
  so setting a chamfer wiped the fillet radius and vice-versa. Fix: store the
  fillet radius and the chamfer distances in SEPARATE persistent fields, with a
  `rect_mode` flag selecting which is applied. Setting one keeps the other's
  value. The pill tag now lists both (`<r=5*, d1=20, d2=30, w=2>`); `*` marks
  the active mode.
- **Request:** Dimension should be **two clicks** — first click = anchor, then a
  ghost preview, second click chooses the direction. Implemented: DimWid no
  longer commits on entry; the locked L×W is drawn on the SECOND corner, mirrored
  into the quadrant of that click; the rubber-band preview mirrors L×W into the
  cursor's quadrant so direction is visible. One-shot (clears the lock on draw).
- **Durability:** added `fillet_and_chamfer_values_persist_independently`;
  9 rect_tests pass.
- **Risk:** low–moderate — state refactor + finalize/preview change; covered by
  tests. Build green.
- **Status:** implemented, builds green, awaiting owner verification.

---

## Entry 015 — RECTANGLE: sub-command keyword no longer trapped; show current values

- **Date:** 2026-07-09
- **Area:** `cad_app/src/app.rs` — the `run_command` rectangle sub-command block,
  `rect_set_prompt` (+ new `rect_settings_tag`), the canvas-click first-corner
  path, and the four rectangle prompt-set sites.
- **Bugs (owner dump):**
  1. **Keyword eaten as a value.** The value-entry match ran BEFORE the keyword
     match, so typing `w` (Width) while a fillet radius was pending was parsed
     as the radius → "enter a fillet radius". Root cause of "select width, asks
     for fillet radius / select fillet but chamfer runs". Fix: the sub-command
     KEYWORD check now runs FIRST and always (re)starts that sub-command, even
     mid-entry — nothing is trapped.
  2. **Stuck entry across draws.** Clicking corners left `rect_sub` in its
     value-entry state, so the next keyword was mis-read. Fix: placing the first
     corner clears `rect_sub`.
- **Request:** show the persisted values in the live prompt so the user knows
  what's active. Added `rect_settings_tag()` → e.g. `  <r=0.3, w=2>` on the
  base corner prompt (zeros omitted), and each value-entry prompt now shows its
  current default (`<r=…>`, `<d1=…>`, `<d2=…>`, `<w=…>`, `<length=…>`). All four
  rectangle prompt-set sites (tool-start, undo, W×H finish, click) route through
  `rect_set_prompt` so the tag is always current.
- **Risk:** low — reordering + display only; geometry untouched. Build green,
  7 rect_tests pass.
- **Status:** implemented, builds green, awaiting owner verification.

---

## Entry 014 — RECTANGLE: drop Fillet/Chamfer trim step (always apply)

- **Date:** 2026-07-09
- **Area:** `cad_app/src/app.rs` — `RectSub` enum, `rect_polyline_styled`
  signature, `rect_corner`/`rect_width` fields, the Fillet/Chamfer sub-command
  handlers, `rect_set_prompt`, and `rect_tests`.
- **Why:** the No-trim path from #013 produced a plain square (the agreed
  "square corners" semantics), which read as "no-trim doesn't function" in
  testing — a set fillet/chamfer with No-trim looked identical to an ordinary
  rectangle. Owner decision: **drop the Trim / No-trim question entirely** —
  Fillet/Chamfer always apply (AutoCAD RECTANG, where a set radius always
  rounds).
- **Changes:**
  - Removed `RectSub::FilletTrim` / `RectSub::ChamferTrim` and the `rect_trim`
    field. Fillet: radius → applies immediately (0 = back to sharp). Chamfer:
    d1 → d2 → applies immediately (both 0 = sharp).
  - `rect_polyline_styled(a, b, corner, width)` — dropped the `trim` param; the
    match guards now round/cut whenever the radius/distance is non-zero.
  - Removed the `[Trim / Notrim]` pill prompts.
  - Tests updated: dropped the two no-trim tests; `fillet`/`chamfer` sub-command
    tests now assert the style is set straight after the value. 7 rect_tests
    pass (43/43 filtered set green).
- **Risk:** low — narrows an existing feature; geometry builder unchanged except
  the guard. Build green.
- **Status:** implemented, builds green, tests pass, awaiting owner verification.
- **Note:** supersedes the Trim/No-trim parts of #013 below.

---

## Entry 013 — RECTANGLE: live-prompt glyph + sub-commands (Dimension / Fillet / Chamfer / Width)

> **Superseded in part by #014** — the Trim / No-trim step described below was
> removed; Fillet/Chamfer now always apply.

- **Date:** 2026-07-09
- **Area:** `cad_app/src/app.rs` — new `RectCorner` / `RectSub` enums, five
  `rect_*` app fields, `rect_polyline_styled()` geometry builder, `rect_geom` /
  `rect_preview_pts` / `rect_set_prompt` methods, `run_command` rectangle
  sub-command block, `try_finalise` + typed-W×H commit paths, the rubber-band
  preview, `current_hint` rectangle arms, `command_icon` glyph alias,
  `supersede_active_command` reset. Removed the now-unused `rect_polyline`.
- **Requests (owner, from the pill screenshot):**
  1. **Glyph missing** in the pill — `command_icon("rect")` probed `draw.rect`
     but the registry key is `draw.rectangle`. Added a `"rect"|"rectangle"`
     alias (same pattern as `dim`) → the rectangle glyph now renders.
  2. **Remove "Esc cancels"** from the rectangle prompt.
  3. **Sub-commands** selectable *before the first corner*, adjusting a value:
     - **Dimension** → length + width (locks L×W; also available *after* the
       first corner, per spec).
     - **Fillet** → radius, then Trim / Notrim (rounds the corners).
     - **Chamfer** → d1, d2, then Trim / Notrim (cuts the corners).
     - **Width** → constant pen width (polyline width) for the outline.
     After the first corner only **Dimension** is offered.
- **Geometry:** `rect_polyline_styled` emits one CLOSED polyline — Square = 4
  sharp verts; Fillet(trim) = 8 verts with a `tan(22.5°)` bulge per corner
  (quarter-circle); Chamfer(trim) = 8 straight verts; Width = per-segment
  `(w,w)`. **No-trim = plain square** (owner decision: value remembered, not
  applied) so the result is always a single clean polyline. The rubber-band
  preview samples the styled outline (arcs included) and honours the Dimension
  lock.
- **State:** corner STYLE + pen width persist across rectangles (AutoCAD RECTANG
  memory); the Dimension lock is one-shot; `supersede` clears the in-progress
  sub-command + lock but keeps the style. The sub-command block runs before the
  `supersede` call in `run_command` and returns on match, so value entry
  survives across turns.
- **Durability:** `#[cfg(test)] mod rect_tests` — 8 tests pinning the geometry
  (square / fillet-arcs / chamfer / no-trim-square / width) and the state
  machine (fillet, dimension-lock, notrim). All pass; full suite 43/43.
- **Known-minor:** the yellow canvas HUD hint (top-left overlay) still shows the
  base corner text during sub-command entry — the authoritative pill is correct.
  Flagged for a follow-up if the owner wants them in lock-step.
- **Risk:** moderate — new tool-state + geometry; covered by the new tests +
  owner in-app verification. Build green.
- **Status:** implemented, builds green, tests pass, awaiting owner verification.

---

## Entry 012 — CIRCLE: radius/diameter prompt says both "click OR type" are live

- **Date:** 2026-07-09
- **Area:** `cad_app/src/app.rs` — `flow_prompt()`, the `CircleStep::Radius`
  and `CircleStep::Diameter` step text only.
- **Request (owner):** at the radius / diameter step both input methods should
  be active at the same time, AutoCAD-style — click a point to take the picked
  distance, or type a value; no mode to choose.
- **Finding:** the behaviour was **already implemented** — the click path
  (`flow_input_point` → `CircleStep::Radius(c) => (p-c).len()`) and the typed
  path (`flow_input_text` → `low.parse::<f64>()`) are both live, and a bare
  number is excluded from `flow_input_is_command_switch` so it stays with the
  flow. The only gap was the **prompt wording**: it read
  `"circle: click point on circle"` / `"click point across diameter"`, which
  looked click-only.
- **Change:** reworded the two step prompts to
  `"circle: click a point or type radius  or [Diameter]"` (and the `<r=…,
  Enter=default>` variant) and `"circle: click a point or type diameter"`.
  No functional/flow logic touched.
- **Risk:** minimal — display string only; both code paths were already tested
  by the existing `circle_flow_tests`.
- **Status:** implemented, builds green, awaiting owner in-app verification.

---

## Entry 011 — CIRCLE: live-prompt blink, method persistence + defaults, radius default

- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — circle flow (`circle_flow_start`,
  `flow_input_text`, `flow_prompt`, `flow_finish_circle`), the empty-Enter
  cascade, the `any_edit_active` prompt guard, and the command-bar pill (UI).
- **Bugs / requests (owner):**
  1. Circle live prompt **blinked** blank — the per-frame `any_edit_active`
     guard listed `self.tool` + modify states but NOT `cmd_flow` (flows run with
     `tool == None`), so it wiped the prompt every frame. Fixed by adding
     `cmd_flow` / `zoom_state` / `var_set_pending` to the guard.
  2. Chip **glyph missing** — `icon_for` had no `draw.circle`/`draw.arc` (UI gap,
     never present). Added both.
  3. **Method row on every step + current in accent** — pill now appends
     `[CR/3P/2P/TTR]` on all circle steps; `circle_method_key` returns the chip
     code (`cr`/`3p`/`2p`/`ttr`) so the current method renders in accent.
  4. **Last-used method as default (typed/chip paths):** a general method-switch
     in `flow_input_text` writes `command_method["circle"]` (the flyout already
     did) → rail glyph follows; and `circle_flow_start` now STARTS in
     `command_method`'s method (typing `circle` honours the default, not always
     CR).
  5. **Last radius as default:** `last_circle_radius` saved on finish; radius
     step shows `<r=…, Enter=default>`; empty Enter accepts it — handler placed
     BEFORE `feed_first_point_from_last` (which otherwise fed the centre as the
     radius point → r=0 → "Enter exits the command").
- **Durability:** added `#[cfg(test)] mod circle_flow_tests` (3 tests) locking
  method persistence, typed-start-in-last-method, and radius-remembered — these
  fail `cargo test` if the behaviours regress. First regression-locked rules in
  the app.
- **Risk:** low–moderate; command-flow logic, covered by the new tests + owner
  in-app verification (confirmed working).
- **Status:** implemented, verified by owner, ready to push.

---

## Entry 010 — rail/palette command cancels the active drawing tool

- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — `execute` (UI command dispatch for rails +
  command palette) and `supersede_active_command` (added PLINE sub-mode reset).
- **Problem (owner):** with PLINE active, clicking the **Arc** glyph on the Draw
  rail was read as PLINE's `arc` sub-mode (switch to arc segments) instead of
  cancelling PLINE and starting the standalone ARC command.
- **Root cause:** the pline tool intercepts its sub-command keywords (`a`/`arc`,
  `l`/`line`, `c`/`w`/`u`) in `run_command` BEFORE the parser/supersede. A rail
  glyph dispatches through `execute → dispatch_base → run_command("arc")`, so the
  keyword collides with the sub-command and is swallowed. Typed vs clicked can't
  be told apart inside `run_command` (both are just the string "arc").
- **Fix:** `execute` (the UI entry — rails + palette, NOT typed input) now calls
  `supersede_active_command()` first, so a clicked command cancels the active
  drawing tool (tool + pending + pline sub-mode reset) before dispatch — the
  keyword then reaches the parser as a fresh command. Also extended
  `supersede_active_command` to reset PLINE `pline_mode/arc_sub/dir_override/
  width_cap` so a cancelled pline restarts clean.
- **Follow-up (owner):** the supersede must **keep** an in-progress PLINE/SPLINE
  draft, not discard it — switching commands should commit what's drawn as an
  OPEN dobject (like Esc), then start the new command. Added
  `self.commit_active_draw()` at the top of `supersede_active_command` (before
  the tool/pending reset). This also improves the TYPED switch path (#002): a
  new command typed mid-pline now reliably keeps the draft.
- **Scope:** covers rail icons + command palette. **Menus** invoke
  `run_command` directly (not `execute`), so a Draw-menu ▸ Arc while pline is
  active still switches sub-mode — separate follow-up if wanted. Typed sub-
  commands mid-command are unchanged (still interpreted by the active tool).
- **Risk:** low. `supersede_active_command` early-returns when nothing is
  active, so UI commands with no drawing in progress (and pickfirst selections)
  are unaffected.
- **Verification:** `cargo build` green; owner to verify (pline active → click
  Arc glyph = pline cancelled, ARC starts; a rail command with nothing active
  still works; select→Move from rail still uses the selection).
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 009 — PLINE: Close ends the command (exit to idle)

- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — the PLINE `c`/`close` handler in
  `run_command`, and the click-on-first-vertex auto-close in the canvas click
  handler.
- **Problem (owner):** after Close, the PLINE tool stayed active, so the next
  clicks began a NEW polyline. Owner wants Close to **end the command** and
  return to the idle prompt (AutoCAD behaviour).
- **Fix:** on a successful Close (typed `c`/`close` OR auto-close by clicking
  the first vertex), after committing the closed polyline set `self.tool =
  Tool::None` and `clear_prompt()` so the app returns to idle. Previously both
  paths called `update_pline_prompt()` (kept the tool armed).
- **Scope:** does NOT change the open-finish (Enter) path — only Close. If the
  owner wants Enter-finish to exit too, that's a follow-up. LINE's Close still
  keeps its tool active (its own `line_close_chain`, #005); can be aligned on
  request.
- **Risk:** low. Only the two close paths now exit instead of re-prompting.
- **Verification:** `cargo build` green; owner to verify (pline → vertices →
  `c` or click first vertex → tool exits, pill idle; a new command starts clean).
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 008 — PLINE width strip: closed-corner mitre + hairline floor (UI/render)

- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — `fill_width_strip` (+ its two callers). This
  is app-layer RENDER code, not the command engine — logged here only because it
  finishes the PLINE-width thread from #007.
- **Problems (owner, after #007):** (1) a closed width-polyline closes but shows
  a **broken/notched corner at the close point**; (2) with **mixed widths where
  one segment is 0**, that 0-width segment **disappears** ("close removes it").
- **Root causes:** `fill_width_strip` treated the centerline as an OPEN path —
  the shared close vertex `v0` (first == last centerline point) got two
  butt-caps instead of a mitre. And a 0 width produced a zero-height quad =
  invisible.
- **Fix:** (1) pass `closed` through; when closed, mitre/bevel the join at `v0`
  using the closing segment → first segment, same logic as any interior vertex
  (the live-preview caller passes `false`, `draw_polyline_widths` passes
  `p.closed`). (2) Floor the half-width at ~1px (`min_h = 0.5/scale`) so a
  0-width segment renders as a hairline instead of vanishing.
- **Risk:** low. Open polylines unchanged; the closed branch only adds a joint
  at the wrap vertex; the hairline floor only affects sub-pixel widths.
- **Verification:** `cargo build` green; owner to verify (closed width-polyline
  has a clean close corner; a 0-width segment in a mixed run shows as a thin
  line).
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 007 — PLINE: closed polyline with a width draws its closing edge

- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — `drain_pline_pending` (per-segment width
  construction).
- **Problem (owner):** a closed polyline drawn WITH a width doesn't render the
  segment connecting the last vertex back to the first (Close "doesn't close",
  by click or type) — even though the dobject is stored `closed = true`.
- **Root cause:** width data, not render logic. `pending_widths` is pushed only
  for interactively-drawn segments (the click handler guards on a non-empty
  pending), so an N-vertex polyline captures N-1 widths — the closing segment
  has none. `drain_pline_pending` builds `seg_count = N` widths for a closed
  polyline, so the closing segment fell to `unwrap_or((0,0))` → width 0. With a
  non-zero width elsewhere the polyline renders via the width-strip path
  (`draw_polyline_widths`), where a zero-width closing strip is invisible.
  (Thin polylines escaped it: all-zero widths get cleared and they render via
  the closed-aware `polyline_tessellated_screen_pts`.)
- **Fix:** the closing segment inherits `self.pline_next_width` (the sticky
  current width) instead of 0, so its strip matches the rest of the run.
- **Risk:** low. Only changes the closing segment's width fallback for closed
  polylines; open polylines and thin closed polylines are unaffected.
- **Verification:** `cargo build` green; owner to verify (set a pline width,
  draw ≥3 vertices, Close → the closing edge renders at the same width; thin
  closed polylines still close).
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 006 — PLINE: Close (and other keywords) work with a width pending

- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — `run_command`, the PLINE `pline_width_cap`
  state machine (`AwaitingEnd` arm).
- **Problem (owner):** PLINE `Close` "only works when the width is 0" — i.e. once
  you set a width, Close stops closing.
- **Root cause:** the width entry runs BEFORE the pline sub-command match. In
  `AwaitingStart`, a non-numeric token (like `c`) cancels the entry and falls
  through to the sub-command match (Close runs). In `AwaitingEnd`, the `else`
  branch finalised the width and **returned**, swallowing the keyword — so `c`/
  Close never reached the close handler once a width was mid-entry.
- **Fix:** in `AwaitingEnd`, split the cases: empty (Enter = same) and a numeric
  end both finalise and `return` as before; a non-numeric token finalises the
  width with `end = start` and **falls through** (no return) so the keyword
  (Close, Arc, …) runs. Now consistent with `AwaitingStart`.
- **Scope:** display/labels unchanged; purely the swallow-vs-fall-through
  behaviour of a pending width entry. No geometry math changed.
- **Risk:** low. Only affects input arriving while a width entry is pending; the
  normal number/Enter paths are unchanged.
- **Verification:** `cargo build` green; owner to verify (set a pline width via
  `w`, then `c`/Close closes the run; typing a number or Enter still sets the
  end width as before).
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 005 — LINE: advancing prompt + working Close / Undo

- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — `current_hint` (LINE text), the canvas
  click handler, `run_command` (Close intercept), `command_internal_undo`
  (LINE branch), new `line_chain_start` field + `line_close_chain`, and the
  SetTool / Esc / supersede resets.
- **Problem (owner, pill pass — LINE):** the pill was stuck on "click first
  point" for every click, and there were no Close/Undo sub-commands. Wanted:
  first click → "click first point"; thereafter → "click next point" with
  **[Close] [Undo]**.
- **Fixes:**
  1. **Advancing prompt:** the click handler now re-sets the live prompt from
     `current_hint(tool, …, pending.len())` after each click, so LINE shows
     "first point" only for the first click and "next point …" after. (Applies
     to the other count-based draw tools too; Polyline keeps its own prompt.)
  2. **Wording + clickable sub-commands:** `(Tool::Line, _)` hint is now
     `"line: click next point  or [Close/Undo]"`; the pill renders
     `[Close/Undo]` as clickable keywords.
  3. **Undo:** already handled by `command_internal_undo` (removes the last
     segment, restores the anchor); now also refreshes the prompt.
  4. **Close (new):** LINE commits each segment as its own dobject and keeps
     only the current anchor in `pending`, so the chain's first point was lost.
     Added `line_chain_start: Option<Vec2>` (set on the first click) and
     `line_close_chain`, which draws last→start and ends the run (tool stays
     active for a fresh line, like PLINE Close). Requires ≥2 committed
     segments. `c`/`close` is intercepted while `tool == Tool::Line` (before the
     parser, so it doesn't hit the global Copy). `line_chain_start` is cleared
     on SetTool(Line), Esc, supersede, and undo-of-first-point.
- **Risk:** low–moderate. New field is draw-only and reset on every command
  boundary; Close is guarded (≥2 segments, non-degenerate).
- **Verification:** `cargo build` green; owner to verify (LINE: first click =
  "first point", next = "next point [Close/Undo]"; draw ≥2 segments then Close
  = closed loop; Undo removes last segment and prompt tracks; Esc/new command
  clears cleanly).
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 004 — a command switch cancels an armed-but-undrawn flow

- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — the `cmd_flow` intercept in `run_command`
  + new classifier `flow_input_is_command_switch`.
- **Problem (owner dump):** start CIRCLE but don't draw it, then pick another
  glyph (or type another command). The circle didn't cancel — the tool only
  switched *after* a circle was actually drawn.
- **Root cause:** while `cmd_flow` is active, `run_command` routes **every**
  input to `flow_input_text` and returns — so `pline`/`line`/`arc`/… typed or
  clicked mid-flow were fed to the circle flow as (invalid) point replies, never
  dispatched. The flow only released on completion (draw) or Esc. (#003 fixed
  the reverse direction — a new flow cancelling a prior command — but not a new
  command cancelling a live flow.)
- **Fix:** before feeding input to the flow, classify it. `flow_input_is_command_switch`
  returns true only when the input is NOT a flow reply (snap override, `x,y`
  coordinate, bare radius/diameter number, or a circle sub-option keyword
  `3P/2P/T/Ttr/D/Diameter`) AND the parser recognizes it as a command. On a
  switch, `flow_cancel()` ends the flow and the input falls through to normal
  dispatch (where #002's supersede also runs). Replies still stay with the flow.
- **Covers:** typed commands and rail/menu glyphs (both call `run_command`).
  Zoom rail is unaffected (doesn't call `run_command`; stays transparent).
- **Risk:** low. The classifier excludes every input `flow_input_text` accepts,
  so no legitimate circle reply is misread as a switch.
- **Verification:** `cargo build` green; owner to verify (CIRCLE armed, no draw
  → click another glyph = circle cancels, new command starts; typing `x,y`, a
  radius, or `D`/`3P`/`2P`/`Ttr` mid-circle still drives the circle).
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 003 — CIRCLE (and other early-return flows) also supersede

- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — `circle_flow_start` (supersede call) +
  the command-bar pill chip selection (UI, `command_bar_body`).
- **Problem (owner dump):** run `dim`, then click the CIRCLE glyph. The circle
  draws correctly, but the pill still shows the **DIM** glyph + name, with
  circle's sub-prompt beside it. Session dump: `CMD "circle" → SetTool(Circle)`
  followed by `CLICK … tool=Dim` — the tool never changed.
- **Root cause:** `circle` is an **early-return intercept** in `run_command`
  (`circle_flow_start()`, returns before the parser dispatch), so `#002`'s
  `supersede_active_command()` at the dispatch point was skipped — `Tool::Dim`
  lingered. Separately, CIRCLE runs via `cmd_flow`, not `self.tool`, so even
  after clearing the tool the pill chip had no way to know CIRCLE was running
  (it would fall back to the prompt's first word, "Specify").
- **Fix (two parts):**
  1. **Command-line (this log's scope):** call `self.supersede_active_command()`
     at the top of `circle_flow_start`, mirroring the dispatch-point call, so a
     new CIRCLE cancels the prior command.
  2. **UI (command bar):** add a `cmd_flow` branch to the pill chip — when a
     flow command owns the command line, show its name/glyph (CIRCLE) instead
     of the prompt's leading token.
- **Remaining early-return command of the same class:** `pedit` (`pedit_start`,
  also an early-return intercept). Not touched yet — it needs its own
  supersede + a pill-label path (pedit uses `pedit_state`, not `cmd_flow`).
  ZOOM is also early-return but stays transparent by design (#002). Flagged for
  a follow-up if the owner wants it.
- **Risk:** low. `supersede_active_command` early-returns when nothing is
  running, so a first/fresh CIRCLE is unaffected; the chip branch is display-only.
- **Verification:** `cargo build` green; owner to verify in-app (dim → CIRCLE
  glyph = dim cancelled, pill reads CIRCLE; fresh CIRCLE still works).
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 002 — new command cancels ANY running command (extends #001)

- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — new method `supersede_active_command`,
  called from `run_command` immediately before the parser dispatch `match
  parsed { … }` (replacing #001's inline draw/dim-only reset).
- **Trigger (owner):** confirmed the intended model — *starting any new
  command (typed, menu, or rail glyph) cancels the command that was running and
  shows the fresh one in the pill.* #001 only cancelled a lingering **draw/dim**
  tool, so a running **modify** op (offset/move/trim/…) still lingered
  underneath the new command (the "two ops co-armed" gap).
- **Fix:** `supersede_active_command` cancels the full set of interactive
  command-mode state on a new command: draw/dim/text tool + draft buffers, and
  every modify state machine (`move/copy/paste/rotate/scale/mirror/matchprops/
  offset/dist/lengthen/break/align/fillet/chamfer/stretch/trim/extend`) with
  their companion flags, plus an active selection **session** via
  `cancel_selection`. It early-returns when nothing is running, so a bare
  pickfirst selection (`select` → `move`) is left intact. Mirrors the Esc reset
  for these same fields, minus the dialog/hatch/block/file teardown and the
  per-op history spam.
- **Rail coverage:** the Dimension rail and the left Draw/Modify rails invoke
  commands through `run_command`, so they now get this for free. The **Zoom
  rail** is intentionally excluded — it calls the view methods directly
  (`zoom_extents` / `zoom_start` / `zoom_previous`), never `run_command`, so a
  zoom stays **transparent** and does not cancel the running command (owner
  decision 2026-07-08, matches CAD convention).
- **Transparency guard:** the call is skipped for `Command::SnapOverride`
  (PER/TAN — mid-pick), matching the existing pline/spline commit guard on the
  line above. ZOOM/pedit/flow/var never reach the dispatch (they intercept and
  return earlier).
- **Risk:** low–moderate. Touches many `*_state` fields, but each reset is the
  exact one Esc already performs; the early-return keeps it inert unless a
  command is genuinely active.
- **Verification:** `cargo build` green; owner to verify in-app (run offset →
  click a Dim glyph = OFFSET cancelled, DIM shown; run any modify op → type a
  new command = old op gone; select → move still uses the selection; zoom mid-
  command leaves the command running).
- **Status:** implemented, local — awaiting owner in-app verification.

---

## Entry 001 — new command supersedes a lingering draw/dim tool mode

> **Superseded by #002** (extended from draw/dim-only to all commands). Kept
> for history.


- **Date:** 2026-07-08
- **Area:** `cad_app/src/app.rs` — `run_command`, just before the parser
  dispatch `match parsed { … }`.
- **Problem (owner-reported #1):** run `dim`, then type `offset`. Offset runs
  correctly, but the command-bar pill keeps showing the **DIM** glyph + name.
- **Root cause:** the pill's chip is derived from `self.tool`
  (`tool_chip(self.tool)`, app.rs ~11816). `self.tool` is a persistent field
  that only the draw/dim tools set and clear. `dim` sets `self.tool =
  Tool::Dim`; `offset` runs through its own `offset_state` and **never touches
  `self.tool`**. There was no "starting a new command cancels the previous
  command's mode" step, so `Tool::Dim` stayed armed and the chip kept painting
  DIM in front of offset's live prompt.
- **Fix:** immediately before `match parsed`, when the parse succeeded and the
  command is not a transparent snap override (PER/TAN/…), clear the lingering
  draw/dim tool state: `self.tool = Tool::None`, `self.dim_draft =
  DimDraftState::Off`, and clear the draw `pending*` buffers. This is safe
  because every active command mode already intercepts its own input and
  returns *above* this point — so reaching the dispatch means a genuinely new
  top-level command. Draw→draw / re-`dim` still work: the `SetTool` / `Dim`
  arms re-set `self.tool` right after. Snap overrides are excluded because they
  are mid-pick, not new commands. Pline/spline in-progress drafts are already
  committed just above (existing `commit_active_draw`), so nothing drawn is
  lost.
- **Scope / deliberately NOT changed:** this clears only the draw/dim tool
  state. Two *modify* ops being co-armed (e.g. `move` still waiting when
  `offset` starts) is a separate latent class — the pill is correct in that
  case (`self.tool` is `None`), so it's left for a future, separately-logged
  edit rather than a blind reset of every `*_state`. Owner-reported #3 (ZOOM
  greedily consuming a following command instead of handing off) is a
  different mechanism in `zoom_input_text` and is also not touched here.
- **Risk:** low. Behaviour change is confined to the moment a new,
  successfully-parsed command starts; the reset mirrors what Esc already does
  for these same fields.
- **Verification:** `cargo build` green; owner to verify in-app (dim → offset
  shows OFFSET in the pill; re-running dim still arms dim; line/pline draw
  unaffected).
- **Status:** implemented, local — awaiting owner in-app verification.
