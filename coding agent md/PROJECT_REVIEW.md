# PROJECT REVIEW — RUST-AutoRASM (for an incoming AI agent)

> **2026-08-06 (b) — PUSHED (Layer multi-select + specs-rail current-spec model)**
> to `HSI-Lighting/RUST-AutoRASM` (branch `windows-ui-session-2026-06-20`).
> - **Layer multi-select** (`LAYER_MENU`): `layer_selection: Vec<LayerId>` +
>   `layer_sel_anchor`. Row-click modifiers — plain=replace, Shift=range (anchor→id
>   in sorted order), Ctrl/Cmd=toggle one, Alt=remove one, Shift+End/Home=extend to
>   last/first. Batch status ops (on/off, freeze, lock, plot, linetype, width) apply
>   to ALL selected; the CURRENT layer can't be turned OFF or FROZEN (skipped +
>   message). Set-current/delete act on the anchor. ⚠ Modifier combos verified only
>   by code (Ctrl/Shift unreliable via remote input) — owner to keyboard-test.
> - **Specs-rail = CURRENT spec, not the layer** (the big fix): the linetype & width
>   rails used to EDIT the active layer (wrong); now they set `doc.current_linetype`
>   / `doc.current_lineweight` for NEW dobjects, like colour (`current_color`) — the
>   rail never changes the layer.
> - **Linetype ByLayer**: `LinetypeTable::BYLAYER` sentinel (`u32::MAX`; no ByLayer
>   variant on the u32 id) — resolved to the layer's linetype in `stamp_current_style`.
>   All three rails (colour/linetype/width) now DEFAULT to by-layer and show the
>   resolved value + "(B.L)": "ACI 1 (B.L)" · "Contin (B.L)" · "0.10 (B.L)".
> - **Rail polish**: dropdown shows real dash-pattern previews per linetype; current
>   row = ACCENT colour; box = `[preview] [compact name]` (name ≤6 letters,
>   parenthetical→first letter e.g. "Dot(S)"); linetype & pen previews equal length;
>   **default lineweight = 0.10 mm** (was 0.00) in the rail.
> - Verified in-app each step (computer-use).

> **2026-08-06 — PUSHED (Layer list viewport — whole-row, no clip)** to
> `HSI-Lighting/RUST-AutoRASM` (branch `windows-ui-session-2026-06-20`). Fixes the
> owner-reported bug where the last layer row was **clipped / spilled outside** the
> dialog at intermediate resize heights. See `LAYER_MENU.md §2`:
> - **Root cause:** the list viewport was a multiple of the **22px row BAND**, but
>   egui inserts `item_spacing.y` (~3px) between rows → true per-row **PITCH = 25px**.
>   A viewport of N×22 fell mid-row and clipped the last one.
> - **Fix:** `ROW_PITCH` (band + separator) is the single source of truth; egui's
>   inter-row spacing is zeroed and the 3px separator is drawn manually, so pitch is
>   exactly 25. `viewport_h = floor((client − 24)/ROW_PITCH) × ROW_PITCH` (from the
>   live client area) → always ends on a whole-row boundary, ≥24px bottom gap by
>   construction. No filler spacer (that made content == window and egui refused to
>   shrink → snap-back). Window id → `_v3` (dropped stale persisted size).
> - ⚠ **Owner to CONFIRM live resize** — I could not reliably drag-resize remotely
>   (the OS kept maximizing the window / re-using a persisted size), so the whole-
>   row + ≥24px-gap + free-shrink behavior needs a real drag test on the owner's
>   machine. If it still snaps/hugs, the egui Resize content-vs-size interaction may
>   need a different construction (e.g. measured window height).

