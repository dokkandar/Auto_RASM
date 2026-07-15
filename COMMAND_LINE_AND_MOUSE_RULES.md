# Command Line & Mouse Click/Drag Rules — Reference

> ⚠️ **Part A (Command Line) is SUPERSEDED by `COMMAND_LINE_FOR_3D_AGENT.md`** — use that
> file instead. Part A contained an error (it claimed there is no Space-as-Enter;
> **Space IS Enter** — verified at `app.rs:12706` and `app.rs:25710`), and it pre-dates
> the HSI command-bar rework (live prompt in the pill, sub-command chips,
> one-command-at-a-time dispatch).
>
> **Part B (the Click/Drag Rule) is still current** and is not duplicated elsewhere —
> that half remains the reference.

**Purpose:** a code-referenced description of the **current** command-line and
mouse-gesture behaviour, so the 3D agent can reproduce the same feel. Two halves:

- **Part A — the Command Line:** how a typed line becomes an action.
- **Part B — the Click/Drag Rule:** how one mouse press+release is classified into
  *click* vs *window-drag* vs *grip-drag*, and when a point is captured on PRESS.

> **References** are `path:line — symbol`. Line numbers are accurate 2026-07-04 but
> drift; the **name is the stable anchor** — grep it if the line moved.
> **Not to be confused with `COMMAND_LINE.md`** in this repo, which is the *future*
> "CLI as an AI-pluggable subsystem" refactor spec (not yet built). THIS doc
> describes what exists today.

---

# Part A — The Command Line

## A.1 One entry point

Every typed submission goes through **one function**:
`cad_app/src/app.rs:3207 — fn run_command(&mut self, raw: &str)`

- The command-line widget is a normal `egui::TextEdit`; it submits on Enter, handing
  the buffer to `run_command`.
