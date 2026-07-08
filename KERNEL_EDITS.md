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
