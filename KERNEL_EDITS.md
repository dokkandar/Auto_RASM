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