- ❌ **CORRECTION — the line below was WRONG.** ~~There is no Space-as-Enter in this
  codebase (that's a different project).~~ **Space IS Enter**: it submits a non-empty
  line (`app.rs:12706`) and acts as Enter on an empty one (`app.rs:25710`), both gated
  by `in_text_body` so Space stays a literal space while typing a TEXT body/height.
  See `COMMAND_LINE_FOR_3D_AGENT.md` §3.
- After a canvas click steals focus, `self.refocus_cmd = true` puts the caret back in
  the command line so typing keeps working.

## A.2 The intercept cascade (THE key architecture)

`run_command` is **not** just "parse then dispatch". It is an **ordered cascade of
early-returns**: before the generic parser ever runs, it checks *"am I currently
inside an active sub-state that should consume this input?"* — and if so, routes the
text there and `return`s. This is how modal sub-flows (circle, zoom, pedit, sysvar
entry, text body, fillet radius, …) capture typing without a global mode flag.

Order matters — earlier intercepts win. The cascade in `run_command` (top→bottom):

1. **Recorder log** (`CmdRun` event) — always first, `app.rs:3223`.
2. **SYSVAR value entry** — if `var_set_pending` is armed, the input is the new value
   (`app.rs` ~3235).
3. **Command-internal undo** — `"u"`/`"undo"` while a command is active reverses one
   step of THAT command (`command_internal_undo`, ~`app.rs:3271`).
4. **Command-internal-undo baseline capture** — a fresh top-level command records the
   undo depth + object count so its own `U` only reverses its own results (~`app.rs:3290`).
5. **Prompt-driven flow** (`cmd_flow`, e.g. CIRCLE) — if a flow is live, the command
   line IS its prompt → `flow_input_text(trimmed)` (`app.rs:3300`). Else `circle`/`ci`
   **starts** the flow (`circle_flow_start`).
6. **ZOOM flow** — `zoom_input_text` while `zoom_state != Off` (`app.rs:3312`).
7. **PEDIT flow** — `pedit_input` while `pedit_state != Off` (`app.rs:3320`).
8. …and further tool-specific intercepts (text body, fillet/chamfer radius, etc.)
   each following the same *"active? consume + return"* shape.
9. **Only if nothing intercepted** → the generic **parse + dispatch** (A.3/A.4).

> **Reuse takeaway:** model each modal sub-command as `state != Off` + an
> `xxx_input_text()` consumer, and give it an early-return slot in the cascade. Do not
> add a giant global `enum Mode`. The 3D agent should keep this same shape.

## A.3 The parser (kernel, pure)

`cad_kernel/src/parser.rs`
- `pub enum Command` (`parser.rs:26`) — the parsed IR (Line, Circle, Arc, Move, Copy,
  Trim, Hatch{pattern,scale,angle}, …).
- `pub fn parse(line: &str) -> Result<Command, String>` (`parser.rs:297`) — tokenises
  one line into a `Command` (or an error string).
- `Command::name()` and friends (`parser.rs:207`) give display strings.

The parser is UI-free and reusable as-is; a 3D command set can extend the same enum.

## A.4 Dispatch

Parsed commands are turned into app actions by
`cad_app/src/app.rs:10517 — fn dispatch_base(&mut self, cmd: &str)` and the
draw-tool setter `self.tool = match kind { ToolKind::Line => Tool::Line, … }`
(`app.rs:4429`). Ribbon/menu buttons go through a *preferred-method* wrapper
(~`app.rs:10515`) that may open a picker (arc method, circle method) and otherwise
falls back to `run_command`.

## A.5 The command registry (metadata)

`cad_app/src/command.rs` — a **metadata** registry, separate from execution:
- `CommandInfo` (`command.rs:79`) — `id`, `dispatch`, `title`, `tooltip`, `category`,
  `icon`, `keywords`, `section`, `visible(&Ctx)`, `enabled(&Ctx)`.
- `CommandRegistry { commands: HashMap<CommandId,…>, order: Vec<CommandId> }`
  (`command.rs:118`), with `by_category()` (`command.rs:140`) and
  `keywords_for()` (`command.rs:165`).
- Drives menus, the command palette (Ctrl+Shift+P), and fuzzy search. It does **not**
  execute — `dispatch` is a string handed to `run_command`. Single source of truth for
  "what commands exist + how they present".

## A.6 Coordinate entry & point answers

A prompt step that wants a point accepts EITHER a canvas click OR a typed coordinate:
- `cad_app/src/app.rs:871 — fn parse_point(s) -> Option<Vec2>` parses `x,y`.
- The flow's text consumer (`flow_input_text`, `app.rs:14527`) treats a typed `x,y` as
  a point answer in every step; a lone number is context (radius/angle), and it warns
  if a number is given where a coordinate is needed (`app.rs:14553`).

So clicks and typed coordinates are interchangeable — both funnel to the same
`flow_input_point` / point handler.

## A.7 Selection sub-command shortcuts

While the command line is focused **during a selection phase**, single letters are
intercepted as select sub-commands *before* the parser (`app.rs:3363`+):
`p`→previous, `l`→last, `d`→remove, plus `w`/`c` (window/crossing arm),
`a` (all), `b` (before), `n` (none). These set `armed_window_inside` etc. rather than
parsing as commands. (Case-insensitive; app intercepts before the parser.)

## A.8 Soft commands (transparent) — future

Not built yet: a leading `'` should SUSPEND the active command, run the soft command,
and RESUME (AutoCAD `'ZOOM`/`'-LAYER`/`'DIST`). It belongs as another early slot in
the A.2 cascade, but one that *saves and restores* the active state instead of
consuming the command. See `COMMAND_LINE.md` (refactor spec).

---

# Part B — The Click / Drag Rule

**The problem:** a single primary press+release can mean *click a point*, *pick an
object*, *drag a selection window*, or *drag a grip* — depending on the current phase,
modifier keys, motion distance, and hold time. All of this is decided in one place
each frame, in the canvas interaction block (`cad_app/src/app.rs` ~22949–23360).

## B.1 State captured at PRESS

Because egui clears its press origin on `drag_stopped()`, the app keeps its own:
- `press_pos: Option<(Pos2, Vec2)>` (`app.rs:1060`) — screen+world of the press.
- `press_time: Option<f64>` — timestamp of the press.

Both are read on the release frame, THEN cleared (order is critical — see the comment
at `app.rs:23098`; clearing before reading once silently ate whole drag gestures).

## B.2 The classifier inputs

Computed every frame (`app.rs:23074`+):
| Var | Ref | Meaning |
|---|---|---|
| `press_release_dist` | `23074` | pixel distance press→current (motion) |
| `shift_held` | `23081` | Shift forces a window-drag |
| `in_select` | `23082` | a select session is active (`select_mode != Off`) |
| `hold_threshold_passed` | `23097` | press held ≥ `SelDmTm` ms (default **250**, `varreg.rs:96`) |
| `in_click_only_phase` | `23118` | current phase captures ONE coordinate (draw tools + point-pick edit phases: move/copy base+dest, block base, insert, `cmd_flow`, zoom point, …) |
| `pointer_mode_idle` | `23163` | bare pointer (Tool::None, no edit phase, no select session) = the always-on selector |

## B.3 The decision

**Window-drag intent** (`app.rs:23180 — drag_intent_is_window`):
```rust
let drag_intent_is_window =
    ((in_select && hold_threshold_passed)          // select session + held long enough
     || (pointer_mode_idle && hold_threshold_passed)// naked-canvas drag = window
     || (shift_held && !in_click_only_phase))       // Shift forces it (no time gate)
    && press_release_dist > 1.0;                    // any real motion
let drag_was_a_click = drag_stopped && !drag_intent_is_window;   // otherwise a release = click
```

**PRESS-fires-click override** (`app.rs:23198`): in any `in_click_only_phase` (every
drawing tool + every point-pick), the click registers **at press time**, not release —
like AutoCAD's pickbox, pressing AT a point captures THAT point even if the cursor
drifts a few px:
```rust
let press_fires_click = in_click_only_phase;
let press_now = press_fires_click && primary_pressed() && resp.contains_pointer();
let click_now = if press_fires_click { press_now } else { click_now };   // 23203
let drag_was_a_click = drag_was_a_click && !press_fires_click;           // 23207 (no double-fire)
```

**Final:** `let click_fired = (click_now || drag_was_a_click) && …` (`app.rs:23349`) —
the single boolean that triggers point capture / selection (Part A of the shape doc,
§2).

### The rule, in prose
1. **Drawing / point-pick phase** → PRESS fires the click; a small drift never becomes
   a drag. (Visual cue: square+cross drafting cursor drawn iff `in_click_only_phase`.)
2. **Select session or bare pointer** → a press held ≥ `SelDmTm` and moved >1px is a
   **window drag**; anything shorter/stiller is a **click** (toggles the object under
   the cursor).
3. **Shift** anywhere outside a click-only phase → force a window drag (no time gate).
4. **Grips are drag-only** (`app.rs:23208`+): press on a grip → drag → release commits.
   A plain click never arms a grip (that caused stray warps).

## B.4 Window vs crossing (direction + override)

`cad_app/src/app.rs:7037 — fn add_window_selection(p1, p2, shift, alt, fresh)`:
```rust
let crossing = match self.armed_window_inside.take() {
    Some(true)  => false,        // typed `w` → inside-only window
    Some(false) => true,         // typed `c` → crossing
    None        => p2.x < p1.x,  // direction default: R→L = crossing, L→R = inside
};
```
- **L→R drag = inside/window** (only fully-enclosed objects); **R→L = crossing** (any
  touched). Typed `w`/`c` (A.7) overrides the direction and is consumed (`.take()`).
- `shift` adds to the selection, `alt` removes; `fresh` replaces.
- The recorder logs the full decision (`MODE=crossing REASON=direction-default …`) so
  "I dragged crossing but got 0 hits" is diagnosable.

## B.5 The release-swallow guard

`pending_release_swallow: bool` (`app.rs:1470`): a press-fires-click point-pick
captures on the PRESS frame and clears its phase flag there, so the RELEASE frame can
re-enter pointer mode. Any handler acting on the release must honour this flag or it
double-acts (this bit the grip handler once). Watch the recorder for a
`grip_drag false → true` timestamped tens-of-ms *after* a same-timestamp PRESS+CLICK
pair — that's the release tail, not a new action.

## B.6 The gesture recorder (debugging aid)

`cad_app/src/app.rs:8725 — fn dbg_emit_pending_gesture()` emits the `🔍 GESTURE` line
(press/release world, `motion_px`, `select_mode`, `tool`, selection before→after, and
a `verdict`). `egui_drag_stopped = motion_px > 5.0` (`app.rs:8789`). The verdict lines
(NOOP/OK) inspect selection only — treat them as a hint, not ground truth.

---

# Part C — What the 3D agent should reuse

1. **One `run_command`-style entry** + the **intercept cascade** (B.2). Model every
   modal sub-command as `state != Off` + an `xxx_input_text()` consumer with an
   early-return slot; never a global mode enum.
2. **Reuse the kernel parser** (`parser.rs`) — extend `Command` for 3D verbs.
3. **Keep the registry** (`command.rs`) as the single source of "what commands exist";
   it drives menus + palette and never executes.
4. **Reproduce the click/drag classifier verbatim in spirit** — the same four inputs
   (`in_click_only_phase`, `in_select`/`pointer_mode_idle`, `hold_threshold_passed`,
   `shift_held`) and the two rules: *drafting/point-pick = press-fires-click*,
   *select/bare-pointer = time-gated window drag*. Keep the `SelDmTm` gate and the
   L→R-window / R→L-crossing direction default. In 3D, a "window" becomes a
   screen-space rubber-band tested against projected bounds.
5. **Grips drag-only**, and honour a `pending_release_swallow` equivalent so a
   press-captured point doesn't also trigger a release-frame selection.

### Quick reference index
- Command entry — `run_command` `app.rs:3207` · submit `app.rs:10924`
- Parser — `Command` `parser.rs:26` · `parse` `parser.rs:297`
- Dispatch — `dispatch_base` `app.rs:10517` · tool-set `app.rs:4429`
- Registry — `CommandInfo` `command.rs:79` · `CommandRegistry` `command.rs:118`
- Coord entry — `parse_point` `app.rs:871` · `flow_input_text` `app.rs:14527`
- Select shortcuts — `app.rs:3363`
- Classifier — `press_release_dist` `23074` · `in_click_only_phase` `23118` ·
  `pointer_mode_idle` `23163` · `drag_intent_is_window` `23180` ·
  `press_fires_click` `23198` · `click_fired` `23349`
- Window/crossing — `add_window_selection` `app.rs:7037`
- Release guard — `pending_release_swallow` `app.rs:1470`
- Gesture recorder — `dbg_emit_pending_gesture` `app.rs:8725`
- `SelDmTm` default 250 ms — `varreg.rs:96`