> **2026-08-05 (c) — PUSHED (File/QAT glyphs → owner SVG art)** to
> `HSI-Lighting/RUST-AutoRASM` (branch `windows-ui-session-2026-06-20`). The
> Quick-Access toolbar (above the category bar) now uses the owner's rasterised
> SVGs instead of the built-in line-art:
> - **New / Open / Save / Save As / Import** glyphs = owner SVGs (`layer_glyphs.rs`
>   `SVG_NEW/OPEN/SAVE/SAVEAS/IMPORT/EXPORT`), rasterised via resvg and blitted
>   **WHITE-tint** in `qat_button` (preserves the two-tone #C4C4C4/#34414B body +
>   cyan accent). Undo/Redo keep the built-in arrows. viewBoxes cropped so disks &
>   folders read a consistent size.
> - **QAT glyphs +15%** — glyph box 20px→23px (owner: looked small).
> - **Export** — no Export feature exists yet, so a **placeholder "Export" row was
>   added to the File menu after Import** (shows the export glyph, logs "coming
>   soon"); wire the real export later.
> - Designs went through 2 owner revisions (save 2 / save as 2 / new file 2 /
>   open file 3). Verified in-app each round (computer-use).
> - ⚠ **Open follow-ups:** (1) the **File dropdown menu** rows still use the muted
>   built-in line-art icons (only the QAT toolbar + the Export row use the SVGs) —
>   owner to decide whether to convert the whole menu. (2) Import/Export SVGs not
>   yet revised by the owner.

> **2026-08-05 (b) — PUSHED (Layer Manager: in-canvas, fixed height, scroll, opacity)**
> to `HSI-Lighting/RUST-AutoRASM` (branch `windows-ui-session-2026-06-20`). See
> `LAYER_MENU.md §2`:
> - **Opens INSIDE the canvas** (centred, clamped) — no longer over the rails /
>   category bar. **Default 360px, RESIZABLE**; the list FILLS the box so few layers
>   leave bottom padding (not a shrunk window). **Window Id bumped → `_v2`** to drop
>   the stale egui-persisted size that was overriding `default_size`.
> - **Whole-row viewport** (`max_height = floor((available−12)/22)×22`) → the last
>   row is never cropped and always has ≥12px bottom padding, at any resize height.
>   ⚠ Do NOT reserve the pad with an OUTER `add_space` spacer — it pins the height
>   and breaks grab-to-resize (learned the hard way).
> - **Opaque over the rails**: rail/command-bar drop-shadows are `Order::Middle`
>   (fall onto the canvas) and bled over the panel; fixed with
>   `ctx.move_to_top(resp.layer_id)` while hovered/dragged.
> - **Verified in-app** (computer-use): in-canvas open, fixed 360 box + padding,
>   opaque over the left rail. ⚠ **Owner to confirm resize-drag + crop-during-resize
>   locally** (remote drag testing was unreliable — the OS window kept maximizing).

> **2026-08-05 — PUSHED (kernel-mentor handoff coverage + Plot dialog positioning)**
> to `HSI-Lighting/RUST-AutoRASM` (branch `windows-ui-session-2026-06-20`).
> - **Kernel-mentor handoff now covers 100% of pushed kernel work.** Audited every
>   kernel-crate commit since the last kernel sync (`a4f91de`); found two gaps that
>   had shipped real `cad_kernel` geometry but were only in KERNEL_EDITS. New living
>   as-built docs (all wired into `MENTOR_HANDOFF_PROMPT_KERNEL_PLOT.md`):
>   `CAD_PLOT_PIPELINE.md` (plot model + pipeline + I/O), `KERNEL_SURFACE_ARRAY_
>   DIVMEASURE_LAYER.md` (mostly app-layer + arch Qs), `KERNEL_SURFACE_FILLET_
>   CHAMFER_OFFSET.md` (fillet/chamfer corner-selection + offset self-cross/spline).
> - **Plot dialog positioning (PLOT_MENU §2a/§2b):** main dialog opens at canvas
>   centre, **capped to canvas height + body scroll** so it never covers the
>   category bar (was overflowing up → rail showed through = "transparent"). Every
>   **sub-menu locks to its parent's top-left** via a **fresh egui window Id per
>   open** (`current_pos` did NOT override a remembered position — the real bug).
>   Form View color list → **12 rows**. ⚠ **Owner says still some confusion in the
>   sub-menu positioning — REVISIT** (owner: "we will comeback to this later").
> - **★ NEXT:** revisit the sub-menu positioning confusion with the owner.

> **2026-08-04 — PUSHED (plot-style editor + plot-dialog UX) `5be1f31..5a3227b`**
> to `HSI-Lighting/RUST-AutoRASM` — owner-verified in-app. See
> `PLOTSTYLE_EDITOR_MENU.md` + `PLOT_MENU.md §2`:
> - **Menu-stack (no menu-on-menu):** the Plot Style editor **replaces** the Plot
>   dialog (returns on close); Edit Lineweights / Load / Save .pst **replace** the
>   editor (return on close). Ladder rendered from the update loop so it survives
>   the editor hide.
> - **Editor height = FIXED/computed** (12 property rows + 24px below Fill style),
>   same for all 3 tabs, independent of the Plot dialog. ⚠ Do NOT measure content
>   to size it (a measure-and-pad version fed back and ran the window off-screen).
> - **Consistent positioning:** the Plot dialog + ALL its children (editor, ladder,
>   .pst, colour chart, preview) open **CENTERED on the canvas** (`pivot(CENTER)` +
>   `default_pos(canvas_screen_rect.center())`); movable after.
> - **Edit Lineweights** rebuilt with our DIALOG_STANDARD header + Close-× + Save
>   (Cancel removed). **Color swatch clickable** → ACI chart. **Save changes**
>   button on all tabs. ACI-picker collapse arrow removed. Dialogs movable.
> - **Verified in-app** via computer-use (centered dialogs, fixed height, no
>   runaway). ⚠ Known nicety: after a dialog is moved, egui remembers its position
>   (re-centers on a fresh session) — if the owner wants force-recenter-on-open,
>   that's a follow-up.
> - **★ NEXT (tomorrow):** continue from here per owner ("continue tom").

> **2026-08-04 — PUSHED (rails + specs rail)** to
> `HSI-Lighting/RUST-AutoRASM` — owner-verified. Rail/Specs-rail batch
> (`RAILS_MENU.md`, `SPECS_RAIL_MENU.md`):
> - **Specs-rail Layer box** — added the **Plot/no-plot toggle** (order
>   On·Frz·Lck·Plot, `lyr_glyph_plot`); Plot sits **32px** from the ▼; box 208→252.
> - **Draw/Modify + Canvas (Zoom/Dim) rail grip** → **styled 3-row menu**
>   (`render_rail_grip_menu`): **Close rail · Add glyph · Reset**. Glyphs are the
>   **owner's SVGs** rasterised by resvg (`SVG_CLOSE/SVG_GLYPHPICK/SVG_RESET`),
>   tinted; Close 15% smaller, Add 15% bigger. **`+` header button removed** (Add
>   is in the menu). Canvas rails got a **`render_canvas_add_picker`** (add back
>   removed zoom/dim icons).
> - Rail glyph vertical spacing confirmed **6px** (r12 glyph in 30px band).

> **2026-08-04 — PUSHED (lock/freeze) `4f76faa..657f60e`** to
> `HSI-Lighting/RUST-AutoRASM` (branch `windows-ui-session-2026-06-20`) —
> owner-verified. **Layer lock/freeze semantics** (`LAYER_MENU.md §8b`):
> - **Lock** — objects stay **visible + printable** and **ARE selectable** (click
>   to inspect specs in the Inspector / Specs rail) but get **NO grips** and can't
>   be edited. Canvas **fade ~55%** toward the background (`lock_fade` /
>   `dobj_color32`); `cad_plot` prints locked layers at full strength.
> - **Freeze** — not visible / not printed / not selectable / not regenerated.
> - Selection filters on `is_visible` (locked selectable, frozen/hidden out);
>   grips/editing filter on `editable_grip_targets()` (locked out).
> - **Item 2 (edit selection ≠ change current) — verified already correct:** all
>   apply paths (Specs rail, Inspector, ACI wheel) edit only the selection; the
>   current defaults are untouched.

> **2026-08-04 — PUSHED `fe8b36a..ee847fa`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`) — owner-verified the PRINT/PLOT feature
> and authorised the push. This flushes the whole session's local backlog:
> - **PRINT/PLOT feature** end-to-end — kernel `plotstyle` (12 CTB props + table +
>   ladder), `cad_plot` PDF pipeline, RSM v12 + `.pst` I/O, the Plot Style editor,
>   and the Plot dialog.
> - **Plot dialog fixes** (owner rounds): mm/inch unit, paper dims in the dropdown,
>   rotated height label, Plot→Save→auto-open flow, **empty-PDF fix** (0-width
>   floor), **window clip** (only geometry inside the window plots), **linetype
>   dashes**, the **Print-preview window** (real output + Confirm) next to Pick
>   window, **lineweight accuracy** (0.00/Default → thin 0.1 mm, distinct from
>   0.25; explicit widths exact), and **smooth curve tessellation** (circles/arcs
>   no longer polygonal). `cad_plot` 15 tests pass.
> - **UI-mentor handoff** — `UI_MENTOR_HANDOFF_2026-08-04.md` + the 7 per-menu
>   as-built MDs + the paste prompt; two owner decisions recorded (rail name-tip
>   below the glyph; Specs-rail no-selection → current-* Phase 2).
> - Note for the kernel mentor: the plot treats "0.00"/Default as thin locally;
>   the kernel `DEFAULT_LINEWEIGHT_MM = 0.25` vs the UI's 0.00 is left to reconcile
>   app-wide. `mentor MD/` + `kernel mentor MD/` were NOT touched or pushed.

> **2026-08-04 — COMPLETE UI-MENTOR HANDOFF DOCUMENT (LOCAL, NOT PUSHED).** Built
> the single consolidated hand-off the owner asked for:
> **`UI_MENTOR_HANDOFF_2026-08-04.md`** — indexes every un-reconciled menu, its
> as-built `*_MENU.md`, its `*_MENTOR.md` spec, and a concise **delta list** per
> menu. Wrote the **6 missing per-menu as-built MDs**: `INSPECTOR_MENU.md`,
> `HATCH_MENU.md`, `RAILS_MENU.md` (Draw/Modify/Canvas), `MENUS_MENU.md`
> (dropdowns + method-access + palette), `SPECS_RAIL_MENU.md`,
> `POINT_STYLE_MENU.md`, `PLOTSTYLE_EDITOR_MENU.md` — plus the pre-existing
> `LAYER_/PLOT_/ARRAY_/DIVMEASURE_MENU.md`. As-built facts gathered by 6 read-only
> passes over `app.rs` + the mentor specs (no code changed — docs only).
> **Two owner-facing questions RESOLVED by owner 2026-08-04:** (1) Draw/Modify
> **rail name-tip = tooltip BELOW the glyph** (as-built confirmed final; mentor
> reconciles the spec to it); (2) **Specs-rail no-selection Linetype/Pen = do
> Phase 2** — reject editing the layer; the boxes set `current_linetype`/
> `current_lineweight` so only newly-drawn dobjects adopt them (mirror the Color
> box). The shipped as-built (edits active layer) is now a scheduled small fix.
> - **★ NEXT — (a) Specs-rail Phase 2** (small: change no-selection Linetype/Pen
>   write-path `active_layer.*` → `doc.current_*`; creation seam already reads
>   `current_*`). **(b) Resume plot work:** C-1b render the live drawing into the
>   Plot preview pane; close the **dimensions-in-plot** gap (cad_plot skips dims);
>   **sweep the Plot Style editor fields to the 24px `pp_box` standard** (the one
>   dialog still on stock egui widgets — handoff §9/§12). Then C-2 (printer/
>   presets/copies/upside-down).
>

> **2026-08-03 — SESSION END (LOCAL, NOT PUSHED) `825c8d7..6f47d5b`.** PRINT/PLOT
> feature built end-to-end, local commits only (owner verifies before any push;
> dokkandar/factory fetch-only). Landed this session:
> - **Section A — Plot Style Table editor** (CTB): kernel 12-prop `PlotStyle` +
>   table + ladder + serde (`1877560`); Form View + multi-select (`63ef9b8`);
>   File-menu entry (`c055809`); Table View + General + Edit-Lineweights
>   (`bd8a91f`); selection modifiers/keyboard (`6eea3d2`); `.pst` + RSM v12
>   persistence (`9d14cd6`).
> - **Section B — `cad_plot`** pipeline already existed (earlier); kernel model
>   expanded to feed it.
> - **Section C-1 — Plot dialog**: `plot`/`print`/Ctrl+P + File▸Plot… →
>   `cad_plot::plot` PDF (`29a25d3`); redesigned to the owner-approved two-column
>   UI (`1b7e631`/`c0caa2b`/`2665ec6`); fields matched to the Inspector 24px
>   `pp_box` standard (`311e44d`); **Window pick = rubber-band, no selection**
>   (`6f47d5b`).
> - **Docs:** per-menu as-built MDs `LAYER_MENU / PLOT_MENU / ARRAY_MENU /
>   DIVMEASURE_MENU.md` (`7ce4c9b`) — one MD per menu, update-in-place (memory
>   `feedback_autorasm_per_menu_md`). `cad_cli` non-exhaustive match fixed
>   (`013e195`) → `cargo build --workspace` green. KERNEL_EDITS #071 (plotstyle),
>   #072 (plot).
> - **★ FIRST TASK — COMPLETE UI-MENTOR HANDOFF DOCUMENT → ✅ DONE 2026-08-04.**
>   Delivered as `UI_MENTOR_HANDOFF_2026-08-04.md` + the 6 missing per-menu MDs
>   (see the 2026-08-04 banner above). Covered: Layer, Inspector, Hatch, the 3
>   rails, menu/method-access/palette, Specs rail, Point styles, Plot Style
>   editor, Plot dialog, Array, Divide/Measure, and the DIALOG_STANDARD 24px
>   `pp_box` field rule.
> - **THEN:** C-1b = render the live drawing into the Plot preview pane; close the
>   **dimensions-in-plot** gap (cad_plot skips dims); sweep the plotstyle editor
>   to the 24px `pp_box` standard. Then C-2 (printer/presets/copies/upside-down).
>


> **2026-08-03 — PUSHED `8e487fd..43d3321`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). Layer Manager owner-feedback rounds.
> - **Rename fixed**: the row type-ahead was consuming the first keystroke each
>   frame (ate the rename/search edit) — now off while a name is being edited or
>   any field owns focus. Double-click a name to rename works again.
> - **New layer** is created + selected but **not made current** (owner request).
> - **Base layer**: the built-in layer 0 now reads "Base layer" (set app-side at
>   seed; kernel default name "LAYER B" + layer-0 rename lock untouched).
> - **Width sync**: `Default` lineweight now shows **0.00** in BOTH the menu LWt
>   column and the Pen rail (was menu "0.25" vs rail "Default").
> - **Layout**: name column keeps ≥8px before the On glyph and clips overflow
>   (no overrun); toggle glyphs 15% smaller; Linetype rail 8px name→dash gap.
> - **Owner glyphs** (`svg2snip.py` → `layer_glyphs.rs`): lock/unlock un-reversed
>   (closed padlock = locked) and **greyed** `#93A1AC` to match no-plot/unfreeze;
>   frozen state = the standalone snowflake (`freeze.svg`), sized to the unfreeze
>   glyph. cad_app 121 tests. Owner: "all looks good."
>
> **2026-08-01 — PUSHED `678852b..4e710ea`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). Layer Manager + Specs-rail sync.
> - **Specs rail** (`specs_rail`, app.rs ~9901): Layer-box status glyphs now use
>   the owner-SVG textures (`blit_layer_glyph`, shared with the manager); the
>   Linetype + Line-width boxes now read AND write the **active layer's own**
>   `linetype`/`lineweight` in the no-selection case (was `doc.current_*`) so the
>   rail and the Layer Manager stay in sync.
> - **Layer Manager**: rows sorted alphabetically with layer 0 (LAYER B) pinned
>   top; type-ahead (hover rows + type a letter → jump/select/scroll); fixed width
>   but resizable height with a bounded scroll area (no partial rows); new layers
>   default to 0.00 width / Continuous / on / thawed / unlocked / plottable.
> - cad_app 121 tests. Owner iterating; near sign-off.
>
> **2026-08-01 — PUSHED `7c31a6c..11e930b`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). Layer Manager polish (KERNEL_EDITS
> #070 cont.). Glyphs now **rasterised at device resolution** (dpi-aware) so they
> read as crisp vectors; toolbar = paper-stack + big bottom-right badge (10%
> smaller, 12px apart, left-aligned with Name, hover-only bg); rows on/freeze/
> lock/plot + swatch 10% smaller, current check 20% smaller; header × 25% smaller;
> sticky column header + 8px to first row; fixed-width panel; search pill spans
> Linetype→LWt with a magnifier glyph; current-layer name centred+thin in the
> toolbar. Owner: "rest all OK." cad_app 121 tests. **NEAR DONE — pending final
> owner sign-off, then reconcile the spec doc.**
>
> **2026-08-01 — PUSHED `104cddf..b24b502`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). KERNEL_EDITS #070. **WIP — not
> owner-verified; resume next week.**
> - **LAYER MANAGER rebuild** (spec `mentor MD/LAYER_DIALOG_MENTOR.md`):
>   `render_layer_panel` replaced with an all-inline wide table (~672px) on a
>   custom `egui::Window` (own `#34414B` header + Close-×, no chevron/grip);
>   borderless hover-only toolbar (paper-stack + big badge) + 240px search; sticky
>   column header; rows = 21px owner glyphs + current cyan check in Status + white
>   names + swatch/code + linetype/lineweight samples; every cell edits in place.
>   New fields `layer_selected`, `layer_search`, `layer_glyph_tex`.
>   **Glyphs are rasterised with resvg** (egui's convex-fan path fill mangles
>   concave shapes) — `svg2snip.py` (in `coding agent md/`) → `layer_glyphs.rs`
>   snippets → `raster_layer_glyph`/`blit_layer_glyph`. Owner SVGs live in
>   `~/Desktop/autorasm logo/icons/` (`layer status rev2.svg` = toolbar).
> - **RESUME:** owner is mid-review of glyph legibility (size, badge size, lock
>   vs unlock, plot vs no-plot). Open Layers, confirm the latest pass, tune any
>   individual snippet (edit `svg2snip.py`, rerun, rebuild), then finish +
>   reconcile the spec doc + update memory `project_autorasm_layer_dialog`.
>
> **2026-08-01 — PUSHED `fa0ed9b..ed10183`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). KERNEL_EDITS #069.
> - **HATCH boundary hover-highlight**: while a boundary INPUT method is armed,
>   the boundary under the cursor lights up (pulsing accent outline) so the user
>   sees what a click will designate — Select → the dobject under the cursor;
>   Pick point → the smallest enclosing closed region + islands.
>   `render_hatch_hover_highlight` (next to the live preview); armed flags added
>   to `pulse_animation_active`. cad_app 121 tests.
>
> **2026-07-31 — PUSHED `33a6c8e..2dc39a3`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). KERNEL_EDITS #067 + #068.
> - **ERASE prompt** trimmed to `erase: select dobjects` (#067).
> - **HATCH ⇄ other-command clash** fully resolved (#068): the dialog no longer
>   fights the command line. Fixes — prompt flicker (added `hatch_running` to the
>   `any_edit_active` per-frame keeper); typed `select`/`pick`/`apply`/`undo` run
>   normally when the box is idle (intercept re-gated on `hatch_running`); empty
>   Enter repeats the last command with the box open+idle (commit/repeat gated on
>   `hatch_running`); empty-area click clears a stuck selection while Select is
>   armed; a superseding command sleeps the hatch (`hatch_running=false`) so its
>   prompt doesn't re-grab the line; arming a hatch cancels any active draw tool
>   (pill was showing LINE); arming/committing registers `hatch` as `last_command`
>   so Enter repeats HATCH. cad_app 121 tests.
> - **Pattern:** hatch behaviours must key off `hatch_running` (actively
>   prompting), NOT `hatch_dialog_open` (box merely docked).
>
> **2026-07-31 — PUSHED `b07e5c8..0471c50`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). KERNEL_EDITS #066.
> - **DIVIDE / MEASURE** now in the **Modify menu** + a full **flyout panel**
>   (Inspector shell): Divide/Measure method glyphs, Select-curve glyph + value
>   box, a **point/block accordion** (PDMODE grid + size OR a block dropdown →
>   places POINTs or BlockRefs), **group** + **break** (+ remove marks) toggles,
>   **measure arrange-on-path** (L/M/R), and color/layer spec bars. Pre-selected
>   dobject seeds the curve; canvas-click / typed value / Apply all commit via one
>   `apply_divmeasure`; live ghost; deselect after apply. Break on a CIRCLE builds
>   arcs between marks (no split_at); lines/arcs/polylines chain `split_at`. Marks
>   take the current color+layer. cad_app 121 tests.
> - **NEXT:** point size/style are runtime-only (reset on app restart) — a
>   PtSz/PtMode env var would persist them (owner flagged, deferred). Ellipse
>   break not yet supported (circle is).
>
> **2026-07-30 — PUSHED `1a7a81d..51525cf`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). KERNEL_EDITS #065.
> - **DIVIDE / MEASURE** — new commands + glyphs (POINT_STYLE_MENTOR §7). Real
>   parser verbs `Command::{Divide,Measure}` (aliases `div`/`me`). Pick a curve →
>   type a segment COUNT (divide → equal parts) or LENGTH (measure → stepped from
>   the start end) → POINT dobjects placed along the curve by arc length (reuses
>   `sample_path_points` + new `point_at_arclen`/`geom_is_closed_loop`;
>   `PtDistribState` + `apply_divide`/`apply_measure`). Glyphs: `GlyphKind::
>   {Divide,Measure}` + `draw_cmd_glyph` arms + `icon_for` + `MODIFY_CMDS`
>   (surfaced on the rail "+"/palette). Fix: `ptdist_state` added to the
>   `any_edit_active`/`any_command_active` checks so the live prompt isn't wiped
>   each frame. cad_app 121, cad_kernel 243.
> - **NEXT (tomorrow):** owner may want measure's LENGTH to also accept a 2-point
>   pick (standing value-or-two-points rule — currently typed only).
>
> **2026-07-30 — PUSHED `1316bfb..a12048b`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). App-layer only; KERNEL_EDITS #063–#064.
> - **Grips / selection / break** — dragging a grip no longer shows the window
>   marquee (reliably moves the grip); BREAK uses the universal select-first flow
>   with a live prompt; pointer-mode clicks now ACCUMULATE the selection
>   (AutoCAD grip-select — multi-select without Shift).
> - **ARRAY dialog rebuilt** on the DIALOG_STANDARD shell (Hatch reference):
>   Inspector panel, three method glyphs (Linear / Polar / Path via the rail's
>   `draw_method_glyph`). **Polar** = pick centre (pickbox+snap, no coord boxes) +
>   count + fill-angle dial + rotate-items. **Path** = pick curve; divide (count)
>   vs measure (fixed distance); Left/Middle/Right arrange glyphs (measure only);
>   align-to-path (`generate_path_array` + `sample_path_points` +
>   `path_array_placements`). Live ghost preview for all three; shared "keep
>   source (copy)" + "group the result"; `apply_array()` on the Apply button AND
>   a canvas click; `array` intercepted before the parser. cad_app 121 tests.
>
> **2026-07-30 — PUSHED `8995746..769d7ff`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). App-layer only; KERNEL_EDITS #061–#062.
> - **JOIN live prompt** — dropped the "Enter to apply / [Esc=cancel]" text and
>   the selection-method chips (drag / typed w-c-f selection still works); added a
>   `[ Layer ]` toggle like offset's (ON = merged dobject adopts the CURRENT
>   layer's specs via `Style::on_layer`; OFF/default = preserve source specs; lit
>   accent when on).
> - **Hot-grip editing** — with a dobject selected (no command), CLICKING a grip
>   makes it hot: red anchor + rubber band + moved-geometry ghost; a second click
>   relocates it (`with_grip_moved`, undoable). Esc / any command cancels; running
>   osnap works on the relocation click (`hot_grip` added to `snap_phase_active`).
>   The one-gesture DRAG path is unchanged. cad_app 121 tests.
>
> **2026-07-30 — PUSHED `84507e3..5a5cbbf`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). Batch = OFFSET live-prompt + flow
> overhaul and three **cross-command live-prompt rules**, plus two kernel offset
> features. Details logged in `coding agent md/KERNEL_EDITS.md` #057–#060.
> - **OFFSET pill** — minimal `offset <d=..>: <phase>  [ Dist / Through / Erase /
>   Layer ]`; clickable chips; `select dobject` wording; `u`/Esc unadvertised but
>   still work. **Distance two ways** — type a value OR pick two points (live
>   rubber-band). **Combined first step** — click a dobject to offset (current d)
>   or two empty points to set d; mid-command distance goes via `[ Dist ]`.
>   **Layer** toggle: ON = adopt CURRENT layer specs (`Style::on_layer`), OFF
>   (new default) = preserve the ORIGINAL dobject's specs.
> - **Cross-command rules (ALL commands):** (1) `!`-prefixed rejection lines
>   render DANGER-red (`is_reject_line`); (2) toggle / active sub-command chips
>   light ACCENT when ON — Trim/Edge/Copy/Erase/Layer/Through via the
>   `accent_chips` list (`render_prompt_inline`'s `trim_on` → `accent:&[&str]`);
>   (3) select-an-object phase shows a pickbox cursor, point placement keeps the
>   crosshair (`in_object_pick_phase`).
> - **KERNEL (offset):** reject a self-crossing / inverted closed offset with
>   "edges cross — reduce the offset value" (edge-reversal + bow-tie tests);
>   **SPLINE offset implemented** — sample + normal-shift into a smooth parallel
>   Polyline (refit-to-Spline deferred). cad_kernel suite **243**, cad_app 121.
>
> **2026-07-29 — PUSHED `edf31c0..2bb27e0`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). Batch = full CHAMFER parity (prompt,
> always-loop, ghost preview), Trim/Poly chip state-colours, and the line↔arc
> fillet/chamfer geometry rules — final model: the **LINE pick sets the corner**,
> the **ARC pick sets which end grows**, `arc_keep` grows the near end the short
> way, and the bulged-polyline path keeps the PICKED side (banners (i)…(o)).
> cad_kernel suite 240.
>
> **2026-07-29 (o) — KERNEL: bulged-polyline fillet keeps the PICKED side.
> LOCAL, awaiting owner verify.** `cad_kernel/src/fillet.rs` (geometry — kernel
> mentor). Owner dump: a 2-vertex BULGED polyline (an arc stored as a polyline)
> filleted to a line trimmed the CLICKED side and kept the other. Root cause:
> `rebuild_side`'s `Ctx::Poly` arm chose which vertex to move by straight-line
> distance from the pick (`poly_moved_vertex`) — wrong when the pick sits PAST the
> tangent point ALONG a curved segment (nearest v00 by line, but on the v01 side
> along the arc). Fixed: pick the moved vertex by `along_param(tp)` vs
> `along_param(pick)` — keep the vertex on the SAME side of tp as the pick, move
> the other. Straight segments + end-segment fillets unchanged (existing tests
> still green). New test
> `fillet_bulged_polyline_keeps_the_picked_side_when_pick_is_past_tp`; suite 240.
> (Bare `Geom::Arc` already did this via `arc_keep`; this was the polyline path.)
>
> **2026-07-29 (n) — KERNEL: line↔arc fillet = TWO separate decisions (SETTLED,
> verified vs 3 owner dumps). LOCAL, awaiting owner verify.**
> `cad_kernel/src/fillet.rs` (geometry — kernel mentor). The owner's detailed
> explanation split what I'd been conflating into two independent choices:
> **(1) WHICH CORNER** = the LINE pick (click the line's left end → fillet at that
> end) → `solve_fillet` weights the SEGMENT 3× (chamfer: corner nearest the line
> pick). **(2) WHICH END OF THE ARC GROWS** to reach that corner = the ARC pick →
> `arc_keep`'s EXTEND branch now grows the end nearest the ARC CLICK (was: nearest
> the tangent). So: click the arc's RIGHT end → the right end grows all the way
> round to the line-left corner (big ~326° arc); click the LEFT end → the near end
> grows a little (~199°). Verified against all three same-geometry dumps
> (this-dump / prev-1 / prev-2). Supersedes (m) "arc decides the corner". Tests
> `fillet_line_sets_corner_arc_pick_sets_which_end_grows` +
> `chamfer_line_pick_decides_the_corner`; suite 239.
>
> **2026-07-29 (m) — KERNEL: the ARC's OWN pick decides a line↔arc fillet/chamfer
> corner (final rule). LOCAL, awaiting owner verify.** `cad_kernel/src/fillet.rs`
> (geometry — kernel mentor). Two same-geometry owner dumps settled it: with the
> arc picked FIRST, clicking its right vs left must move the fillet to that side —
> the arc is the object that gets kept/extended, so where you click the ARC is the
> side. Rule: weight the NON-segment (arc/curve) pick 3× in `solve_fillet`; chamfer
> chooses the crossing nearest the arc pick (`curve_pick`). Independent of pick
> order. This SUPERSEDES (k) "second pick decides" and the even earlier "line
> decides"/image-3 result (owner changed intent across sessions — latest wins).
> Tests `fillet_arc_pick_side_decides_regardless_of_order`,
> `chamfer_arc_pick_decides_the_corner_like_fillet`, plus (l)'s near-end-extension
> and the arc-hover test still green; suite 239. Geometry caveat: when the
> arc-pick corner sits ON the arc, the arc is TRIMMED to that side (a true
> "grow the end" isn't available there — the line and that arc end diverge).
>
> **2026-07-29 (l) — KERNEL: `arc_keep` extends the NEAR end (short way), not the
> long way. LOCAL, awaiting owner verify.** `cad_kernel/src/fillet.rs` (geometry —
> kernel mentor). Owner: "the fillet is right, but the arc extends the wrong end."
> Root cause: when the fillet tangent sits just PAST an arc end, `arc_keep` kept
> the arc the LONG way round (a ~350° near-full arc) instead of growing the near
> end a few degrees. Rewrote it: if `tp` is on the arc → TRIM to the pick side
> (unchanged); if `tp` is OFF the arc → EXTEND the NEAR end (min of the CW/CCW gap)
> to `tp`, keeping the whole arc. So clicking near the arc's right end extends the
> RIGHT end to the line; near the left end extends the LEFT. Test
> `fillet_arc_extends_the_near_end_not_the_long_way` (sweep stays ~194°, not 350°);
> full suite 239. (Pairs with (k) second-pick-decides: (k) picks the corner, (l)
> extends the correct end to it.)
>
> **2026-07-29 (k) — KERNEL: the SECOND pick decides a line↔arc fillet/chamfer
> corner (supersedes "line decides"). LOCAL, awaiting owner verify.**
> `cad_kernel/src/fillet.rs` (geometry — kernel mentor). Owner image 1/2: with the
> line picked FIRST and the ARC hovered SECOND, hovering the arc's right vs left
> didn't move the fillet — because the rule weighted the SEGMENT (line). Fix:
> weight `keep2` (the 2nd pick) 3× in `solve_fillet`; chamfer uses `p2` as the
> corner reference (removed the `corner_ref` segment helper). Now the object you
> hover/click LAST decides the side — which is ALSO what image 3 wanted (there the
> line was 2nd), so both are consistent: the 2nd pick steers, and the ghost
> preview follows it. Tests `fillet_arc_hover_side_decides_the_corner` +
> `chamfer_second_pick_decides_the_corner_like_fillet` (renamed); image-3 test
> still green; full suite 238.
>
> **2026-07-29 (j) — FILLET/CHAMFER pill: chips encode Trim + Poly STATE by
> colour. LOCAL, awaiting owner verify.** `cad_app` render-layer only.
> (1) The `Trim` chip lights **ACCENT when trim is ON**, normal when OFF — via a
> new `trim_on: Option<bool>` arg to `render_prompt_inline`, passed
> `Some(env.TrmMd)` for the command-chip prompt (owner: greyed-when-off was too
> subtle → switched to accent-when-on, consistent with the lit Poly chip; both
> fillet + chamfer share the path). (2) The `Poly` chip lights **accent while poly mode is
> armed** (reuses `active_method = Some("poly")`) so its ON/OFF state is obvious —
> fixes the owner's "after changing the distance, the poly toggle looked off so I
> re-clicked it 2–3 times" (the toggle was invisible). NOTE on the same report:
> the poly fillet/chamfer is **all-or-nothing** (`polyline_all` errors if the
> distance overlaps ANY edge — test-locked), so a distance too big for the
> shortest edge still fails + re-prompts; the visible Poly state removes the
> mode-confusion, but reducing the distance to fit the shortest edge is inherent.
>
> **2026-07-29 (i) — CHAMFER mirrors all the FILLET rules. LOCAL, awaiting owner
> verify.** `cad_app` + one kernel touch (KERNEL_EDITS **#056**). Chamfer now has
> the same treatment as fillet: minimal pill `chamfer <d=2>: click first dobject
> [ Dist / Trim / Poly ]` (no status; `<d=2,3>` when d1≠d2; `pick pline` in poly),
> **always loops** (Enter/Space/Esc ends; `m` = no-op), `Dist`/`Trim`/`Poly` chips
> (+ bare-number sets both distances), "too large" messages to history not pill,
> **dobject** wording, **LINE-pick-decides-the-corner** in `chamfer_geoms` (shared
> `corner_ref` helper), and a **live ghost preview** (bridge + trimmed/extended,
> incl. polyline corner). Caveat: chamfer's `walk_from_corner` doesn't EXTEND an
> arc, so a line-pick corner off the arc's extent still can't be chamfered (unlike
> fillet, which extends). Test `chamfer_line_pick_decides_the_corner_like_fillet`;
> suite green (237).
>
> **2026-07-29 — PUSHED `a4f91de..7078fe0`** to `HSI-Lighting/RUST-AutoRASM`
> (branch `windows-ui-session-2026-06-20`). Batch = EXTEND target-phase parity,
> FILLET prompt cleanup, the full FILLET geometry saga (clicked-side, no
> duplicate-arc, short-arc, **line-pick-decides-the-corner = image 3**), and the
> FILLET live ghost preview (incl. polyline/polygon corners). Banners below.
> **NEXT (owner): apply the same rules + ghost preview to CHAMFER** — mirror
> `chamfer_geoms`' corner selection to the segment-weighted `solve_fillet` model,
> and add the `ChamferState::WaitingForSecond` ghost preview.
>
> **2026-07-29 (f) — FILLET live GHOST PREVIEW (incl. polyline/polygon corner).
> LOCAL, awaiting owner verify.** `cad_app` only (render-layer). In
> `FilletState::WaitingForSecond`, hovering a second filletable dobject now previews — recomputed each frame from the hover
> point (= the 2nd pick) via `cad_kernel::fillet_geoms` — the fillet ARC plus the
> trimmed/EXTENDED objects as a cyan dashed ghost, so the owner sees the side and
> any arc extension BEFORE clicking; the click applies the same result. Mirrors
> the existing OFFSET ghost-preview pattern (`draw_dobject_dashed`, `pulse_alpha`).
> Trimmed/extended g1/g2 ghosts show only when `TrmMd` (trim) is on; the arc
> always shows. This makes the line↔arc side choice self-evident and interactive.
> **Now also covers the SAME-polyline case** (i2==i1, a polygon/polyline corner,
> edge-to-edge): previews the rounded polyline via `fillet_polyline_corner`
> (was skipped by the `i2 != i1` guard — owner: "ghost not showing for polygon
> edge-to-edge").
>
> **2026-07-29 (e/g/h) — KERNEL: the LINE pick decides a line↔arc fillet's corner
> (segment weighted 3×) — SETTLED via a 3-image owner report. LOCAL, awaiting owner
> verify.** `cad_kernel/src/fillet.rs` (geometry — kernel mentor). Definitive rule:
> `solve_fillet` weights a SEGMENT's tangent→pick distance 3× vs an arc's, so the
> LINE pick chooses which corner the fillet lands at, and the arc follows (extends
> its near end to reach it, keeping the arc nearly whole). Owner's image 3 = click
> line-left + arc-right → fillet at the LEFT corner, arc kept ~214° (nearly whole);
> the wrong image 2 = fillet at the arc-pick (right) corner trimming the arc to a
> 19° stub. NOTE: this REINSTATES the `1c78ab5` line-weighting after a brief
> equal-weight detour (`e8d740a`) that produced the stub (image 2) — reverted. The
> owner's earlier "clicked the arc right but its left extends" was confusion about
> the *mechanism* (the arc-pick side is kept; the far end extends to the fillet),
> not a rejection of the result. Test
> `fillet_line_left_arc_right_fillets_at_the_line_corner_keeping_the_arc`
> (fillet at LEFT corner, arc kept >180°); full suite green (236).
>
> **2026-07-29 (d) — KERNEL: fillet no longer returns a COPY of the arc; pick-
> distance is the primary selector. LOCAL, awaiting owner verify.**
> `cad_kernel/src/fillet.rs` (geometry — kernel mentor). Two follow-ups from an
> owner arc-arc dump: (1) filleting an arc with a fillet radius ≈ that arc's own
> radius returned a "fillet" arc IDENTICAL to the input arc — its inner offset
> locus `|rr−r|≈0` collapsed onto the arc centre. Added a guard in `solve_fillet`
> that rejects any candidate centre coincident with an input arc (centre+radius
> within tol). (2) selection now takes the global-minimum pick-distance score
> (`best_any`) rather than letting the inside-of-corner bisector VETO a better
> pick-honouring solution (the bisector remains only as a fallback). New test
> `fillet_radius_equal_to_arc_radius_does_not_return_the_arc_itself`; full
> `cad_kernel` suite green (234). NOTE for owner: filleting two arcs that run
> nearly PARALLEL where you click (or picks far apart) may still place the arc
> away from the clicks or fail — that's genuine geometry (no radius-r fillet fits
> there), not the duplicate-arc bug.
>
> **2026-07-29 (c) — KERNEL: fillet lands on the CLICKED side of an arc.
> LOCAL, awaiting owner verify.** `cad_kernel/src/fillet.rs` (geometry — for the
> kernel mentor). Filleting a line to an arc could flip the fillet arc to the FAR
> side of the arc even though a same-radius fillet fits where the user clicked
> (owner dump). Root cause: `solve_fillet` scored candidate centres by
> `center.dist(corner)`, which is **degenerate for a line↔arc pair** — the
> clicked-side and far-side centres are near-equidistant from the corner, so the
> tie-break was eff­ectively arbitrary. Fix: score by `tp1.dist(keep1) +
> tp2.dist(keep2)` — the tangent points closest to the points the user wants to
> keep (the pick clicks for two separate objects; the far segment ends for a
> polyline corner). `corner` is still used for the inside-of-corner bisector
> filter. Two regression tests: `fillet_line_arc_lands_on_the_clicked_side_not_the_far_side`
> and `fillet_line_inside_arc_circle_stays_on_clicked_side` (owner's 2nd dump —
> line entirely inside the arc's circle, partial 193° arc; the fixed code already
> produces the correct Q1 result, so that dump was from a stale pre-fix binary).
> Full `cad_kernel` suite green (233). No public-API change.
>
> **2026-07-29 (b) — FILLET live-prompt cleanup (+ owner-feedback revision).
> LOCAL, awaiting owner verify.** `cad_app` only (KERNEL_EDITS **#055**). Pill:
> `fillet <r=10.3669>: click first dobject   [ Radius / Trim / Poly ]` (and
> "click second dobject" / "pick pline"). No trim/multi/poly STATUS; Radius/Trim/
> Poly are the only chips (added `poly` word). FILLET now **always loops** —
> corner after corner — ending only on **Enter / Space / Esc** (`multiple` mode
> gone; `m` = no-op guard). "object" → "dobject" throughout. **Revision from
> owner test:** current radius now shown in the pill (`<r=…>`, compact via
> `fmt_r`); a bare number typed at the main prompt sets the radius directly (no
> Radius-chip step); "radius too large/smaller" messages go to HISTORY (above the
> pill), not into it; radius-entry prompt trimmed to `fillet: type radius <r>`
> (dropped Enter=keep / Esc=cancel / two-points text). Trim default already = 1.
> Scope: fillet only (chamfer still has its own single/multiple pill).
>
> **2026-07-29 (a) — EXTEND target phase mirrors TRIM (Fence / Edge / Window /
> Crossing) + "or Fence" dropped from trim prompt. LOCAL, awaiting owner verify.**
> `cad_app` only (KERNEL_EDITS **#054**). EXTEND now shows a command-line prompt
> once boundaries are chosen — `"extend: select dobjects to extend  <edge …>
> [ Fence / Edge ]"` — and its target phase gained everything trim's has:
> `[ Fence ]` (typed `f`/chip → two-click OR drag line, extends every crossed
> object via new `apply_extend_fence`), a Window/Crossing drag-box (blue L→R /
> green R→L, live preview, new `apply_extend_window`), and the `[ Edge ]` EdgMod
> toggle (now refreshes the extend prompt). Fence execution reuses the verified
> `apply_extend_pick` (grows the end nearest the crossing); extend mutates
> in-place so there's no cutter-index bookkeeping. Also removed the stale "or
> Fence" text from `trim_target_prompt` (the `[ Fence / Edge ]` chips stay).
> **This closes the two owner TODOs left under (g).**
>
> **2026-07-28 (h) — Batch `9dd0eda..a4f91de` closed; kernel-mentor report
> refreshed.** Docs only, no code. `coding agent md/MENTOR_HANDOFF_PROMPT.md`
> rewritten for this batch. The only KERNEL-crate touches in the range are two
> geometry-layer behaviour refinements (no public-API signature change):
> `snap.rs` — polyline ENDpoint osnap now fires on EVERY vertex (was first/last
> only); `trim.rs`/`geom.rs` — self-crossing polyline trims per-node (nodes =
> vertices AND crossings) + new `trim_polyline_whole_closed` (closed straight
> polyline trims-not-explodes, keeps the rest as one open piece). Everything else
> in the range — banners (b)…(g) — is `cad_app` app-layer. **Still open (owner
> asked, not yet done): drop "or Fence" text from `trim_target_prompt`; mirror the
> fence-preview + Window/Crossing drag-box to EXTEND.**
>
> **2026-07-28 (g) — TRIM target phase: fence preview + Window/Crossing drag-box.
> COMMITTED (`2d94fb5`), owner-verified.** `cad_app` only.
> - Fence rubber-band now draws in the target-picking phase (was gated to the
>   cutter phase's `select_mode != Off` overlay; moved out so it shows whenever
>   `fence_armed`).
> - Drag a box in the target phase → trims every object it crosses
>   (`apply_trim_window` = `apply_trim_fence` on the 4 box edges); live blue
>   (window L→R) / green (crossing R→L) preview.
> - **TODO next:** drop "or Fence" text from `trim_target_prompt`; mirror both to
>   EXTEND (fence preview already covered by `fence_armed`; need extend drag-box +
>   `apply_extend_window`, and the drag-box preview gated on `extend_state`).
>
> **2026-07-28 (f) — Hatch acts as a TRIM cutting edge (boundary + pattern lines).
> COMMITTED (`e625f7c`), owner-verified for LINE targets.** `cad_app` only.
> - `expand_cutter_geoms` now expands a Hatch cutter into its boundary loops AND
>   its pattern fill-lines (`hatch_pattern_segments`: family + TILE patterns,
>   even-odd clipped like the renderer, over-extended ~0.5% bbox to bridge the
>   boundary tessellation gap). Hatch-derived edges are EXCLUDED from Edge/EDGEMODE
>   infinite extension (else a pattern line double-cuts a closed target); primary
>   cutters still honour Edge (extended in-app, `trim_at` called with edge=false).
> - **KNOWN LIMITATION (owner-agreed, parked):** cutting a smooth CIRCLE/ARC by
>   pattern LINES is imprecise — finite tessellated segments vs a smooth curve, no
>   epsilon both reaches the chord side and avoids far-side double-cuts. Needs a
>   real curve-vs-region boolean (future). LINE targets cut cleanly line-to-line;
>   hatch BOUNDARY-as-cutter is precise for all target types. 4 hatch_trim_tests.
>
> **2026-07-28 (e) — TRIM a Hatch (remove clicked sub-region). COMMITTED
> (`b9c3470`), owner-verified.** `cad_app` only.
> - Trimming a Hatch used to error ("no intersection with the cutting edges").
>   Now `trim_hatch_pick` traces the clicked sub-region against (hatch boundary +
>   selected cutters) via the pick-point `hatch_trace` engine on a temp doc, and
>   appends it as an even-odd HOLE loop → that region drops from the fill, the
>   rest stays hatched. All cutter types (tracer tessellates). Only APPENDS a
>   hidden hole boundary (no removal/reorder) → cutter indices stay valid; both
>   trim cutter-patch sites gated on `tgt_was_hatch`. No-op + message when no
>   cutter crosses the region. Owner-chosen semantics (AskUserQuestion): remove
>   clicked sub-region, all cutter types. 2 tests; hatch boundary/pick-point
>   engine (`hatch_trace.rs`, `designate_pick_point`) already byte-identical to
>   dokkandar — nothing to port there.
>
> **2026-07-28 (d) — dokkandar sync F: file-dialog system-browser. COMMITTED
> (`4bd66f2`), owner-verified.** `cad_app` only.
> - `render_file_dialog` → 3-pane browser: Places sidebar (Home/Desktop/Docs/
>   Downloads/… + drives), Name/Size/Modified columns + row hover/selected, preview.
>   Painted icon chips (no emoji dep). FileDialog struct byte-identical → clean
>   superset: .dxf/.rsm/.dwg Open (DWG preserved), DXF/Native toggle, Import
>   Image/Raster kept. Helpers humanize_size/humanize_age/quick_places/file_dialog_row.
> - **dokkandar sync now: A ✓ E ✓ F ✓ G ✓; B (hatch) = only boundary-detection +
>   pick-point next; C ignored, D superset, §4 already had.**
>
> **2026-07-28 (c) — dokkandar sync: arc extension tracking + extension∩geometry
> snap + through-offset on polylines + recorder ui_scale. COMMITTED (`0de9528`),
> owner-verified A.** `cad_app` only (no kernel API change).
> - **A — extension tracking (OTRACK) completed** (was line-only): `TrackAnchor`
>   struct→enum `{Linear, Circular}`. Arc extends along its own circle through the
>   uncovered gap (END→CCW / START→CW); arc endpoints now acquire. Adds
>   extension∩real-geometry snap (`path_geom`/`on_extension`/
>   `track_extension_intersection`, yellow ×) + persistent green ✛ marker with
>   arc/line dashed guide. 11 `track_anchor_tests`. Ported from dokkandar, adapted.
> - **E — through-offset** (`distance_world_to_geom`): real perpendicular distance
>   for Polyline/Ellipse/EllipseArc/Wall (was NaN → silent no-op on polylines).
> - **G — recorder** `ui_scale` watched field (egui zoom/ppp/native ppp).
> - Source: dokkandar handoff `MERGE_HANDOFF_FOR_ORIGIN`. Already had A(line)/B/C/
>   D(superset)/§4(DWG). **Remaining: F** (file-dialog system-browser).
>
> **2026-07-28 (b) — Self-crossing polyline TRIM (vertex+crossing nodes, closed
> ring) + command-granular main Undo. PUSHED (`6a38bb1`..`87bf725`).**
> Owner-verified trim scope; undo awaiting owner GUI check. `cad_kernel` + `cad_app`.
> - **Trim scope** (`6a38bb1`): a self-crossing polyline now trims edge-by-edge —
>   nodes = its vertices AND every crossing (external cutters + self-intersections),
>   so a click removes ONLY the sub-edge between the two nearest nodes (never a
>   neighbour arm across a plain vertex). New closed-polyline whole-ring trimmer
>   removes just the clicked sub-arc, keeps the rest as one open piece (replaces the
>   v1 explode). Root cause of the earlier "removed too much": crossing-to-crossing
>   spanned vertices; owner chose per-node granularity (AskUserQuestion). cad_kernel 231.
> - **Undo grouping** (`87bf725`, KERNEL_EDITS #053): a MAIN `undo` now reverts the
>   WHOLE previous command in one step (was one-per-pick). `finalize_cmd_undo_group`
>   collapses a finished command's per-result snapshots; in-command `U` still steps
>   result-by-result (guarded by `!any_command_active`). Covers the keyboard path.
> - **Known follow-up:** stale trim cutter-index list after an in-run Undo (duplicate
>   indices) — mostly moot for the main-undo path now; harden if hit.
>
> **2026-07-28 (a) — Polyline ENDpoint osnap fires on EVERY vertex + mentor
> reports (kernel §12 / UI handoff). PUSHED (`011d4dd`..`75f9ff5`).** Owner-verified.
> `cad_kernel` + docs.
> - **Snap fix** (`75f9ff5`): an OPEN polyline exposed only its first+last vertex
>   as END snaps, so while drawing a pline the ghost preview snapped to the start
>   vertex (and current anchor) but not to mid-chain vertices already placed. Now
>   every vertex is an ENDpoint snap (open or closed) — matches AutoCAD's ENDpoint
>   osnap. One-line change in `snap.rs` `SnapKind::End`; MID already gave every
>   midpoint. Test `open_polyline_end_snap_fires_on_a_middle_vertex`. cad_kernel 229.
> - **Mentor reports** (`011d4dd`, `ccdbe2b`): kernel-mentor report =
>   `MENTOR_UPDATE_FROM_CODING_AGENT.md §12` + refreshed `MENTOR_HANDOFF_PROMPT.md`
>   (WALL solver, wall-snap semantic, `trim_at(edge_mode)` signature to log, DXF
>   arc, polyline-snap §12.1.5); UI-mentor report = refreshed
>   `MENTOR_HANDOFF_PROMPT_UI.md` (transform-command prompts, MIRROR one-shot Copy,
>   STRETCH grips, TRIM fence/edge/no-hijack, title-bar, file-dialog).
>
> **2026-07-27 (e) — STRETCH grips, TRIM overhaul (+fence, +edge toggle, kernel
> polyline fix), DXF degenerate-arc fix, file-dialog DWG/Desktop.
> PUSHED (`dac1bc4`..`ea88c1a`).** Owner-verified. App + `cad_kernel` + `cad_io`.
> - **STRETCH** (`dac1bc4`): prompt cleaned ("crossing window to select" /
>   "click destination point"; removed Shift/Esc text). Blue grip squares now
>   mark every selected (inside-window) vertex — the def points `stretch_one`
>   moves — and ride the base→cursor vector while dragging.
> - **TRIM prompt/UX** (`a6772aa`): "trim: select dobjects" (the method chips
>   auto-append once — the old `[w/c/a/b/l/n]` duplicated them); no auto
>   trim-debug window; selection-letter map gained **f→fence, r→remove** (typing
>   `f` for Fence no longer launched Fillet). See memo
>   `feedback-autorasm-subcommand-not-new-command`.
> - **TRIM target phase** (`801e299`): no-hijack (typed input never starts a new
>   command mid-trim; undo/redo stay live) + **fence-trim** (`f`/`[ Fence ]` →
>   two points → every crossed dobject trims at the crossing). `apply_trim_fence`
>   reuses `apply_trim_pick` per crossing, re-remapping the cutter list each cut.
> - **TRIM edge-mode toggle** (`fe2b2d2`): `e`/`edge`/`[ Edge ]` flips `EdgMod`
>   (implied cutter extension) in any phase → trim REAL edges only. Target pill
>   shows `<edge extend|real>`.
> - **KERNEL polyline trim** (`35ac1c6` + `fe2b2d2`): an open, straight, width-less
>   polyline now trims as ONE curve at cutter crossings (`trim_polyline_whole`,
>   reusing `surviving_segments` hoisted to module scope) — AND at its OWN
>   self-intersections (self-crossing polyline cuts to its smallest parts, not
>   vertex-to-vertex). Bulge/width polylines keep the per-segment fallback. A
>   prior test that asserted the old segment-delete behaviour was corrected.
> - **DXF import** (`cbe00e4`): a degenerate `start==end` ARC (raw diff ≈ 0) is
>   now DROPPED instead of imported as a full CIRCLE — the "unwanted circle on
>   block insert" bug (sandali.dxf's radius-0.30 zero-arc). True full circles
>   (`raw ≈ ±360`) still import as circles.
> - **File dialog** (`ea88c1a`): DWG (*.dwg) added to the Open Type row (Open
>   only); Desktop + Home shortcuts in the directory dropdown.
>
> **2026-07-27 (d) — MIRROR: Copy toggle (default ON) + prompt cleanup + deselect.
> App-layer.** Extends the transform-command family (move/rotate/scale) to mirror.
> - **Copy toggle replaces Keep/Erase.** New `mirror_copy` bool (**defaults ON** =
>   keep a mirrored copy). Prompt (`mirror_prompt()`): "mirror (N dobject(s)): click
>   first axis point   `<copy on/off>`   `[ Copy ]`" then "…click second axis point…".
>   `[ Copy ]` chip (`c`/`copy`) toggles mid-command.
> - **Second axis click COMMITS** immediately with the current copy state
>   (`apply_mirror(a, b, mirror_copy)`); the `MirrorState::AwaitingKeep` variant +
>   its Enter/typed y-n handlers + ghost arms were removed. The toggle is one-shot:
>   after commit (and on start/cancel) `mirror_copy` reverts to the default ON.
> - **Deselect on commit:** the in-place flip branch of `apply_mirror` now clears
>   the selection (the keep-copy branch already did) — matches MOVE/ROTATE/SCALE.
>
> **2026-07-27 (c) — SCALE live-prompt cleanup + deselect-on-commit. App-layer.**
> Mirrors the ROTATE work in 2026-07-24 (e).
> - **Prompt (command-pill rule):** base step = "scale (N dobject(s)): click base
>   point" (removed `[Esc=cancel]`); factor step = "scale: specify scale factor
>   `<copy on/off>` `[ Reference / Copy ]`" (removed pivot coords, "= distance from
>   pivot", "type number", "R=reference/C="); reference step = "scale-R: specify new
>   length `<ref=..>`". Reference/Copy are now chips → `r|reference` / `c|copy`.
> - **Deselect on commit:** `apply_scale` + `apply_scale_or_copy` (copy branch) now
>   clear the selection on commit (stash → `selection_prev`), like `apply_rotate` —
>   objects read as "fixed", no lingering grips. All four commit routes
>   (typed/clicked × factor/reference) funnel through `apply_scale_or_copy`.
>
> **2026-07-27 (b) — DWG open ENABLED (.NET 8 build) + title-bar filename.
> Owner-verified ("it works"). App/tool layer.** Per
> `kernel mentor MD/WP_DWG_ENABLE_PROMPT.md`.
> - **DWG open now runs.** The code was already in-branch (dokkandar merge); this
>   built + packaged it. **.NET 8 SDK 8.0.423 installed at `C:\Users\hsili\.dotnet`**
>   (user-profile, no admin, NOT on PATH). `tools/dwgconv` → `TargetFramework=net8.0`,
>   **ACadSharp pinned `3.6.35`**, `dwgconv.cmd/.sh` DLL path `bin/Release/net8.0/`.
>   `dotnet publish -r win-x64 --self-contained` → standalone `dist/dwgconv.exe`
>   (no runtime on the wall panels). `.gitignore` excludes `bin/obj/dist`.
> - **`dwg_converter()` locator** gains a deploy step: a packaged `dwgconv.exe`
>   beside the app binary (or a `dwgconv/` subfolder) before the PATH fallback.
> - Verified DWG→DXF via BOTH the self-contained exe and the dev `.cmd`. (ACadSharp
>   DWG-*write* fails on minimal DXFs w/o a STANDARD style — irrelevant; open-only.)
>   See memory `project-autorasm-dwg-dotnet`.
> - **Title-bar filename:** to the LEFT of "AutoRASM 2026", the current file name
>   (incl. extension, from `current_file`) renders in the category-row text size
>   (egui `Button` style, muted). Blank for an unsaved drawing.
>
> **2026-07-27 (a) — WALL junction cleanup overhaul + WALL command polish.
> PUSHED (`1e02cbd`..`4a14c52`).** Owner-verified case-by-case. `cad_wall` crate
> (junction solver) + `cad_kernel/snap.rs` + `cad_app` (WALL command). The
> dokkandar wall engine (`Geom::Wall`, `WallStyle`, `solve_face_segments`, CPU+GPU
> render) was ALREADY merged here — the reported "dokkandar is more advanced" gap
> was actually a set of solver/UX bugs, all fixed below. **18 `cad_wall` tests.**
> - **Endpoint snap (root-cause fix):** wall **END** osnap now returns the two
>   CENTERLINE endpoints (`w.start`/`w.end`), not the four face corners. Face
>   corners drift as neighbours mitre (unstable) and snapping there left walls
>   un-joined — so hand-joined corners never cleaned up. (`snap.rs`)
> - **WALL command:** Enter now ends the run AND exits to idle (was: stayed armed).
>   Snap overrides (END/MID/PER/NEA) typed mid-draw no longer overwrite
>   `last_command`, so idle-Enter repeats **WALL**, not the snap.
> - **T-junction (NEW):** a stem whose endpoint lands on another wall's SPAN trims
>   both its faces to the through wall's NEAR face and opens that face across the
>   stem (far face whole). Opening = where the stem's two FACE LINES cross the near
>   face (deterministic; independent of stem depth — a raw-quad clip was flaky when
>   the stem was face-snapped). Fires within `1.75·half` band so PER/NEA face-snaps
>   count. Multiple hosts (stem on an X-crossing) → butt the NEAREST.
> - **Miter limit / bevel:** sharp corners keep a true sharp miter up to
>   `MITER_LIMIT = 8·half`; only near-hairpin (<~7°) CONVEX corners bevel. The
>   concave (inner) vertex is never bevelled (was causing triangle nicks at tips).
> - **Multi-wall (Y) node:** a wall dropped on the shared node of others now miters
>   each face against its ANGULAR neighbour (sort incident walls by outgoing angle;
>   left-out meets CCW's right-out, right-out meets CW's left-out). 1 neighbour ⇒
>   identical to the old pairwise L-miter; 3+ ⇒ clean Y.
> - **Corner-on-span:** a wall corner whose shared node sits on another wall's span
>   clips its node-side faces to that host's near face (butts it, no poke-through).
>
> **2026-07-24 (e) — MOVE/COPY/ROTATE live-prompt cleanup + rotate deselect.
> PUSHED (`e099187`, `c378c53`).** Owner-verified. App-layer.
> - **MOVE/COPY:** pill advances to "click destination point" after the base
>   click (handler updated history but not the pill); clears to idle
>   "> type a command" on completion; removed "[Esc=cancel]". Idle hint now keys
>   on "no chip + no select session" (not `!running`) so a lingering tokenless
>   prompt after an op no longer leaves a bare `>` with no hint.
> - **ROTATE:** prompt rewritten to the pill rule — no Esc, no pivot coords,
>   "specify angle", `[ Reference / Copy ]` chips + `<copy on/off>` note (the
>   angle-step handler already accepts `reference`/`copy`).
> - **ROTATE deselect:** `apply_rotate` (+ rotate-copy) now clear the selection on
>   completion like `apply_move` — a typed-angle rotate left the objects selected
>   (grips) needing Esc to "fix"; now they finalize + deselect on Enter.
>
> **2026-07-24 (d) — POINT styles + WALL prompt + selectable command log. PUSHED
> (`d003789`, `02f08a6`).** Owner-verified. App-layer.
> - **POINT** (`POINT_STYLE_MENTOR.md`): `paint_point_style` draws all 8 PDMODE
>   styles (`&7`/`&32`/`&64` decode) at every render site (main/selected/GPU
>   line-buffer); Size % via `point_half_px`/`point_half_world` (PDSIZE). New
>   `current_point_style/size` stamped on new points. Draw-rail ▾ opens a picker
>   flyout (4×2 tile grid + Size % slider); a `[ Style ]` pill chip opens it too,
>   with the current style shown in the live prompt. **Fixes:** `parse_point` bare
>   `point` now enters the tool (was `usage: point x,y`); points were sub-pixel-
>   culled (zero bbox) → now exempt; post-click prompt refresh no longer clobbers
>   the Point/Wall live prompt.
> - **WALL:** live pill prompt (glyph+WALL+step+`<thk,centerline>`+`[ Thickness /
>   Centerline ]`) from the start; **[ Thickness ]** = type OR 2-point pick;
>   **[ Centerline ]** toggles `WlCnL` (the dashed centerline — the old "corners
>   auto-join" label was WRONG; `WlCnL` = wall centerline). Removed Enter/Esc text.
> - **COMMAND BAR:** the history log is now a read-only **selectable** label
>   (drag-select + Ctrl+C; left-aligned, bottom-anchored) — was painter-drawn.
>   NOTE: the pill's live-prompt text stays non-selectable (its clickable chips
>   conflict with drag-select); only the log is selectable.
>
> **2026-07-24 (c) — UI: View/Zoom glyph redesign + Zoom All + accent rail-hover.
> PUSHED (`4d7011a`).** Owner-verified. App-layer only, per
> `mentor MD/VIEW_GLYPHS_MENTOR.md`.
> - **Shared magnifier badge** on every View glyph (lens 16.9,16.9 r3 + handle to
>   21.3,21.3), drawn last — cyan on the rail, tone in the menu (new `accent` param
>   on `paint_zoom_icon`). Motifs redrawn: Extents = fit-arrows from (8,8); Window =
>   dashed marquee; **Previous = two stacked frames** (was an arc → read as Undo);
>   **Reset = viewport + crosshair + dot** (was a house → read as Home); Selected
>   gains the badge. **NEW `ZoomIcon::All`** (sheet + objects) → `zoom_all()`.
> - 24-box **content window mapped to fill the 86% box** so the glyphs match the
>   other rail glyphs' size (owner: "follow existing glyph size"). `MenuIcon::Zoom`
>   variant + dispatch; View menu rows show glyphs; **Zoom All row** added
>   (Extents/All/Window/Previous/Reset) + on the **rail `default_set`**.
> - **Rail hover:** the draw-rail's cyan hover bar, rotated to the horizontal canvas
>   rail as a **2px ACCENT underline** under the hovered icon (shared
>   `render_canvas_rail` → both zoom AND dim rails).
> - `zoom_all() == zoom_extents()` today (no drawing-limits concept) — intentional (§5).
>
> **2026-07-24 (b) — F8/CARD muted for circle-3P/2P + ellipse + ellipse-arc.
> PUSHED (`e7f7134`).** Owner-verified. With CARD on, these point picks were
> H/V-locked to the previous point (circle-3P collinear → degenerate; ellipse
> forced axis-aligned, major-axis end couldn't set rotation). `apply_constraints`
> now mutes CARD for ELLIPSE/ELLIPSE-ARC axis picks (centre stays free) and the
> CIRCLE 3P/2P points-on-circle steps (`P3b/P3c/P2b`, via `circle_flow_free_point`).
> Both the committed point and the ghost route through `apply_constraints`, so
> they agree; F8 stays active for every other command. Same pattern as the
> rectangle-corner CARD exception. No need to toggle F8 off.
>
> **2026-07-24 (a) — POLYGON refinements. PUSHED (`0654a0c`).** Owner-verified.
> (1) **Length ▸ Center:** after the edge length, "click FIRST vertex or [Center]" —
> Center places the polygon by its centre with size locked by the edge length
> (circumradius = L/(2·sin(π/n)), flat-bottom); live ghost follows the cursor.
> (2) **Enter AND Space accept defaults** at the side-count + Inscribed/Circumscribed
> prompts (AutoCAD: Space confirms like Enter; empty-space was previously just
> inserted as a char). (3) Dropped the redundant "(Enter = keep)" prompt text.
>
> **2026-07-23 (h) — DRAW: AutoCAD POLYGON command wired end-to-end. PUSHED
> (`8f7ec95`).** Owner-verified. The `polygon` rail entry was a stub (glyph only, no
> Tool/parser); now fully functional.
> - **Kernel:** `ToolKind::Polygon` + parse `polygon` / `pol`. **App:** `Tool::Polygon`,
>   a `polygon_state` machine, live ghost preview, commit as a CLOSED polyline
>   (one LWPOLYLINE, like RECTANG). Regular-polygon math in `regular_polygon` /
>   `poly_verts_through` (inscribed=vertex, circumscribed=edge-midpoint) /
>   `poly_verts_edge`.
> - **Flow:** sides (3–1024, **Enter = keep**) → centre + **Inscribed/Circumscribed**
>   radius (type OR pick a point), or **Edge** (two points). **Width** sub-command
>   (constant pen width, typed OR 2-point pick via the value-or-two-points
>   mechanism; persists; previewed at weight). **Length** sub-command (type/measure
>   edge length → click first vertex → aim direction, fixed length; mirrors the
>   rect Dimension lock). Empty Enter accepts the default sides/fit.
> - **Integration fixes (from live testing):** `polygon_state` added to
>   `any_edit_active` / `any_command_active` / `supersede_active_command` (else the
>   frame-end wiped the live prompt and supersede didn't recognise polygon);
>   `polygon_run_input` now lets a real top-level command supersede instead of
>   eating it; the canvas click intercept is keyed on `polygon_state` (not
>   `self.tool`). Empty-Enter routed through the command submit for the sides/fit
>   defaults. **10 new tests; full suite 104 pass / 0 fail.**
>
> **2026-07-23 (g) — UI: File / Quick-Access glyph redesign (line-art family).
> PUSHED (`7134d56`).** Owner-verified. App-layer icon painting only (no parser/tool
> edits), per `mentor MD/FILE_GLYPHS_MENTOR.md` + two owner-directed size deviations.
> - **Retired the 1.6px `paint_qat_icon`** → one shared line-art routine
>   `paint_qat_icon(painter, r, act, tone, accent)`: 0.75 `RAIL_ICON_STROKE`, round
>   cap/join. New · Open · Save · Save As · Import · Undo · Redo redrawn (24-box coords).
> - **Accent gating:** menus flat grey (`accent=false`); category bar tints ONE
>   identity element cyan (New +, Open sheet, Save shutter, Save-As pencil, Import
>   arrow); Undo/Redo stay tone in both. New geometry — Save = cut-corner body + one
>   label + shutter; Save-As pencil inside the box; NEW Import glyph (tray + arrow);
>   Undo/Redo = owner's `undo copy.svg` contour flattened to a thin closed outline
>   (Redo mirrored). **Edit menu** Undo/Redo switched to this arrow glyph too.
> - **`QatAction::Import`** added — customizable via the QAT window, OFF the default bar.
> - **DEVIATION 1 (owner, overrides spec §1):** dropped the `r.shrink(0.07)` optical
>   box and magnify the inset content (k≈1.2, recentred on the content bbox) so File
>   glyphs fill the SAME envelope as Draw/Modify glyphs (`ibox/24`) — the spec sizing
>   rendered them ~⅔ size. **DEVIATION 2 (owner):** category-bar glyph box = 20×20
>   (matches the Zoom/Dimension canvas-rail `gr`), so bar glyphs match the rail size.
> - UI-mentor handoff (`MENTOR_HANDOFF_PROMPT_UI.md`) updated to reconcile the spec.
>
> **2026-07-23 (f) — COMMANDS: generic "type a value OR pick two points" for scalar
> prompts. PUSHED (`0e363e6`).** Owner-verified. Standing owner rule (memory
> `feedback_autorasm_value_or_two_points`) now applies broadly: any command waiting
> for a typed width/distance/radius can instead be set by clicking two points —
> their distance becomes the value.
> - **Mechanism (no per-command rewrite):** `scalar_pick_label()` reports when the
>   active state is a typed-scalar step (and returns its label); when it is, a new
>   highest-priority click handler (`value_pick_click`, inserted before the ZOOM/
>   entity-pick chain ~31433) captures the 1st point into `value_pick_p1`, and the
>   2nd click feeds the measured distance to the command's EXISTING number handler
>   via `run_command(&d.to_string())`. So a typed value and a picked value take the
>   identical path. `value_pick_p1` is cleared at the top of `run_command_inner`
>   (a typed value abandons a half pick) and in the cancel/reset sweep.
> - **Armed for:** RECTANGLE Fillet / Chamfer d1,d2 / Dimension length,width; the
>   FILLET tool radius; the CHAMFER tool distances. RECTANGLE Width keeps its own
>   `RectSub::WidthP2` pick (so `scalar_pick_label` returns None for it — no double
>   arm). **OFFSET excluded on purpose:** every offset click already selects the
>   object/side, so there's no click-free window to measure into; typing the
>   distance still works.
> - **Live ghost (~34260):** rubber-band + readout (`fillet radius=…`) after the 1st
>   click, rendered OUTSIDE the `tool != None` gate (like the CIRCLE flow preview)
>   so it shows for the FILLET/CHAMFER tools, which run with `tool == None`.
> - Prompts updated to "type … , or click two points". 5 new tests
>   (`scalar_pick_label_*`, `two_point_pick_*`, `typed_value_clears_*`); suite 100
>   pass / 0 fail.
>
> **2026-07-23 (e) — RECTANGLE: F8/CARD off for opposite corner + ghost shows pen
> width. PUSHED (`3a9eda2`).** Owner-verified. (1) `apply_constraints` (~21734)
> skipped CARD (F8) for the rectangle's OPPOSITE corner (`tool==Rectangle &&
> pending.len()==1`) — CARD locked it to the first corner's H/V axis →
> degenerate rectangle. (2) The rubber-band (~34199) now strokes the outline at
> the pen width (`rect_width × scale`, px) instead of a thin dash, matching what
> commit produces (width 0 = hairline).
>
> **2026-07-23 (d) — Del key deletes during a plain `select` session. PUSHED
> (`a5cc069`).** Owner-verified. The Del shortcut (~28824) was gated to bare idle
> (`select_mode == Off`), so pressing Del while using the selection pointer / an
> active `select` session did nothing. Now allowed when `select_mode == ForSelect
> && queued_op == None`: `run_command("erase")` supersedes the session (which
> CARRIES the basket, per 07-23 (c)) and deletes it. Queued-op select steps still
> finalise with Enter.
>
> **2026-07-23 (c) — COMMANDS: selection-carry + line @len<angle + readout. PUSHED
> (`72a8bba`).** Owner-verified. (Interlude from the text feature — owner: "complete
> the commands issues, then back to text".)
> - **Selection carries to the next command:** `supersede_active_command` (~3761)
>   no longer cancels a `ForSelect` session — it HANDS the basket to the new
>   command. So `select … then move/copy/rotate/…` accepts the selection and goes
>   straight to the next step, without an explicit Enter to finish `select`. Idle
>   pickfirst already worked; other select modes (list / trim cutting-edges /
>   extend boundary-edges) are still fully cancelled.
> - **LINE `@len<ang` / `@dx,dy`:** AutoCAD relative point after the first point —
>   polar (`len` units at `ang`° CCW from +X) or cartesian offset. New
>   `parse_relative_offset`; the DDE block (~4467) resolves the next point from the
>   relative form OR a bare distance. Works for move/copy/stretch dest too.
> - **LINE live readout:** rubber-band shows `len ∠ angle` by the cursor → aim to
>   set direction, type the length (direct-distance entry). Line next-point hint
>   updated: `... or type dist / @len<ang [ Close / Undo ]`.
> - **NEXT — back to text: Increment 3 = JUSTIFY.**
>
> **2026-07-23 (b) — TEXT command-pill sub-commands + fixes. PUSHED (`817bc61`).**
> Owner-verified. Reworked the TEXT command bar to follow the **COMMAND-PILL
> RULE** (now in memory `reference_autorasm_command_pill_rule` + a widget
> visual): `[ A / B / C ]` slash-words = clickable chips routed through
> `run_command`; values are NOTES not chip labels; no "Esc cancels".
> - Prompt: `text: click anchor position  h=20 a=0°  [ Height / Angle ]`. Height
>   & Angle are WORKING sub-commands (chip or keyword → value entry → Enter).
> - **TEXT glyph** in the pill: `command_icon("text")` now maps to the existing
>   "text" draw glyph (was `MenuIcon::None`).
> - **Keyboard ownership by draft state:** write box owns the keyboard only in
>   `WaitingForString` (after the anchor click); in `WaitingForPosition` the
>   COMMAND LINE owns it so Height/Angle values can be typed. `text_input_dialog_
>   focus=false` at command start (was true → box hogged focus).
> - **Submit gate accepts the ENTER frame:** a singleline TextEdit surrenders
>   focus ON Enter, so `has_focus` is already false there — also accept
>   `lost_focus`, else the value never submitted (and stuck in the box). THE key
>   fix for "value not accepted".
> - **First-Enter Apply:** fires when a draft is active, not only when box focus
>   settled (box misses focus 1 frame after the anchor click).
> - **Height sync:** `[Height]` sets BOTH `env.TxHt` (pill note) AND
>   `text_input_dialog_height` (dialog field + commit); command-start seeds the
>   dialog height from `env.TxHt`. Angle already shared one field.
> - Text excluded from the generic post-click `current_hint` refresh (~32140)
>   that clobbered its flow prompt to step 0. Multi-line history newlines → " ⏎ "
>   (was printing lines over the pill). Close chip removed (Esc handles it).
> - **NEXT unchanged → Increment 3 = JUSTIFY.**
>
> **2026-07-23 — 2 Persian fonts + swatch AA + font type-ahead. PUSHED
> (`f1df529`).** Owner-verified.
> - **2 Persian Shekasteh fonts implemented (no code):** `Shekasteh_Beta`
>   (Shekasteh V2.001.ttf) + `Dima Shekasteh Free` (Dima Shekasteh.ttf). Copied
>   into `%LOCALAPPDATA%\Microsoft\Windows\Fonts` (the dir the picker scans, no
>   admin) — engine already shapes them (join + cascade + clean tessellation,
>   probe-verified). Appear in the picker after an app restart. (Same pattern as
>   IranNastaliq. Note the internal family names, not "Shekasteh"/"Dima".)
> - **Font preview swatch crisp:** `draw_ttf_swatch` only drew the fill Mesh →
>   jagged. Added the thin feathered perimeter stroke (same AA trick as
>   `draw_ttf_string`).
> - **Font type-ahead now deterministic:** was reading `Event::Text` (a focused
>   TextEdit CONSUMES it → racy "sometimes doesn't work"). Now reads the pressed
>   LETTER via `Event::Key` (TextEdit never consumes letter Key events); stray
>   Text dropped while the popup is open so it doesn't leak into the write box.
> - **NEXT unchanged → Increment 3 = JUSTIFY** (`HAlign::Justify` + spacing
>   distribution to the paragraph column width).
>
> **2026-07-22 (c) — MTEXT increments 1 & 2 + fixes. PUSHED (`15635da..882c1a9`).**
> Owner-verified. Building a real multi-line MText paragraph object in verifiable
> increments. 38 io + 226 kernel + 3 cad_text tests green.
> - **Increment 1 (`15156f0`) — one paragraph = ONE dobject.** Multi-line Apply
>   stores the whole paragraph in a single `Text` (was one dobject per line).
>   `Text` gained `list_mode` (None/Bulleted/Numbered) + `line_spacing` as
>   PROPERTIES; the list marker is applied at RENDER time (never baked into
>   `text`) → numbered lists AUTO-RENUMBER. `bbox_unrotated` is multi-line
>   (test `multiline_paragraph_bbox_grows_downward`). RSM **v11**; DXF exports a
>   paragraph as stacked single-line TEXT records. App enum replaced by re-
>   exported `cad_kernel::TextListKind`; `para_marked_lines(body,mode)` yields
>   `(marker, body)` per visible line.
> - **Increment 2 (`882c1a9`) — underline UNDER LETTERS ONLY.** Marker excluded
>   from the underline: line drawn as one piece (correct bidi), underline TRIMMED
>   by the marker advance on the reading-start side (LEFT for LTR, RIGHT for RTL
>   via `text_starts_rtl`). `cad_text::RenderedGlyphs` now returns `advance`
>   (pen width incl. trailing space); `draw_ttf_string` gains `ul_trim:(f64,f64)`.
> - **Two fixes in `882c1a9`:** (1) FIRST Enter wiped the draft — global Enter
>   cascade was gated on write-box focus only, but the first Enter hits a
>   one-frame gap before focus registers; now ALSO suppressed while
>   `text_draft == WaitingForString` (mid-type). Canvas Enter still works when the
>   panel is merely docked. (2) Font first-letter type-ahead was intermittent —
>   the write box (renders before the font popup) swallowed the letter while
>   focused; now it SURRENDERS focus while the font popup is open.
> - **NEXT (tomorrow) → Increment 3 = JUSTIFY.** Plan: add `HAlign::Justify`
>   (u8 serialize = backward-compatible, likely NO RSM bump) + space/letter
>   distribution to a column width in cad_text (the one-object model now provides
>   the paragraph width). Carried limitation: underline is axis-aligned (rotated-
>   underline still deferred).
>
> **2026-07-22 (b) — TEXT multi-line + lists + underline + Enter fix. PUSHED
> (`2eb72ec..d7f642f`).** Owner-verified. 38 cad_io + 225 cad_kernel tests green.
> - **Multi-line write box:** Shift+Enter = newline, plain Enter = Apply. egui
>   0.30 only inserts a newline for the TextEdit `return_key` (default plain
>   Enter) AND `consume_key(NONE,Enter)` matches Shift+Enter too (matches_
>   logically ignores EXTRA modifiers) — so the box was effectively single-line.
>   Fix: `return_key = Shift+Enter` + the Apply-consume gated on `!modifiers.any()`.
> - **Lists (§3 PARAGRAPH/TOOLS):** Bulleted (•) / Numbered (1. 2.) mutually-
>   exclusive toggles → per-line marker via `decorate_lines`. Bidi already places
>   the marker on the correct side (RIGHT for Arabic/Persian, LEFT for LTR —
>   probe-verified). Live ghost preview now renders line-by-line at commit
>   spacing with the dialog's alignment + markers (was hardcoded left, 1 block).
> - **Underline:** per-entity `Text.underline` + `TextStyle.underline` (snapshot
>   at commit like bold). `draw_ttf_string` draws a rule under the glyph run.
>   **RSM v10** + **DXF** (STYLE/TEXT flag bit2 + AutoRASM XDATA) round-trip;
>   `text_round_trip` asserts it. abc glyph in PARAGRAPH/TOOLS is the toggle.
> - **Enter regression FIX:** the global Enter cascade (finalise selection /
>   repeat-last) was gated on `!text_input_dialog_open`, so it died whenever the
>   DOCKABLE text panel was open. Now gated on actual write-box focus
>   (`has_focus("text_dialog_content_edit")`) — canvas Enter works panel-open or
>   closed. (Cmd-line submit/refocus at 13806/13819 still panel-gated on purpose
>   — preserves write-box focus ownership after the anchor click.)
> - **KNOWN / NEXT — MText:** owner wants (1) one paragraph = ONE dobject (today
>   each line is a separate Text), (2) underline UNDER LETTERS ONLY (today the
>   marker is baked into the string so underline spans it), (3) true auto-
>   renumbering lists, (4) justify. All four = a real multi-line **MText** entity
>   (lines + list-type + justify + underline as PROPERTIES). Starting next.
>
> **2026-07-22 — TEXT single-click pick FIXED + IranNastaliq verified. PUSHED
> (`1e2a61a..b9ad32b`).** Owner-verified.
> - **IranNastaliq (Persian Nastaliq) font** — owner dropped the .ttf and asked
>   to "implement" it. **No code needed:** it's installed in `C:\Windows\Fonts`
>   (our picker scans that dir), reports family `IranNastaliq`, and the existing
>   engine already shapes it correctly — a probe confirmed Persian joining
>   (سلام → 3 glyphs, no `.notdef`), the Nastaliq **cursive cascade** (GPOS
>   `y_offset` present, applied at render.rs:215), and clean tessellation (498
>   tris, 0 non-finite pts). rustybuzz auto-selects the Arabic shaper (script
>   need not be set). Note: this font's metrics are tall (ascender 3000 on a
>   2048 em) so text renders ~1.25× the nominal height — expected, not a bug.
> - **TEXT was only pickable near its anchor corner** — the kernel pick used
>   `t.position.dist(p)` (distance to the bottom-left anchor), so with the ~10px
>   tolerance a direct click on the letters missed and the user was forced to
>   window/crossing-select text while every other dobject picks one-by-one.
>   Surfaced now that real sizeable TTF text exists. **Fix:**
>   `Text::distance_to_point` (cad_kernel/src/text.rs) now returns distance to
>   the **(rotated) glyph bbox** (0 inside), honouring `angle` by inverse-
>   rotating the query point about the anchor; `Geom::Text` pick calls it
>   (geom.rs:1150). Window/crossing already used the bbox, so only direct-click
>   pick changes. Regression test `click_inside_text_body_picks_it`. Cargo.lock
>   also caught up with the `cad_text` dependency tree (lyon/rustybuzz/
>   ttf-parser/unicode-bidi).
>
> **2026-07-21 (d) — TEXT write-box UX PUSHED (`b2a4b46..89beffa`).**
> Owner-verified. (1) **Enter = Apply** in the Text write box (Shift+Enter = new
> line, Space = space); the plain Enter is consumed before the multiline editor.
> (2) Root-caused the "Enter wipes the text" bug: the command-line pill
> re-requests focus every frame and BEAT the write box's focus request after the
> anchor click, so typing + Enter went to the command line. Fix: the Text write
> box is now a modal editor like layer-rename/Save-As — while
> `text_input_dialog_open` the command line does NOT steal focus, does NOT
> submit, and the global Enter/Space cascade is gated (extends KERNEL_EDITS
> #052). (3) Style-panel right column: preview swatch on TOP, New/Set-current
> below (label-sized pills — an earlier full-width version was reverted). DXF
> font-in-AutoCAD and Save-As-filename both owner-confirmed working.
>
> **2026-07-21 (c) — TEXT "finish the rest" batch PUSHED (`0e1fa6b..1469217`).**
> `--release` 0 errors; 38 cad_io tests green. Items the owner asked to finish:
> - **Italic = toggle** (standard ~12° oblique) + the old oblique box repurposed
>   as a **rotation-angle** field (`text_dialog_angle_deg` → each Text's `angle`).
> - **DXF round-trip of specs** (`2a127d0`): standard **51** (oblique) + **41**
>   (width); bold/outline/width/font via **XDATA** under a registered `AutoRASM`
>   APPID. Then **AutoCAD compat** (`95c775f`): TEXT needs a SECOND
>   `100 AcDbText` subclass marker + code 73 before XDATA (fixed the "Class
>   separator for class AcDbText expected" error). Then **font export**
>   (`1eeb288`): DXF font lives on the STYLE — write one STYLE record per unique
>   text font (TrueType typeface via `ACAD` XDATA 1000/1071) + **code 7** on each
>   TEXT (`effective_text_font`). So AutoCAD renders the real family.
> - **Preview swatch** renders in the real font (`draw_ttf_swatch`, fit-to-box).
> - **New-Style dialog** font combo got first-letter type-ahead.
> - **Cmdline fix (KERNEL_EDITS #052, `1469217`):** typing a filename like
>   `text` in Save As ran the TEXT command — the pill stole focus + submitted.
>   Now the command line neither submits nor steals focus while `file_dialog`
>   is open.
> - **PENDING OWNER VERIFICATION (resume here):** (1) does AutoCAD now render the
>   text in the correct **font/Arial**? (2) Save-As filename no longer triggers a
>   command? Known-issue still parked: a few fonts (SuperFrench) stray-render on
>   certain glyphs. Swatch is covered by the open dropdown (minor).
>
> **2026-07-21 (b) — TEXT: PER-ENTITY SPECS + FONT PICKER + CURVE/RENDER FIXES
> PUSHED to origin.** Commits `0cbb11f..3c7ac21` (13) on
> `windows-ui-session-2026-06-20`; `--release` 0 errors; owner-verified in daily
> use. Builds on the GPU/TTF text milestone below. Design/plan +
> known-issues: `kernel mentor MD/TEXT_GPU_TTF_PLAN.md`, memory
> `project_autorasm_text_gpu_ttf`.
> - **Per-entity independence (P3c).** Each Text now SNAPSHOTS its own render
>   specs at placement (font/bold/oblique/width_factor/outline_only/
>   outline_width — added to kernel `Text`); the renderer reads the ENTITY, not
>   the style, so editing a style never retro-changes already-placed text and
>   every text is independent. Snapshot in `commit_text_line` +
>   `commit_text_at_with_style`. Dialog: functional Bold + Outline toggles
>   (italic via the existing oblique box, width via width_factor).
> - **Serialization.** RSM bumped **v8** (TextStyle bold/outline/width) then
>   **v9** (per-entity Text specs), both version-gated (old files default).
> - **Curve rendering FIXED (was the recurring "faceted/broken" bug).** The
>   contour builder used `path.iter().flattened()` + a `_ => {}` catch-all that
>   SILENTLY DROPPED cubic (CFF/OTF) curve events → facets/broken glyphs on
>   PostScript-outline fonts. Now every bezier segment is flattened EXPLICITLY
>   (lyon `for_each_flattened`, quad+cubic); fill+outline both derive from the
>   deduped contours; non-finite (NaN/∞) points rejected (killed stray lines).
>   Bold = thin capped AA stroke (dilation was pixely). Regression test
>   `curvy_glyph_is_smooth_not_faceted`.
> - **Font picker** (main text panel): first-letter **type-ahead** (no search
>   box) + ↑/↓ + **mouse-hover live preview** (hover only on mouse-move so it
>   doesn't fight arrows) + Enter/click commit. The global Enter/Space/Esc
>   handlers are GATED while the popup (`"text_font_popup"`) is open so nav keys
>   can't clear the write box. **Ghost preview** while typing renders in the
>   real selected font (shared `draw_ttf_string` helper). Space is literal.
> - **KNOWN ISSUE (deferred):** a few fonts (e.g. **SuperFrench**) still stray-
>   render on certain glyphs (likely open/self-intersecting contours). Also
>   open: P4-DXF (bold/outline → DXF codes), the AaBbCc preview swatch.
>
> **2026-07-21 — GPU/TTF TEXT (real fonts + rotation + Arabic + AA) PUSHED to
> origin.** Commits `e20aa9a → be5c300 → c3a74c0 → 66691ca` on
> `windows-ui-session-2026-06-20`; `--release` 0 errors; owner-verified live.
> Plan/rationale: `kernel mentor MD/TEXT_GPU_TTF_PLAN.md`. Ported (heavily
> corrected) from the `auto_rasm` `text-guide.md`.
> - **New crate `cad_text`** (workspace member): enumerates Windows fonts
>   (`C:\Windows\Fonts` + user fonts, original-case display names), shapes with
>   **rustybuzz** + **unicode-bidi** run reordering (Arabic/Hebrew RTL joining),
>   extracts glyph outlines via **ttf-parser**, tessellates fills with **lyon**
>   (NonZero = the TrueType rule) and flattens the perimeter, and lays glyphs
>   into **world-space** triangle fills + outline segments (`RenderedGlyphs`),
>   with a per-glyph tessellation cache. Headless unit-tested.
> - **Render integration** (`draw_dobject` Text arm): text now draws real font
>   outlines as a triangle **egui `Mesh`**, honouring **TRUE rotation** (the old
>   egui path IGNORED `Text.angle`) and **bidi**. Works in both CPU + GPU render
>   modes (GPU reaches it via the non-instanced overlay). egui `painter.text`
>   stays as the fallback when no fonts are found / engine returns nothing.
> - **Font picker**: the Text-style dialog font dropdown now lists every
>   installed system font (scrollable) below the 2 egui built-ins; a style's
>   chosen family drives the engine (case-insensitive resolve).
> - **Anti-aliasing**: the raw Mesh has hard edges → the glyph perimeter is
>   stroked with a thin **feathered egui line** (same color) to smooth it.
> - **Key corrections vs the source guide**: glyph cache lives in the APP
>   (`RefCell<FontManager>`), NOT on kernel `Text` (keeps it pure `Send+Sync`,
>   no `cad_kernel⇄cad_text` cycle); reuse existing draw path instead of a
>   bespoke GPU text pipeline; Windows fonts; CPU fallback kept.
> - **DEFERRED (P3c/P4)**: per-entity **bold/italic/outline-mode/line_width**
>   need new kernel `Text` fields (5 construction sites + DXF/RSM read at
>   app.rs:11135/20475, dxf.rs:442/1672, rsm.rs:919) + dialog wiring + field
>   serialization. Core text (position/height/angle/string/align/style) already
>   round-trips via existing serialization. Memory: `project_autorasm_text_gpu_ttf`.
>
> **2026-07-20 (b) — SELECTION METHODS (Fence/Window/Cross) + SELECT UX PUSHED
> to origin.** Commit `a6ef090` on `windows-ui-session-2026-06-20`; `--release`
> 0 errors. KERNEL_EDITS `#051`. Builds on the same day's `#047`–`#050` (below).
> - **Three selection methods, live for EVERY command that opens a select step**
>   (`select` + copy/move/rotate/scale/mirror/stretch/align/erase/…), as clickable
>   pill chips: **Window** (only dobjects fully inside the box), **Cross(sing)**
>   (anything the box touches), **Fence** (anything a 2-point line crosses).
>   Window/Cross already existed as typed commands (`armed_window_inside` forces
>   the mode); Fence is new — `Command::SelectFence`, token `fence` **only** (no
>   `f` alias: `f` = Fillet; chips send the full word and are gated to a live
>   session, so no collision). Fence test: kernel `intersect()` for stroked geoms
>   (line/arc/circle/ellipse/ellipsearc/polyline), `seg_crosses_bbox` on the
>   resolved bbox for point/text/dim/spline/hatch/block/wall; spatial-index cull;
>   two clicks **or** one drag; amber dashed rubber-band preview. Pill row is now
>   `[ Window / Cross / Fence / All / Before / None / Remove / AddMode ]`.
> - **Select step shows IN the pill** (`select_method_step`): the armed method's
>   live step (`window/crossing: click FIRST|OPPOSITE corner`, `fence: click
>   FIRST|SECOND point`) replaces the generic "select dobjects" — was only in the
>   history above. **Enter-repeat fixed**: the nine select sub-commands no longer
>   overwrite `last_command`, so idle Enter repeats the REAL command (e.g. move),
>   not the last method chip. Supersede exemption (#049) extended to
>   Window/Cross/Fence/Last so a chip mid-select doesn't cancel the op.
> - **Prompt de-clutter**: dropped "Enter to continue" / "[Esc=cancel]" from the
>   select-step prompts of copy/move/rotate/scale/mirror/stretch/align.
> - **Selection highlight redesigned** (render, CPU path): a selected dobject now
>   renders as a **pulsing grey** copy of its own shape — the old white dashed
>   overlay is gone (owner: hard to read). Blink kept but slowed **1.4 → 0.5 Hz**
>   at **~30 fps** (`request_repaint_after` 80→33 ms) for a smooth breath. The
>   fillet/chamfer/offset first-pick markers keep the dashed cue. **GPU-mode
>   selection is still solid amber** — the B25 instance cache can't blink without
>   rebuilding every frame (that's the round-2 "selection overlay" item).
>
> **2026-07-20 — P-TEST PERF ROUND-1 + COMMAND-LINE SELECT SUB-COMMANDS PUSHED
> to origin.** Pushed `3fd1917..e307bd4` on `windows-ui-session-2026-06-20`
> (HSI-Lighting/RUST-AutoRASM); `--release` 0 errors. KERNEL_EDITS `#047`–`#050`.
> Two clusters:
> - **Perf round-1 (1.5M dobjects).** New in-app **P-Test** benchmark
>   (`Tools ▸ Run P-Test`, 6-dobject cell → 500×500 array = 1.5M, GPU, scripted
>   zoom/extents/move; owner runs it, agent reads `%TEMP%\rust_cad_session.log`).
>   Findings + fixes: `add_window_selection` was **O(N²)** → HashSet dedup
>   (465k select **18.6 s → ~72 ms**, #047); **B25 Step-1 GPU instance-buffer
>   cache** reuses VBOs on static frames (build 98→35 ms, gpu 56→31 ms, extents
>   **23.6→39.8 fps**); **hover-snap decoupled** from the cache (drawn as
>   overlay) so mouse-move during a move-preview no longer rebuilds 1.3M
>   instances. The "2,800 ms/frame" scare was a `DYNAMIC_DRAW` buffer-reuse
>   STALL, not GPU work (proven with a `gl.finish()` gate). Full record:
>   `kernel mentor MD/RENDER_PERF_ROUND1_SUMMARY.md`. Next: B25 Step-2 re-anchor
>   (pan/zoom cache), selection-highlight overlay, LOD.
> - **Command-line select sub-commands + pill fixes.** Session Recorder now logs
>   the command-line PROMPT and the command SOURCE (typed vs rail/pill chip)
>   (#048). Restored the **[ All / Before / None / Remove / AddMode ]** clickable
>   row during ANY command's *select dobjects* step — for `select` AND
>   copy/move/rotate/mirror/scale/align/erase — as DISPLAY-ONLY over
>   `current_prompt`, with a supersede exemption so a sub-command mutates the
>   live selection instead of cancelling the session (#049). Fixed a **stale
>   pill** (superseding a command left its prompt painting the old name —
>   `supersede_active_command` now `clear_prompt()`s; Copy/Mirror use
>   `set_prompt`) and made the **Select/pointer rail glyph** start a real select
>   session so it reflects in the command bar (#050). Preserved throughout: idle
>   Enter = repeat-last-command, Shift-click = add, Alt-click = remove.
>
> **2026-07-17 — HATCH PERF + MOVE (B24) PUSHED to origin.** Three commits on
> `windows-ui-session-2026-06-20`; `cargo test -p cad_app` 70; `--release` 0
> errors. KERNEL_EDITS `#039`, `#040`.
> - **B24 — hatch-cache invalidation split** (`0e8a809`, KERNEL_EDITS #039). The
>   hatch-fill cache was cleared by `take(gpu_dirty)`, but `gpu_dirty` is set by
>   BOTH selection AND geometry — so clicking/box-selecting a dense-hatch drawing
>   re-generated every hatch and stuttered (GP1), the exact freeze the cache
>   exists to prevent. **Option B** (of the two the prompt offered): clear the
>   cache inside `ensure_index` on the index rebuild (`index_dirty`) and remove
>   the `gpu_dirty` clear. Rationale: `index_dirty` is a **load-bearing**
>   geometry signal (the index MUST rebuild on any geometry mutation), so it's
>   already set at every geometry site — verified incl. `apply_hatch`'s in-place
>   pattern edit (:7220) and new-hatch (:7236). Option A (a new `hatch_geom_dirty`
>   flag) has identical coverage but needed a ~56-site sweep with a real
>   miss→stale-hatch risk; B is 2 edits. `gpu_dirty` kept for its render role
>   (now set-but-unread; reset in the GL callbacks). **This is the FOUNDATION of
>   the perf cluster.** Out (→ B25): instance-buffer caching, `request_repaint`
>   gating.
> - **Hatch move now works** (`eb4e36c`, KERNEL_EDITS #040). Selecting a hatch and
>   moving it did NOTHING — a `Hatch` references its boundary by handle and has no
>   geometry, so `Geom::Hatch::translated` is a documented no-op (geom.rs:1100).
>   The kernel comment (geom.rs:625-630) named the fix as a TODO: do it at the app
>   level. `apply_move` now also translates the boundary dobjects of any selected
>   hatch (helper `move_targets_with_hatch_boundaries`, de-duped). Hatch and
>   boundary stay **2 SEPARATE dobjects** (owner constraint — nothing merged).
>   **Still no-ops:** rotate / scale / mirror on a hatch need the same treatment.
> - **Open issue logged** (`622b50b`, `coding agent md/OPEN_ISSUES.md`): **hatch is
>   effectively UNPICKABLE** — it overlaps its boundary so every click returns the
>   boundary; the hatch can't be selected (hence can't be alt-removed). Owner chose
>   behavior **A** (edge → boundary, fill interior → hatch) — which is ALREADY the
>   coded rule in `nearest_entity_under`, so the work is finding why the hatch
>   never wins. Two candidate blockers + a 10-second deciding test are documented
>   there. Related: `Geom::Hatch::bbox()` is degenerate `(0,0)` → hatches are
>   invisible to the spatial index and all hatch picking goes through an O(N)
>   re-resolve fallback (perf-cluster relevant). B24 and `eb4e36c` verified NOT the
>   cause.

> **2026-07-17 — CHAMFER (B18) + EXTEND (B19a) fixes PUSHED to origin.** Three commits on
> `windows-ui-session-2026-06-20`, all owner-verified in-app; `cargo test
> -p cad_kernel` 203, `-p cad_app` 66; `--release` 0 errors.
> - **Chamfer degenerate + first-pick** (`5cac57a`, KERNEL_EDITS #038): `ChamferOut.
>   bridge → Option<Geom>` (d1=d2=0 → `None`, no zero-length bridge; mirrors
>   `FilletOut::arc` r=0); all consumers guard `Some`. Fillet/chamfer first click
>   now validates the geom is filletable (`Line/Arc/Polyline/Wall`) — a
>   Text/Spline/Circle first pick is rejected in place instead of failing on the
>   second click.
> - **Chamfer d1=0 flow** (`8e52049`, from owner testing): entering/keeping a
>   first distance of 0 auto-sets d2=0 and SKIPS the second-distance prompt
>   (AutoCAD-style sharp corner); `apply_chamfer_*` force trim when d1=d2=0 (a
>   sharp corner only exists by trimming to the meeting point — no-trim + no
>   bridge was a silent no-op).
> - **Extend gaps** (`3798783`, Farzad §3, cad_kernel — no KERNEL_EDITS): new
>   `EllipseArc` extend arm in `extend_to` (parameter-space analogue of the Arc
>   arm; needed NO new intersection code — ellipse∩{line,arc,circle,ellipse} all
>   already exist). Explicit `Circle`/`Ellipse` "can't extend a closed …" errors
>   + a clearer catch-all. `apply_extend_pick` gained trim-parity diagnostics
>   (pure logging). LEFT (noted): arc/polyline wrong-end tangent heuristic (FIX 3,
>   risk > reward). OUT (→ B19b): spline/hatch-as-cutter, polyline interior extend.

> **2026-07-17 — KERNEL SCALE-TOLERANCE FIX (WP0.2/G1/G2/G4) PUSHED to origin.**
> Commit `8e3120a` on `windows-ui-session-2026-06-20`; `cargo test -p cad_kernel`
> 199 (194 prior + 5 scale tests, no regression); `--release` 0 errors. NO
> KERNEL_EDITS entry (pure cad_kernel geometry). Absolute epsilons didn't scale
> with coordinate magnitude, so at survey scale (~1e6) real intersections /
> tangents / fillets were silently dropped. Propagated the scale-relative pattern
> `intersect_line_circle` already used:
> - **WP0.2** `math::scaled_tol(m) = 1e-6·m.max(1.0)`; migrated the exemplar to it.
> - **G2** `intersect_circle_circle` far/inside/tangent gates → `scaled_tol(r1.max(r2))`.
> - **G4** fillet tangent-accept → `scaled_tol(r)`; `line_line` now normalizes its
>   directions before the denom test (raw segment vectors made the parallel gate
>   scale with length).
> - **G1** `newton_roots_periodic` gained a `residual_tol` param.
>   `intersect_circle_ellipse` passes `1e-6·char²` (squared-distance residual).
>   **DEVIATION (flagged for mentor):** `intersect_ellipse_ellipse` passes a FIXED
>   `1e-6` — its residual is the DIMENSIONLESS ellipse-implicit form (O(1) at any
>   scale), so `char²` would admit false roots. The two `snap.rs` newton callers
>   (length² residuals) kept at `1e-6` with `TODO(B16)`.
> Scale tests (circle∩circle tangency, circle∩ellipse, ellipse∩ellipse, diagonal
> r=5 fillet) all pass at 1×/1e3×/1e6×. **Open for mentor:** confirm the
> ellipse∩ellipse fixed-`1e-6`; decide whether B16 sweeps the remaining fillet
> `line_circle`/`circle_circle` cutoffs + the snap callers.

> **2026-07-16 — ASYNC HATCH CANCEL FIX (A1/A2/A3) PUSHED to origin.** Commit
> `6b6b165` on `windows-ui-session-2026-06-20`; `cargo test -p cad_app` 65/65;
> `cargo build --release` 0 errors. `KERNEL_EDITS.md #037` (tool-state/async).
> The async hatch-trace worker could materialize a **cancelled/superseded**
> `Success` into `self.doc`, breaking Background-Ops invariant I-3
> ("cancel = drop the result"). Fixes: new shared helper `cancel_hatch_worker()`
> (sets `op_cancel` AND drops the receiver → `poll_hatch_worker` early-returns
> when None, so a stale result can't apply), called from Esc (A1) and — before
> the `active` early-return, since a lone trace leaves `active == false` (no
> `Tool::Hatch`) — from `supersede_active_command` (A2). A3: the worker body runs
> under `catch_unwind` and a panic becomes a `Failure`, and poll's `Disconnected`
> arm now falls back to the cheap auto-islands path instead of the hatch silently
> vanishing. NO generation token (dropping the receiver suffices). Deferred to
> **B22b** (mentor queued `WP_ASYNC_EPOCH_PROMPT.md`): worker JoinHandle (A4),
> `op_cancel` Ordering (A5), shared-cancel orphan (A6), recorder A8/A9. Owner
> runtime verify pending (Esc as a trace finishes; new command mid-trace).

> **2026-07-16 — DXF INTEROP MILESTONE (block INSERT + D1 + D2) PUSHED to
> origin.** Farzad §1 interop, kernel-mentor-ruled (`kernel mentor MD/
> DXF_INTEROP_RULING_MENTOR.md` + `WP_DXF_D1/D2` prompts). Six commits
> `ec5a260 → 5839654` on `windows-ui-session-2026-06-20`; `cargo build
> --release` 0 errors; suites green (cad_kernel 194, cad_io 36, cad_app 62).
> - **Block INSERT** (`ec5a260`) — the writer exploded `BlockRef`s to world-space
>   entities, losing block identity. Now writes a BLOCKS section + emits each
>   instance as an `INSERT` (exact inverse of the reader's decode, incl. the
>   mirror/π-rotation factoring). Owner-verified in AutoRASM.
> - **D1 — AutoCAD-openable DXF** (`ff956da`/`b83f124`/`a145bea`, owner-verified
>   in AutoCAD). Our minimal DXF was rejected by AutoCAD's DXFIN in three gates,
>   fixed iteratively: (1) full AC1015 TABLES (VPORT/LTYPE/LAYER/STYLE/VIEW/UCS/
>   APPID/DIMSTYLE/BLOCK_RECORD) + synthesized hex handles (`5`, `$HANDSEED`=max+1)
>   + `100` subclass markers + `330` ownership; (2) an OBJECTS section (root dict
>   → ACAD_PLOTSTYLENAME → a Normal `ACDBPLACEHOLDER`) + layer `390` plot-style
>   pointer + `$PSTYLEMODE`; (3) synthesize the mandatory default layer **"0"**
>   (this codebase's default layer is "LAYER B", not "0"). Handles are write-time
>   only, never persisted; the reader ignores handles/100/new tables so it stays
>   green. See [`project_autorasm_dxf_autocad` memory] for the full gate list.
> - **D2 — SOLID hatch export** (`5839654`, owner-verified: fill appears in
>   AutoCAD). Writer dropped every hatch (`Geom::Hatch(_) => {}`). Added a SHARED
>   kernel resolver `cad_kernel::resolve_hatch_loops(hatch, doc)` (new
>   `hatch_resolve.rs`, a verbatim lift of cad_app's private resolver);
>   `App::resolve_hatch_loops` now DELEGATES to it so render + DXF resolve fill
>   loops identically. The DXF arm emits a real `AcDbHatch` SOLID (boundary
>   polyline paths). WRITE-ONLY / SOLID only — no HATCH reader, named/line
>   patterns deferred. App's other loop helpers left with a `TODO(consolidate)`
>   (flagged to the mentor) rather than migrating ~37 call sites.
> - **Still open (own WPs):** D3 real DIMENSION+DIMSTYLE (today only the TEXT
>   label exports); A1 hidden-hatch-not-selected-into-block (cad_app, needs a
>   product ruling — D2 can't put a hatch into a block that never contained it).

> **2026-07-16 — UNDO CLUSTER (B11 + B12 + B13) PUSHED to origin.** Three
> Farzad-Bugs-§2 undo batches on `windows-ui-session-2026-06-20`, all in
> `cad_app/src/app.rs`, all with `cad_app` tests (suite 62/62 green,
> `cargo build --release` 0 errors). Logged `KERNEL_EDITS.md #034–#036`.
> - **B11 — per-command drawing undo** (`685badb`, WP1.9). Drawing tools
>   committed with NO snapshot, so Ctrl+Z reverted *all* recent draws to some
>   earlier snapshot. Added `add_dobject_undoable` (snapshot once per finished
>   single-object draw) + a snapshot at LINE/WALL **chain-start** — so one
>   Ctrl+Z undoes a whole multi-segment line while mid-draw "U"
>   (`command_internal_undo`) still steps back segments. Hatch left alone (owns
>   its undo). `KERNEL_EDITS #034`.
> - **B12 — undo coverage** (`3934f92`). (A) **Layer ops** (add / delete+remap /
>   👁❄🔒 toggles / color / linetype / rename) had no undo — added guarded
>   `snapshot_doc()` at each real mutation (toggles deferred out of the
>   `get_mut` borrow; pure active-layer *selection* not snapshotted). (B)
>   **Offset `u`** hardened to mirror `do_undo` (bounded redo push + selection
>   clear) — *finding:* that 4864 branch is shadowed by `command_internal_undo`
>   §3 (already `do_undo`) except while `tool==Polyline`, so the live path was
>   already correct; the edit is defensive. (C) **Parametric solve** no longer
>   clears redo on *every* solve — snapshots the pre-solve state only when
>   `geom_signature` actually changed. `KERNEL_EDITS #035`.
> - **B13 — undo robustness** (`ad6732d`). (1) 15 modify-op error paths rolled
>   back with an inline `undo_stack.pop() { self.doc = prev }` that restored the
>   doc but left the spatial index / GPU / cached intersections stale (wrong
>   hit-tests until the next mutation) → new `rollback_doc()` helper routes all
>   15. (2) `do_undo`/`do_redo` now poison `underlay_sig` so a raster underlay
>   restored from history rebuilds instead of serving stale textures (Arc-ptr
>   ABA in the cache signature). No app-side block-lookup cache exists (blocks
>   live in `doc`). `KERNEL_EDITS #036`.
> - **Deferred (tracked as B13b):** hatch-preview snapshot interleave — NOT
>   touched in this cluster.

> **2026-07-15 (evening) — post-merge stabilization batch PUSHED to origin.**
> After the dokkandar merge (below), a run of Farzad-bug / kernel-hardening
> batches shipped (all on `windows-ui-session-2026-06-20`, pushed):
> - **DXF data-loss fixes** — reader **TEXT** arm (`8a66c15`, text + dimensions-as-
>   labels no longer dropped on import) and **SPLINE** writer+reader round-trip
>   (`93edc2b`, rational + non-rational). *Still open (tomorrow+): DXF BlockRef
>   INSERT/BLOCKS, full DIMENSION entity, property gaps 420/370/48.*
> - **Command-hijack** (`7b041fe`) — `supersede_active_command` now cancels a
>   parked BLOCK/INSERT + menu actions supersede first; WP0.1 anti-drift test.
> - **Kernel panics** (`d93de48`) — stale-grid snap OOB filter (P2) + near-zero-
>   sweep `split_at` clamp guards (G3).
> - **GPU fail-soft** (`fe9f6d9`, GP4/WP1.7) — fallible GL init + poison-tolerant
>   PaintCallback locks + main-thread auto-revert to CPU with a notice; GLES
>   shader variants deferred.
> - **Test hygiene** (`66e5bee`) — stale `layer_round_trip` fixture fixed post-
>   WP6.1 (`cargo test --workspace` green).
> - Logged in `KERNEL_EDITS.md #031–#033`. `cargo build --release` 0 errors;
>   workspace tests green. **NOT started (tomorrow): drawing-undo / B11** — its
>   prompt is `kernel mentor MD/WP_DRAW_UNDO_PROMPT.md`.

> **2026-07-15 — DOKKANDAR MERGE (Phase 6) landed locally (not pushed).** Merged
> `dokkandar/main` (`git merge`, **0 conflicts**, gate `duplicate_dobjects(&` == 6,
> all our rails/command-bar/hatch/dock/text work intact) + kernel §5 fix. Commits:
> `126a4af` WP6.1 (Document::push → pure append; stamp fresh draws at app layer via
> `stamp_fresh_style`), `452131d` the merge, then WP6.2 mirror fixes. WP6.2
> `duplicate_dobjects` hatch remap (6 paths) + WP1.6 polyline-bulge / WP2.3
> ellipse-arc-handedness mirror fixes; WP6.3 array memory guard; WP6.4 extension
> tracking + §4.4 tracked-commit fix (both `click_world` bindings). See
> `KERNEL_EDITS.md #027–#030` + `kernel mentor MD/DOKKANDAR_MERGE_SPEC.md`.
> `cargo build --release` 0 errors; `cargo test -p cad_kernel` 187 passed. The §6
> **runtime** checklist (hatch-copy 6 paths, §5 red-copy, mirror-bulge, ext-track
> lands on ray, array-guard) is handed to the owner. **Not pushed** (owner pushes).
> Also parked locally (pre-merge WIP): dock-stacking Phase 1 + Text-dialog issues
> (see `TEXT_DIALOG_ISSUES_FOR_MENTOR.md`).
>
> **2026-07-15 — cleanup (pushed):** removed the temporary panic hook from
> `cad_app/src/main.rs` (crash logging, if ever wanted, belongs in
> `dbg_recorder`, not an ad-hoc `main.rs` hook); **`kernel mentor MD/` is now
> git-tracked** so the mentor's review trail (CODING_INSTRUCTION_PATH,
> KERNEL_REVIEW_FINDINGS, DOKKANDAR_MERGE_SPEC, the `*_PROMPT.md` handoffs)
> persists on clone/merge; `crashlog.txt` + `panic_log.txt` added to
> `.gitignore` as runtime artifacts.

Read this first. It is a status + orientation brief so another agent can pick up
the project without re-discovering everything. It states **what the project is,
how it's built, what's done, what's in flight, what's parked, and the rules that
must not be broken.** Written 2026-07-01, last updated 2026-07-09, against
branch `windows-ui-session-2026-06-20`.

> **Rules / conventions set this session (2026-07-08)** — full handoff for the
> mentor in **`MENTOR_UPDATE_FROM_CODING_AGENT.md`**:
> 1. **Command-line exception** — coding agent may edit the command engine
>    (`parser`/`run_command`/tool-state) for command-line work IF logged in
>    **`KERNEL_EDITS.md`**. UI *design* is still `mentor MD/`-only.
> 2. **After every push → refresh `PROJECT_REVIEW.md`** (and push the doc).
> 3. **Sub-command CHIP rule** (`CHIP_*` constants) — single-word clickable chips
>    in the live prompt; multi-word hints stay plain text.
> 4. **Live-prompt display rule** — glyph + COMMAND NAME + step + draw-method
>    buttons; the **current method's chip is accented**; method row shows on
>    every step.
> 5. **Defaults persist per command** — last-used method + last value become the
>    defaults via flyout/chip/typing; typing starts in the last-used method.
> 6. **Regression tests lock confirmed behaviours** — first `#[cfg(test)]` tests
>    landed (`circle_flow_tests`); `cargo test` now fails if they regress.

> **Since 2026-07-02 two large tracks landed:** (1) the **Command Registry**
> (Phases 0–7, complete) and (2) a **merge from the sibling fork
> `dokkandar/Auto_RASM`** bringing the full GPU renderer, two new crates
> (`cad_param`, `cad_raster`), DWG open, a raster→vector editor, and parametric
> mode. See §7. Both are pushed; features await the owner's visual verification.

> **UI thread — status 2026-07-08 (mentor-MD driven, app-layer).** `mentor MD/` is
> now the single source of truth for UI design (`mentor MD/_INDEX.md`; overlapping
> root docs bannered "superseded", commit `c95566b`). Landed since the last review:
> **Specs rail** (`26e3dea`, `e108d17`); **canvas icon-rails** — Zoom (`73e4fd9`) +
> Dimension (`22e59b5`) in a flush top dock (shared grip, bottom/right shadow,
> uniform icons); **`dim` command** loop + subcommands + Esc-exit + single
> radius/diameter leader (`d4ce425`); and the **command bar** rebuild — docked-only,
> running command in the pill (all commands, clickable `[options]`), zoom-in-pill,
> **F1 Command history** dialog, fixed 3-line height (`7502bd9`, `fe98725`).
> Reconciliation deltas the implementation settled are in each `mentor MD/` file's
> latest revision.
>
> **Command-line / live-prompt pass — status 2026-07-08 (pushed through `72d21de`).**
> The owner granted a **standing exception**: the coding agent may edit the
> command engine (`run_command` / tool-state) **for command-line work**, provided
> every such edit is logged in **`KERNEL_EDITS.md`** (new file at repo root — read
> it for the running list). Landed (`72d21de`): (1) **one-command-at-a-time
> dispatch** — `supersede_active_command()` makes a new command cancel ANY running
> command (draw/dim/text tool + every modify `*_state` + active select session),
> so modes no longer co-arm (dim lingering under offset, stale pill chip); a bare
> pickfirst selection is preserved (`select`→`move` still works). Covers CIRCLE
> (early-return flow) and a command verb typed/clicked mid-flow (cancels an
> armed-but-undrawn circle). (2) **LINE**: advancing prompt (first→next point),
> working **Close** (new `line_chain_start` + `line_close_chain`) and **Undo**.
> (3) **Sub-command chips** — live-prompt options render as light-gray
> button-chips (hover/press), centralized as `CHIP_*` rule constants applied by
> the shared `render_prompt_inline`; only single command words chip, multi-word
> hints (Esc/Enter, descriptions) stay plain text. **In progress:** a
> command-by-command live-prompt pass — each command's clickable options get
> phrased as `[Verb/Verb]` so they chip (LINE done; PLINE done). **Open:** `pedit`
> is the last early-return command not yet wired for supersede/label.
>
> **PLINE live-prompt pass — pushed through `d726255` (KERNEL_EDITS #006–#009).**
> Prompt cleaned (dropped Esc / vertex-count / Enter=finish noise; `Close` + `Width`
> now chips). Fixes: Close/keywords no longer swallowed by a pending width entry
> (#006); a closed polyline WITH a width draws its closing edge — closing segment
> inherits the sticky width, not 0 (#007); width-strip render mitres the
> close-corner and floors half-width at ~1px so a 0-width segment shows as a
> hairline (#008); Close (typed + click-first-vertex auto-close) ends the command
> → tool exits to idle (#009). Sub-command **chip rule** also finalized (`CHIP_*`
> constants: 2px h / 1px v pad, 6px gap, trimmed+centred labels; single-word-only
> chips so Esc/Enter hints stay plain). **Deferred:** align LINE Close to exit like
> PLINE (currently keeps its tool active, #005); PLINE open-finish (Enter) exit.
>
> **Command switching + draw preview — pushed through `d1a92fe` (KERNEL_EDITS #010).**
> A command from a UI affordance (rail icon / command palette) now cancels the
> active drawing tool FIRST (supersede in `execute()`), so e.g. clicking the Arc
> glyph while PLINE is active starts the ARC command instead of PLINE's arc
> sub-mode. Supersede also resets PLINE sub-mode state and now COMMITS an
> in-progress PLINE/SPLINE draft as an open dobject (like Esc) — switching
> commands keeps what was drawn. Plus a live-preview render fix: the in-progress
> PLINE/SPLINE preview was gated on the cursor being over the canvas, so drawn
> segments vanished when the cursor left (e.g. over a rail); added off-canvas
> renderers (`draw_pline_committed_preview` / `draw_spline_committed_preview`)
> that keep the committed geometry + dots visible, hiding only the rubber-band.
> **Note:** menus still call `run_command` directly (not `execute`), so
> Draw-menu ▸ Arc while pline is active would still switch sub-mode — menu parity
> is a deferred follow-up.
>
> **CIRCLE live-prompt pass + FIRST regression tests — pushed through `5085e85`
> (KERNEL_EDITS #011).** Fixed the circle prompt "blink" (the per-frame
> `any_edit_active` guard didn't count `cmd_flow`/`zoom`/`var_set`, so it wiped
> flow prompts every frame). Circle pill now shows glyph + step + `[CR/3P/2P/TTR]`
> on every step with the current method in accent. Last-used method persists via
> the typed/chip paths (not just the flyout) and `circle` starts in it; last
> radius saved with `<r=…>` Enter-default. **Notable:** added the project's first
> `#[cfg(test)]` regression tests (`circle_flow_tests`, 3 tests via
> `CadApp::default()`) that lock these behaviours — the answer to "how do we
> trust confirmed changes persist": `cargo test` now fails if they regress.
> Extend this pattern as more behaviours are confirmed.
>
> **CIRCLE radius wording + RECTANGLE live-prompt + sub-commands — 2026-07-09
> (KERNEL_EDITS #012–#019, owner-verified; commit pending).** CIRCLE (#012): the
> radius/diameter step already accepted both a click and a typed value; reworded
> the prompt to "click a point or type radius" so both are obvious. RECTANGLE
> (#013–#019) — full live-prompt + sub-command build, all owner-verified:
> glyph in the pill, "Esc cancels" dropped, and four sub-commands as chips —
> **Dimension**, **Fillet**, **Chamfer**, **Width**. Geometry: one CLOSED styled
> polyline via `rect_polyline_styled` — Fillet rounds each corner with a
> `tan(22.5°)` quarter-arc bulge, Chamfer cuts 8 straight verts, Width sets a
> constant polyline width. Owner-driven refinements: **no trim/no-trim** — a set
> fillet/chamfer always applies (#014); the keyword check runs BEFORE value entry
> so a sub-command is never trapped as the wrong value, and a command verb typed
> mid-entry escapes cleanly (#015, #017); **corner style is per-command** — fillet
> and chamfer are mutually exclusive (latest wins), a fresh command / Esc resets
> them to 0, only pen **width** persists across commands (#018); the pill shows a
> live settings tag (`<r=…>` / `<d1=…, d2=…>` + `<w=…>`, zeros omitted). **Dimension**
> is two-click — first click anchors, a ghost preview mirrors the locked L×W into
> the cursor's quadrant, second click picks direction (#016). **Width** accepts a
> typed value OR two picked points (distance = width) with a live rubber-band
> (#019). Regression-locked: `rect_tests` grew to **13** (`CadApp::default()`);
> `cargo test -p cad_app rect` green. `rect_sub`/`rect_dim`/style reset wired into
> both `supersede_active_command` and the Esc handler.
>
> **SPLINE live-prompt Close / Undo — 2026-07-09 (KERNEL_EDITS #020, owner-verified;
> commit pending).** Dropped "Esc cancels"; the prompt now offers `[Undo]` (from
> the 2nd control point) and `[Close / Undo]` (from the 3rd), matching PLINE's
> chip style. **Undo** already existed (`command_internal_undo` pops a control
> point) — added a prompt refresh. **Close** (new `spline_close`): needs ≥3
> controls, appends the first control point so the curve returns to its start,
> commits a closed spline, and exits to idle — same end-behaviour as PLINE Close.
> (`Spline` has no `closed`/width field; closure = wrap the first point, a C0
> join.) **Spline Width was SKIPPED by owner decision** — splines carry no width
> geometry (only polylines do), matching AutoCAD. Regression-locked in
> `spline_flow_tests` (2 tests). **Standing rule reaffirmed:** any width/distance/
> radius/diameter prompt accepts a typed value OR a 2-point pick (already in
> rectangle Width + circle radius).
>
> **DRAW RAIL redesign — vertical left icon rail (mentor MD/DRAW_RAIL_MENTOR.md),
> 2026-07 (app-layer; owner-verified P1–P5, P6 landing).** Replaced the old
> horizontal draw grid with a slim **vertical, left-locked, full-height** icon
> rail (`render_draw_rail`; body `#1A2430`, zoom-rail-tone header with `+`/grip).
> The legacy Draw+Modify rail source is archived (out of build) at
> `cad_app/src/_archive/rails_legacy/`; the **Modify rail still runs live** from
> `render_command_rails`/`rail_inner` (its redesign is a later pass). Built to the
> spec: all **14 §3.1 glyphs** rewritten in `draw_draw_glyph` (one thin stroke,
> faint construction, cyan pick-nodes via the `dot` closure so menus/palette stay
> monochrome; Select = filled cursor, Text = serif T; `GLYPH_BOX_DRAW` 18→24);
> **method triangle → method flyout** (§4, circle/arc); **hover name-tip** (§5),
> **right-click Remove** (§6, danger red), **drag-reorder** with cyan insertion
> line (§7), **2-col overflow** (§8); the **`+` Add-glyph picker** (§9, 5-col grid,
> greyed=on-rail, Reset). All popovers use ONE flyout style (§10) via
> `flyout_single_line` / `flyout_methods` / `draw_rail_add_picker` (surface-3, 1px
> border, r4, soft shadow, hug sizing). **Order persists** across restart via a new
> `env.DrwRlO` setting. **No parser/run_command/tool edits** — rail layout state
> only (calls the existing `execute`/`dispatch_method`). Known: `polygon` glyph has
> no draw tool yet (dispatch is a no-op); Point node rendered at r1.5 not r2.3.
>
> **MODIFY RAIL redesign + ONE shared rail engine (mentor MD/MODIFY_RAIL_MENTOR.md),
> 2026-07 (app-layer; owner-verified).** Generalized `render_draw_rail` into a
> single **`render_tool_rail(is_draw)`** engine — `render_draw_rail` /
> `render_modify_rail` are thin wrappers, and the same helpers
> (`flyout_single_line` / `flyout_methods` / `tool_rail_add_picker`) drive both.
> The Modify rail is a full sibling with its OWN state: `modify_items` + new
> **`env.ModRlO`** + `modify_rail_*` menu fields. Legacy horizontal rails fully
> retired (`render_command_rails` now paints nothing; snapshot in
> `_archive/rails_legacy/`). **23 modify glyphs** rewritten in `draw_cmd_glyph` per
> §4/§5 — one `RAIL_ICON_STROKE` 0.75 stroke, envelope ±12, **cyan marks the
> operation** (Move & Rotate all grey); Erase + Match-properties are **exact
> traces** of the owner SVGs via a small `svg_subpaths` parser (auto-fit). Cyan is
> **rail-only** — a new `accent` param on `draw_cmd_glyph` greys the whole glyph in
> the picker/menus/palette. **Fillet + Array** show the method triangle → flyout;
> Array = **Rectangular + Polar** — but the Polar *geometry* is a **UI-only stub**:
> picking "Polar" records the method yet still dispatches the **base rectangular
> array**, so it does NOT build a circular pattern yet. The construction is a
> tool-layer follow-up (command-line exception → `KERNEL_EDITS.md`); tracked in
> `OPEN_ISSUES.md`. Applied to BOTH rails:
> **Close rail fully hides** (no stub; reopen from the View/Tools toggle),
> hover-only band, **even 2-column split** (`ceil(n/2)` → 23 = 12/11). No
> parser/run_command/tool edits.
>
> **Rail + command-bar polish, 2026-07-13 (`9d7aaf9`, owner-verified).** Final
> visual pass: (a) **accent-context fix** — the method-aware rail glyph now reads
> its accent from *where* it is drawn (cyan on the rail, grey in picker/menus), so
> a running-method glyph is no longer greyed on the rail; rail shadow via
> `paint_rail_shadow` on the bottom+right edges; a new **Selection** glyph traced
> from the owner SVG (2-triangle fill, −30%). (b) **Name-tip inverted** —
> `flyout_single_line` gains an `invert` param; the glyph name-tip renders on a
> light surface with dark text, anchored just below the glyph (grip/Remove stay
> dark). (c) **Command bar top-edge shadow** (COMMAND_BAR §3) — the hard 1px top
> border is replaced by a soft drop shadow on its canvas-facing edge via a new
> `paint_top_shadow` helper (top-edge sibling of `paint_rail_shadow`), painted on a
> Middle layer; no hairline between canvas and command bar.
>
> **Match-properties glyph — new brush artwork, 2026-07-13 (`b389d37`,
> owner-verified).** Replaced the old bristle-brush trace with the
> `match property brush.svg` composite (MODIFY_RAIL §5): **cyan brush head** (6
> subpaths), **grey stroke** handle/cap/ferrule + two corner-bracket squares, two
> **grey stroked arches** (arrow shaft + top sweep), and a genuine **grey
> filled-triangle arrowhead**. Normalized to centre `(303.5,421)`, fit to the ±11
> envelope. The arches are STROKED, not filled — filling a thin crescent
> mis-triangulates into an oversized blob (⚠ §5).
>
> **Inspector header → rail-style + left/right dockable, 2026-07-13 (`2718203`,
> owner-verified).** ONLY the header changed (type pill/sections/fields
> untouched). New `DockConfig.rail_header` flag routes the Inspector to a
> `rail_header_band()` (dock.rs): `#34414B` band at the rail header height (30),
> NO bottom hairline (soft drop shadow onto the body), title in the menu-bar
> CATEGORY font (`TextStyle::Button`), right-end grip → right-click → single-row
> **"Close"** flyout, **× dropped**; the whole band stays the drag handle. The
> shared `header_band()` (chrome + ×) still serves the Command palette/history.
> **Dockable RIGHT (default) or LEFT** via new `DockConfig.alt_region`: the host
> honors the stored edge and re-docks the float to whichever allowed edge it's
> near; a left-dock lands between the Modify rail and the canvas. New
> `paint_panel_shadow` casts the canvas-facing edge shadow (left+bottom when
> docked right, right+bottom when docked left). *(Supersedes `WORKSPACE_SYSTEM`
> "Inspector=Right".)*

> **Hatch dialog → Inspector-style panel + live preview, 2026-07-13
> (owner-verified).** Rebuilt the Hatch dialog (mentor MD/HATCH_DIALOG_MENTOR.md)
> as an Inspector-style panel: reuses the `rail_header` dock shell (title "Hatch",
> grip→Close, no ×), width 264; two glyph-only method buttons (Select cursor /
> Pick-point crosshair, hover-only backfill, active = cyan) + a Maintain-boundary
> checkbox; a 4-col **HATCH STYLE** grid (all `.pat` patterns, rectangular
> swatches **per-pattern normalized** to a uniform repeat count, 3 rows + right-
> gutter slider, cyan-selected); a **PARAMETER** section (cyan Angle dial + Scale
> box + Layer/Color bars using the Specs-rail dropdown arrow). Retired the old two
> floating windows + `polar_angle_picker`. **Live on-canvas preview** now renders
> the hatch on the boundary and updates with every param change; the **confirm
> panel is gone** (commit promotes the pre-hatch snapshot to undo; pick-point
> stays armed for multi-region) — tool-layer, **KERNEL_EDITS #021**. The Hatch
> command no longer force-opens the debug-log window (Debug menu only). Two
> follow-on fixes: **hidden dobjects are no longer pickable** (render/pick parity;
> the synthetic hatch boundaries stopped cluttering selection — **#022**) and
> **closed splines are valid hatch boundaries** (**#023**).
>
> **Hatch interaction model, 2026-07-14 (`86ba2de`, owner-verified).** The flow
> matured through review (**KERNEL_EDITS #024→#025**): the boundary is a dedicated
> set **decoupled from general selection** — fed only by the dialog's armed method
> (Select toggles a dobject, Pick adds a region) or a **pickfirst** selection at
> open — so other commands never leak in and the box coexists with them. A method
> is **armed by default** on open (last-used persists; default Pick point).
> **Apply keeps the box open**; **Esc exits the command** (clears the live prompt +
> boundary) but leaves the box open; the box closes **only** from the grip →
> Close. A **live command-bar prompt** shows a HATCH chip + clickable
> `[Select / Pick / Undo / Apply]` keywords (armed method accented, live count),
> driven by a `hatch_running` flag. Known deferred: the even-odd scanline can drop
> pattern lines that pass exactly through boundary vertices (rotating the angle
> fills them) — a separate geometry fix.

For deep detail, follow the links into the topic docs (indexed in §12). This doc
is the map, not the territory.

---

## 1. What the project is

**RUST-AutoRASM** — a 2D CAD application (AutoCAD-like) written in **Rust**, GUI
in **egui / eframe** (immediate-mode). It draws/edits *dobjects* (lines, circles,
arcs, ellipses, polylines, splines, hatches, walls, text, dimensions, blocks) on
a GPU-accelerated canvas, with an AutoCAD-style command line, left tool rails, a
right **Inspector** (properties) panel, layers, linetypes, and a variable system.

- Owner/context: HSI Lighting. Developer works on **Windows (MSVC toolchain)**;
  the project was originally developed on Arch Linux, so a few platform shims
  exist (see `PROJECT_NOTES.md`).
- Terminology is deliberate: the app calls its entities **"dobjects"** (never
  "objects") and the properties panel is the **"Inspector"** (never
  "Properties"). Honor this in UI text and docs.

---

## 2. Repo / workspace layout

Cargo workspace, members:

| Crate | Role |
|---|---|
| `cad_kernel` | Geometry + document model. `math.rs` (`Vec2`), `geom.rs` (`Geom` enum: Line/Circle/Arc/…), fillet, trim, modify, snap, parser. **No UI.** |
| `cad_snap` | Object-snap solving. |
| `cad_nurbs` | Spline/NURBS math. |
| `cad_io` | File I/O (DXF etc.). |
| `cad_wall` | Architectural wall logic (centerline → side lines; X-junction face solver). |
| `cad_param` | **(new, from the dokkandar merge)** Independent 2D geometric constraint solver for parametric sketches. Depends on `cad_kernel` for `Vec2` only; the core never depends on it. |
| `cad_raster` | **(new, from the dokkandar merge)** Raster→vector subsystem (image decode, analyze, layer-by-layer carve, trace to dobjects). Depends on `cad_kernel` + the `image` crate. |
| **`cad_app`** | **The application** — egui UI, tools, rendering, all interaction. This is where ~all recent work lives. |
| `cad_cli` | A headless CLI harness for the kernel. |

### `cad_app/src` modules
| File | What |
|---|---|
| **`app.rs`** | **The monolith (~30,200 lines).** `CadApp` struct + `eframe::App::update`, every tool, the canvas, all panels/menus, the Inspector. Most work happens here. |
| `main.rs` | Entry point + module list + `eframe` window setup. |
| `command.rs` | **Command Registry** (Phases 0–7) — a `CommandInfo` metadata registry (id/dispatch/title/icon/keywords/section/visible/enabled) + `Ctx` projection. Drives rails, menus, and the palette; `run_command`/parser untouched. See §7. |
| `param_editor.rs` | **(new)** Parametric constraint session/solver UI backing `cad_param` (standalone module). |
| `dock.rs` | **Unified docking abstraction** (`DockHost` trait + `EguiDockHost`). See §5. |
| `theme.rs` | **Design tokens** (color/spacing/radius + `typ` type-scale tokens) + `theme::apply(ctx)` global Visuals + `theme::install_fonts(ctx)` (embeds Geist + Geist Medium + JetBrains Mono). Single source for the look. |
| `gpu.rs` | **GPU renderer** — 5 instanced pipelines (circle / analytic arc / analytic ellipse / line / triangle-fill), camera-relative f32 coords. See §4. |
| `settings.rs` | Settings/variables page. |
| `varreg.rs` | Variable registry (240 vars; single source of truth for settings). |
| `aci_picker.rs` | ACI color-wheel picker. |
| `hatch_trace.rs` | Hatch boundary tracing worker. |
| `dbg_recorder.rs` | Session recorder — timestamped event log; the user dumps `=== SESSION DUMP ===` text to report bugs. |

> **Note on `app.rs`:** it is a very large single file. It is over the 256 KB
> read limit — read it with `offset`/`limit` or grep for the symbol you need.
> Do NOT try to read it whole.

---

## 3. Build & run

```bash
cd /d/HSI_cad_Rust-AutoRASM          # the Cargo.toml lives here, NOT in the parent
taskkill //F //IM rust_cad.exe        # kill any running instance FIRST (Windows exe lock)
cargo build -p cad_app                # binary is "rust_cad"
(cargo run -p cad_app >/dev/null 2>&1 &)   # launch detached
```

Gotchas:
- The binary is named **`rust_cad`**. A running instance **locks the exe**, so a
  rebuild fails with "failed to remove rust_cad.exe" until you `taskkill` it.
- The default shell working dir may be a parent (`D:\AndroidApps`) with no
  `Cargo.toml` — always `cd` into the repo in the same command.
- Windows line-ending warnings on commit (LF→CRLF) are benign.

---

## 4. Architecture at a glance

- **Kernel/app split:** `cad_kernel` owns geometry + the document; `cad_app`
  owns all UI/interaction and calls the kernel. Panels/UI must never reach into
  kernel internals beyond the public API.
- **Immediate-mode UI:** everything re-renders each frame in `update()`. State
  lives on the `CadApp` struct. There is no retained widget tree.
- **The big four dockable surfaces** — **left rails** (Draw + Modify tool icons),
  the **right Inspector**, and the **bottom command bar** — all now render
  through the one docking abstraction (`dock.rs`). See §5.
- **Theme:** `theme::apply(ctx)` installs the token palette as egui's global
  `Visuals` every frame, so menus/dialogs/buttons inherit the teal-navy theme.
  Components should read `crate::theme::*` tokens, not hard-coded hex.
- **GPU:** the canvas has a full instanced OpenGL renderer (`gpu.rs`,
  `GpuShapeRenderer`) — circles/arcs/ellipses drawn analytically (SDF), lines/
  splines/polylines/walls batched to a line pipeline, hatch/poché as fills, with
  camera-relative f32 coords for precision far from origin. **`RenderMode` is one
  mutually-exclusive axis — `Cpu` (egui painter) / `Gpu` (pipelines) / `Apx`
  (every dobject a single instanced dot).** Switch via the status-bar badges or
  Tools ▸ Debug radios (`set_render_mode`). A per-frame CPU draw-budget + advisory
  banners keep heavy drawings responsive.

---

## 5. Docking system — a hard architectural rule

> **The application must never depend on a specific docking engine.** `egui_dock`
> is the preferred *future* engine, but all code is written so another engine can
> replace it with minimal changes. This is a standing constraint from the owner.

Implementation: `cad_app/src/dock.rs`.
- `trait DockHost { fn show(ctx, cfg, state, open, body) -> Rect; }` is the
  **replaceable boundary**. `EguiDockHost` is today's hand-rolled impl; `HOST`
  is the active `const`. To swap engines, add another `impl DockHost` and
  repoint `HOST` — **call sites don't change.**
- `DockConfig` describes a panel: `id`, `title`, `badge` (header chip),
  `dock_region` (primary edge) + `alt_region` (optional 2nd allowed edge —
  **Inspector = Right *or* Left**, §7; command bar=Bottom, rails=Left),
  `rail_header` (rail-style vs chrome header — see below), size/min/max,
  `resizable`, `flush_body` (panel paints its own padding), `float_w`,
  `float_max_h_frac`.
- Behavior: drag the header out → floats; drag to an allowed edge and
  **release** → docks (docking only on release, never mid-drag, so a panel never
  grabs the wrong side). Undock lifts the float clear of the edge. When docked
  the host honors the STORED edge among the allowed set.
- `header_band()` is the ONE chrome header shared by the Command palette/history
  (title + × close, whole-band drag). `rail_header_band()` is the **rail-style**
  header (`DockConfig.rail_header=true`, Inspector only): `#34414B` band, no
  hairline (soft shadow onto the body), title in the menu-bar CATEGORY font,
  right-end grip → right-click → single-row "Close", **no ×**.

Full rationale/spec: [WORKSPACE_SYSTEM.md](WORKSPACE_SYSTEM.md).

---

## 6. The design system

A full design language was locked and is the authority for all UI:

- **[THEME_SYSTEM.md](THEME_SYSTEM.md) §5** — the **locked token registry**:
  spacing (4px compact scale), radius, teal-navy surfaces, cyan `#00E5FF` accent,
  text colors, type (Geist UI / JetBrains Mono data). Code side = `theme.rs`.
- **[INSPECTOR_DESIGN.md](INSPECTOR_DESIGN.md)** — the **Inspector rule**: every
  pixel value, the panel shell, sections, rows, specialized renderers, states,
  and a per-element measurement table. This is the current implementation target.
- **[inspector_mockup.html](inspector_mockup.html)** — a browser-inspectable
  mockup built to that spec (open in a browser, use devtools to measure).
- Companion architecture docs: [ARCHITECTURE.md](ARCHITECTURE.md) (index),
  [COMMAND_SYSTEM.md](COMMAND_SYSTEM.md), [PANEL_SYSTEM.md](PANEL_SYSTEM.md),
  [PLUGIN_API.md](PLUGIN_API.md), [CONTENT_STYLE.md](CONTENT_STYLE.md).

**Token discipline:** no raw hex or magic spacing numbers in components — add a
named token in `theme.rs` and reference it. Recent bugs traced directly to
values that were documented but never turned into tokens/applied.

---

## 7. Current state — recently completed (this session)

### 2026-07-03/04 — Command Registry + dokkandar merge (newest)

- **Command Registry — Phases 0–7 COMPLETE** (`cad_app/src/command.rs`, authority
  `mentor MD/COMMAND_REGISTRY_MENTOR.md`): a metadata registry (`CommandInfo` =
  id/dispatch/title/tooltip/category/icon/keywords/section/visible/enabled) built
  once; execution flows ONLY through an `execute(id)` seam → `run_command(cmd.
  dispatch)`. **`run_command` and the parser were never modified.** Powers the
  Draw/Modify **rails**, the **menus** (curated ordered id-lists, not category
  dumps), a per-command **method memory** (`command_method`), context
  **predicates** (`visible`/`enabled` fn-pointers over a read-only `Ctx`), and a
  fuzzy **command palette** (Ctrl+Shift+P). Non-negotiables: id ≠ dispatch; the
  registry holds no closures / `&mut CadApp`; `Ctx` is a projection, not a
  gateway. (The old §8 "roadmap: CommandRegistry" item is now this — done.)
- **Merge from `dokkandar/Auto_RASM`** (sibling co-dev fork; shared ancestor
  `e1b2380`). 13 commits pulled their work into our line. Landed: the **full GPU
  renderer** (§4) + `RenderMode::Apx`; **all backend crates taken wholesale**
  (kernel/io/wall/nurbs) + the **new `cad_param` and `cad_raster` crates**;
  **ellipse/ellipsearc parser fix (closed OPEN_ISSUES E1)**; hatch `.pat`
  extractor; grips drag-only; open zoom-to-fit; PLINE Esc; wall X-junction +
  explode; **DWG open** (external ACadSharp converter, cross-platform — added
  `tools/dwgconv/dwgconv.cmd` for Windows); the **raster→vector editor**
  (File ▸ Import ▸ Image, buffer/carve layers, underlays); **parametric
  constraint mode** (File ▸ New parametric sketch). Whole workspace builds +
  links. Method: our fork only ever diverged on `cad_app/{app.rs, command.rs}`,
  so every other file took ext's version conflict-free; only `app.rs` was
  hand-ported (cherry-pick fails — their commits sit on 47 others). **Convergence
  handoff for dokkandar:** [MERGE_HANDOFF_FOR_DOKKANDAR.md](MERGE_HANDOFF_FOR_DOKKANDAR.md).

### Earlier this session — docking / theme / Inspector

- **Unified docking** (`dock.rs`): Inspector, command bar, and both rails all run
  through `DockHost`. Per-panel single-edge docking, drag-float / drag-dock on
  release, unified header + full-width footer, 2-click rail-icon remove, stable
  rail columns (1 or 2, no scrollbar), and a shared theme.
- **Theme-token migration:** `theme::apply` global Visuals themes menus/dialogs;
  panel surfaces migrated off hard-coded hex; accent unified to `#00E5FF`.
- **Inspector redesign toward `INSPECTOR_DESIGN.md`:** header band 40 / title at
  panel-edge / spec type pill; panel padding 16 / 24; 4px rounded fields; spec
  swatches (13×13 @2px, 9px gap); caption section headers; explicit spacing
  tokens; a proper **GEOMETRY** block (editable X/Y + read-only Length/Angle);
  painted dropdown triangles (the `▾` char was tofu); Lt Scale text centered.
- **UI-inspect dev tool** (Tools ▸ Debug ▸ "UI inspect"): a devtools-style ruler.
  Every instrumented element records **rich, HTML-reconstructable** detail (box
  fill/border/radius/size, text content/color/font + measured padding, arrow).
  Hover = multi-line readout; click = logged with full box hierarchy into a
  copyable "UI Inspect Log" window (Copy-dump button). Built specifically so the
  owner can click a mis-sized box and paste an exact report.
- **Menus/popups on surface-3** (2026-07-02, commit `f071617`): `theme::apply`
  set `window_fill = SURFACE_3` (was SURFACE_2). egui 0.30 shares one
  `window_fill` across `Frame::window`/`menu`/`popup` (no menu-specific fill),
  so menus + comboboxes + dialogs all now read the popover tone and lift off the
  surface-1 panels (THEME_SYSTEM §5.3/§5.10; §5.9 treats dialogs as overlay too).
- **Real fonts loaded** (2026-07-02, commit `9898dca`): `theme::install_fonts()`
  embeds **Geist** (UI) + **JetBrains Mono** (data) via `include_bytes!` from
  `cad_app/assets/fonts/` and installs a `FontDefinitions` at startup (main.rs,
  before first frame) — Geist at front of Proportional, Mono at front of
  Monospace, egui defaults kept as fallbacks (THEME_SYSTEM §5.7). The app already
  uses `FontId::proportional()`/`.monospace()` everywhere, so this re-points all
  text at once. (Weight 500 was added next — see below.)
- **Geist Medium + `theme::typ` type tokens** (2026-07-02, commit `90443ed`):
  egui's `FontId` has no weight axis, so the spec's 500-weight roles couldn't
  render from Regular. Geist-Medium is embedded as its own named family
  `GeistMedium` (fallback chain GeistMedium → Geist → egui defaults); Monospace
  gets no Medium (both mono styles are 400, §5.7). A new `theme::typ` module
  exposes the six §5.7 roles as `FontId` tokens — `title` (Medium 16), `body`
  (Regular 13), `body_strong` (Medium 13), `caption` (Medium 11), `data_value`
  (Mono 12), `data_code` (Mono 11). Components call these instead of inline
  `FontId`s (§1). Infra only — no consumers in this commit.
- **Type-token sweep** (2026-07-02, commit `d2f00f6`): 36 clean call sites
  routed onto `theme::typ` — all `monospace(11/12)` → `data_code`/`data_value`
  (size-preserving, weight-unambiguous); Inspector labels/values (prop 13) →
  `body` (INSPECTOR_DESIGN §4); column/section headers (prop 11) → `caption`;
  dock header title → `title`, type pill → `caption`. Section/column headers
  now render **Medium** vs Regular body labels. Off-spec sizes, ambiguous
  weights, canvas text-entity rendering, and modifier-laden mono `RichText`
  were **left untouched** and reported for owner decisions (see §8).
- **`typ::hint` role added** (2026-07-02, commit `059e11d`): §5.7 gained a
  seventh role — `hint` = Geist Regular **11/400**, the lighter 11px counterpart
  to `caption` (11/500) for secondary/subtitle text. Doc + infra only.
- **Parked type-token decisions applied** (2026-07-02, commit `99c2392`,
  owner-verified): calls from §8 landed — `menu_heading` → `caption`; settings
  subtitle → `hint`; Hatch-library picker name labels (verified UI chrome, not
  canvas entities) → `body` (11px → 13px; grid checked OK); "✔ Confirm"/"✗
  Discard" dialog buttons → `body_strong`; angle `"{:.1}°"` and thickness
  `"t = …"` readouts → `data_value` (proportional → **Mono**, intended). Off-spec
  sizes + modifier-laden mono `RichText` remain owner-deferred (see §8).
- **UI-inspect spacing readout** (2026-07-02): the inspector now shows a
  devtools-style **gap dimension** when the pointer is in the whitespace between
  two captured boxes — amber fill + measure line + px label, vertical and/or
  horizontal. Lets row/section spacing be read directly and checked against the
  §5.1 tokens. New `pp_gap_dim` helper + overlay logic in `app.rs` (see §11).
- **Inspector template revision** (2026-07-02, per `INSPECTOR_DESIGN_MENTOR.md`,
  7 commits `16724c8`→`76f5eca`): shared docked-panel header band 40→**32**
  (`HEADER_BAND` token, affects Inspector + command bar + rails); Inspector min
  width 220→**264**; the **type pill** moved out of the header to a centered
  full-width capsule below it (`HEADER_TO_PILL`/`PILL_H`/`PILL_TO_SECTION`);
  **Line Type** = dash-preview-first + abbreviated name (`Div (s)`, full on hover);
  **Line Weight** = matched thickness bar + Mono value (shared `pp_preview_len`);
  **Visible** = 16×16 checkbox (accent/on-accent, Mixed=indeterminate);
  **coordinate fields** repainted as `pp_box` + frameless Mono-12 DragValue
  (`pp_num_field`, no more egui-default chrome), **column gap 12→8**, Start/End
  headers lighter (`COLUMN_HEADER` #66707A, 11/400); **1px section dividers** above
  every section but GENERAL. Type-specific sections (§6) deliberately left for
  later. Awaiting owner visual verification.

---

## 8. In progress / next

The active thread is **making the Inspector match `INSPECTOR_DESIGN_MENTOR.md`**
(the current authority — supersedes `INSPECTOR_DESIGN.md`), verified with the
UI-inspect tool (owner clicks a wrong box → Copy dump → paste → fix the token).

The template revision (shell, header, pill, GENERAL/GEOMETRY renderers) landed
2026-07-02 — see §7. Resolved there: ~~Linetype dash-first~~, ~~Lineweight bar~~,
~~Visible checkbox~~, ~~coordinate-field styling~~, ~~section dividers~~, header 32,
pill below header, min 264, column gap 8. **Remaining Inspector finish items:**
- Sweep every element's measured values against the spec with UI-inspect (owner).
- **Type-specific dobject sections** (spec §6) — defined later, one dobject type
  at a time (Hatch, Text, Wall, Dim, Block, Circle/Arc/…). Not yet built.

**Type-token follow-ups — OWNER-DEFERRED** (the ambiguous-weight + proportional-
number decisions from the `d2f00f6` sweep were resolved and applied 2026-07-02;
see §7. What remains is deferred to a later "size-normalization + §5.12 icon-
token" pass):
- **Off-spec sizes** (no matching token; left as-is): prop **12** (10238, 18814,
  13061, 24007) and 7/7.5/9/9.5/10/12.5/13.5/14/15/11.5 across command-rail
  glyphs, badges, dialog titles, settings rows, logo glyphs; mono **9/10** debug
  HUD readouts. Decide whether command-glyph/badge sizes get their own tokens.
- **Modifier-laden mono `RichText`** (`.monospace().small()/.strong()`, no explicit
  size): status-bar items + debug section headers — mapping would drop `.small`/
  `.strong` semantics; needs a token story for those.
- **Out of scope:** CAD text-*entity* rendering (`font_id_for_font_name`, dim
  previews) is user-sized canvas text, not UI chrome — not governed by §5.7.

Then: the broader roadmap — ~~CommandRegistry (registry-driven rails + menus)~~
**done, see §7**; a **PanelRegistry** (Inspector-as-a-panel), a Theme Editor
panel, window min/max/close buttons, and the parked geometry bug (below).

**Post-merge follow-ups (from the dokkandar merge, §7):**
- **Owner visual verification** of the merged features — CPU/GPU/APX rendering,
  DWG open, the raster editor, parametric mode, and the ellipse tool (E1). Not
  yet eyeballed.
- **Shortcut map** (accel → id) and **real predicates** for `visible`/`enabled`
  were flagged during the registry work but deliberately deferred — owner's
  separate decisions.
- **dokkandar reconciliation** — they pull our branch and resolve the ~16
  `app.rs` hunks per [MERGE_HANDOFF_FOR_DOKKANDAR.md](MERGE_HANDOFF_FOR_DOKKANDAR.md)
  (take ours, except their recorder logging + wall-face rendering).

---

## 9. Held / open issues (do not claim fixed)

Living tracker: **[OPEN_ISSUES.md](OPEN_ISSUES.md)**. Highlights:

- ⏸ **HELD (shared root cause — "content drives panel size"):** docked Inspector
  resize won't shrink below content min width; floating Inspector header isn't
  full-width for wide selections; floating Inspector height doesn't visibly cap
  at 50%. To be fixed as one pass (flexible/clipping rows) — deferred by owner
  until the rest of the Inspector redesign is done.
- 🔴 **FILLET line ↔ polyline** produces a wrong result (explode-first works).
  Needs a session dump + the polyline's vertex data to diagnose.
- 🟡 Various fillet/chamfer edge cases; groups/hatch persistence; QAT persistence;
  custom title-bar window buttons (needs an owner A/B decision).

---

## 10. Conventions & rules

- **Terminology:** "dobject" not "object"; "Inspector" not "Properties";
  "DObject Snap" not "Object Snap"; "Delete" as the canonical verb; "Mixed"
  unifies "\*VARIES\*".
- **Design tokens over magic numbers** (§6).
- **Docking engine independence** (§5) — never hard-wire `egui_dock` or any
  engine into call sites.
- **[AGENTS.md](AGENTS.md)** — 21 coding/architecture/quality rules from the
  project. ⚠️ Some describe an older `.so`-plugin architecture; verify against
  the current `cad_kernel`/`cad_app` layout before enforcing literally.
- When applying spacing/token changes, **don't alter composition/design intent**;
  flag clashes before applying.
- **Don't claim something is fixed** until the owner confirms — several items
  looked done but regressed; the owner verifies visually.

---

## 11. Diagnostic tools (use these to verify)

- **UI inspect** (Tools ▸ Debug ▸ "UI inspect (element sizes)") — the ruler + the
  copyable "UI Inspect Log". Best way to check the Inspector against the spec.
  Hovering a box highlights it (cyan) with a size/detail tooltip; **pointing in
  the whitespace between two boxes draws an amber spacing dimension** (fill +
  ticks + px label) for the vertical and/or horizontal gap — so row/section gaps
  can be read straight off the screen and checked against the §5.1 tokens
  (`ROW_GAP` 8, `GROUP_GAP`/`SECTION_GAP` 12). Impl: `pp_gap_dim` + the overlay
  block in `app.rs`. The **UI Inspect Log** window has a title-bar **× close**
  that turns the whole tool off (overlay + window); re-enable from Tools ▸ Debug.
- **Session recorder** (`dbg_recorder.rs`) — Start/Stop, then the owner pastes
  `=== SESSION DUMP ===` text. Gestures/geometry are logged for bug repros.
- **Screen Stats / Render mode / Trim & Hatch debug logs** — under the same
  Debug menu.

---

## 12. Document index

| Doc | Topic |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | System architecture + index to the rest |
| [WORKSPACE_SYSTEM.md](WORKSPACE_SYSTEM.md) | Docking/workspace model (the `DockHost` boundary) |
| [COMMAND_SYSTEM.md](COMMAND_SYSTEM.md) | CommandRegistry design (commands drive rails + menus) |
| [COMMAND_REGISTRY_MENTOR.md](mentor%20MD/COMMAND_REGISTRY_MENTOR.md) | **Command Registry — FROZEN spec, the authority** (Phases 0–7, now implemented) |
| [PANEL_SYSTEM.md](PANEL_SYSTEM.md) | Panel trait/registry, Inspector as a panel |
| [THEME_SYSTEM.md](THEME_SYSTEM.md) | **Locked design tokens (§5)** |
| [INSPECTOR_DESIGN_MENTOR.md](mentor%20MD/INSPECTOR_DESIGN_MENTOR.md) | **Inspector rule — CURRENT AUTHORITY** (supersedes INSPECTOR_DESIGN.md) |
| [INSPECTOR_DESIGN.md](INSPECTOR_DESIGN.md) | Inspector pixel-level rule — **superseded**, historical reference |
| [inspector_mockup.html](inspector_mockup.html) | Browser-inspectable Inspector mockup |
| [PLUGIN_API.md](PLUGIN_API.md) | Plugin surface |
| [CONTENT_STYLE.md](CONTENT_STYLE.md) | Wording / number formatting |
| [OPEN_ISSUES.md](OPEN_ISSUES.md) | **Living bug/task tracker** |
| [MERGE_HANDOFF_FOR_DOKKANDAR.md](MERGE_HANDOFF_FOR_DOKKANDAR.md) | Reconciliation guide for the dokkandar fork merge |
| [RASTER_TO_VECTOR.md](RASTER_TO_VECTOR.md) | Raster→vector editor (the `cad_raster` subsystem) |
| [GPU_RENDER_UPDATE.md](GPU_RENDER_UPDATE.md) | GPU renderer change report |
| [Dobject_Properties.md](Dobject_Properties.md) | Per-dobject property schema |
| [SETTINGS.md](SETTINGS.md) | Variable/settings system |
| [AGENTS.md](AGENTS.md) | Coding rules (verify vs current arch) |
| [PROJECT_NOTES.md](PROJECT_NOTES.md) | Platform shims, misc notes |

---

## 13. TL;DR for the incoming agent

1. It's a Rust/egui 2D CAD app; the action is in **`cad_app/src/app.rs`** (~30k
   lines — grep, don't read whole) plus `command.rs` (registry), `dock.rs`,
   `theme.rs`, `gpu.rs`, and the new `cad_param`/`cad_raster` crates.
2. Build: `cd` to repo, `taskkill rust_cad.exe`, `cargo build -p cad_app`.
3. The **design system is locked** (THEME_SYSTEM §5 + INSPECTOR_DESIGN_MENTOR.md)
   — match it via **tokens**, verify with the **UI-inspect** tool.
4. **Never hard-wire a docking engine** (dock.rs `DockHost` is the seam); commands
   flow only through the registry's **`execute(id)` seam** — never touch
   `run_command`/the parser.
5. Respect the **terminology** and **don't claim fixes** before owner sign-off.
6. Two big tracks just landed (§7): the **Command Registry** (done) and the
   **dokkandar merge** (GPU/raster/param/DWG) — all pushed, awaiting the owner's
   visual verification. Older focus (Inspector finish, held items, FILLET bug)
   remains in **OPEN_ISSUES.md**.
