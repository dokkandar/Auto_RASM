# The Command Line — Definitive Guide for the 3D Coding Agent

**Goal:** build a command line **identical** to this repo's. This is the single
consolidated source. It reconciles the older docs, which overlap and **disagree** —
where they conflict, **this file wins** because every claim below was re-verified
against the code on 2026-07-15 (post the HSI `d6e410d` UI merge).

### Which doc is which (read this first)

| Doc | Status | Use it for |
|---|---|---|
| **THIS FILE** | ✅ current, verified | building the command line |
| `coding agent md/COMMAND_LINE_CURRENT.md` | ⚠️ **stale** (pinned to `b952aaf`, 2026-06-24; pre-dates the command-bar rework) | historical detail only |
| `coding agent md/COMMAND_LINE.md` | 📐 **future refactor spec — NOT built** + a good built-vs-awaiting inventory | the roadmap, not the code |
| `COMMAND_LINE_AND_MOUSE_RULES.md` | ⚠️ **superseded by this file** for Part A; its Part B (mouse) is still good | the click/drag classifier |
| `coding agent md/KERNEL_EDITS.md` | ✅ current | HSI's 25 numbered command-line/tool-state changes |
| `mentor MD/COMMAND_BAR_MENTOR.md` | ✅ current | the command bar's **UI design** rules |

> **Corrections this file makes to the older docs — do not re-inherit these bugs:**
> 1. `COMMAND_LINE_AND_MOUSE_RULES.md` claims *"there is no Space-as-Enter"*. **Wrong.**
>    Space **is** Enter (§3). Verified at `app.rs:12706` and `app.rs:25710`.
> 2. `COMMAND_LINE_CURRENT.md` says the prompt goes in the history log. **No longer
>    true** — the prompt is now **live in the command pill**; history is past output
>    only (§7).
> 3. Neither old doc has **one-command-at-a-time** dispatch (§6) — a core invariant added
>    by HSI (`KERNEL_EDITS #002`).
>
> Line numbers are 2026-07-15 and **drift** — the **function/type name is the stable
> anchor**. Grep the name.

---

## 1. The 10-second model

```
 keystrokes ─▶ self.cmd ──Enter/Space (non-empty)──▶ run_command(raw)
                  │                                       │
                  │                             ┌─────────┴──────────┐
                  │                      intercept cascade?     parse + dispatch
                  │                     (flow/zoom/pedit/         (cad_kernel::
                  │                      sysvar/sub-keywords)      parser::parse)
                  └──Enter/Space (EMPTY)──▶ update() trigger cascade
                                            (finish draw / advance / repeat last)
```

Two entry points, and **you need both**:
- **Non-empty** input → `run_command()` — the intercept cascade, then parse+dispatch.
- **Empty** Enter/Space → a **separate** cascade in `update()`. Empty input **never**
  reaches `run_command`.

| Concern | Anchor |
|---|---|
| The one dispatcher | `cad_app/src/app.rs:3809 — fn run_command(&mut self, raw: &str)` |
| Pure parser | `cad_kernel/src/parser.rs:26 — enum Command` · `:297 — fn parse()` |
| Base dispatch | `app.rs:12175 — fn dispatch_base(&mut self, cmd: &str)` |
| Empty-Enter cascade | `app.rs:~25705` (`trigger`) |
| Prompt | `app.rs:3699 — set_prompt()` / `clear_prompt()` |
| Selection sessions | `app.rs:6121 — begin_selection()` |
| Metadata registry | `cad_app/src/command.rs` |
| Live-prompt chips | `app.rs:~23251` (`CHIP_*` consts, `render_prompt_inline`) |

---

## 2. Submission

The command line is one `String` (`self.cmd`) in a `TextEdit` inside the docked
command bar. It submits on **Enter** *or* **Space** (`app.rs:12703`):

```rust
let enter_pressed = (text_resp.lost_focus() && key_pressed(Enter))
                 || (text_resp.has_focus()  && key_pressed(Enter));
let space_pressed = text_resp.has_focus() && key_pressed(Space);
let in_text_body  = matches!(self.text_draft, TextDraftState::WaitingForString(_))
                 || self.text_waiting_height;
let submit_via_space = space_pressed
    && !self.cmd.trim_end_matches(' ').is_empty() && !in_text_body;
if submit_via_space { self.cmd = self.cmd.trim_end_matches(' ').to_string(); }
if enter_pressed || submit_via_space { /* run_command(take(&mut self.cmd)) */ }
```

After a canvas click steals focus, `self.refocus_cmd = true` returns the caret so
typing keeps working.

---

## 3. ⭐ Space = Enter (both halves)

This is real, load-bearing, and **the thing the old doc got wrong**. Two paths:

| Line state | Path | Behaviour |
|---|---|---|
| **non-empty** | `app.rs:12706` | Space **submits** the command (trailing spaces trimmed) |
| **empty** | `app.rs:25710` | Space acts as **Enter** for the trigger cascade (finish/advance/repeat-last) |

**The one gate that makes it safe — `in_text_body`.** While typing a TEXT body or a
text height, Space is a **literal space, never Enter**. Both paths check it
independently. Without the gate, the first space in `"Hello world"` fires the command
line. If you implement Space=Enter, implement this gate in the same commit.

```rust
let trigger = enter_now || (space_now && cmd_is_empty && !in_text_body);  // app.rs:25723
```

---

## 4. The intercept cascade (THE architecture to copy)

`run_command` is **not** "parse then dispatch". It is an **ordered cascade of
early-returns**: before the parser runs, it asks *"is a sub-state live that should eat
this input?"* — if yes, route + `return`. This is how ~14 modal flows own the command
line **without a global mode enum**.

**Order is load-bearing — the first match wins.** In `run_command` (top→bottom):

1. **Echo + recorder** — `DbgEvent::CmdRun` always fires first (`app.rs:~3823`).
2. **SYSVAR value entry** — `var_set_pending` armed → this input is the value.
3. **Command-internal undo** — `u`/`undo` while a command is live reverses one step of
   *that* command (`command_internal_undo`); falls back to global undo if none.
4. **Undo baseline capture** — a fresh top-level command records undo depth + object
   count so its own `U` only reverses its own results.
5. **`cmd_flow`** (CIRCLE) → `flow_input_text()` (`app.rs:16916`); else `circle`/`ci`
   **starts** it (`circle_flow_start`, `app.rs:16632`).
6. **ZOOM** → `zoom_input_text()` while `zoom_state != Off`.
7. **PEDIT** → `pedit_input()` while `pedit_state != Off`.
8. **Per-tool sub-keywords** — PLINE (`app.rs:~4470`), RECTANGLE, HATCH, SPLINE,
   fillet/chamfer radius, text body… each `state != Off ? consume + return`.
9. **Select-session letter rewrite** (§8) — rewrites, does *not* return.
10. **`parse(effective)` → supersede-previous (§6) → dispatch**.

> **Reuse rule:** every modal sub-command = `state != Off` + an `xxx_input_text()`
> consumer + one early-return slot. **Never** a global `enum Mode`. Also give each new
> flow an **empty-Enter arm** (§5) and an **Esc arm** (§9) — three places, always.

---

## 5. The empty-Enter/Space cascade (`update()`)

Empty input never reaches `run_command`; it means *"done / advance / repeat"*.

**⚠️ The invariant: ONE Enter = exactly ONE state transition per frame.** The handlers
are **mutually exclusive**. The program never auto-chains phases — only the user
terminates a session (memo: `feedback_rust_cad_user_terminates_sessions`). Roughly in
order: hatch pick-point session → block task recorder → draw tool first-point
(`feed_first_point_from_last`, `app.rs:16774`) → insert angle → ZOOM → PEDIT → PLINE
width/arc sub-flow → select-session 2-stage cancel → finish LINE/PLINE/SPLINE →
**repeat last command**.

---

## 6. ⭐ One command at a time (new — not in the old docs)

`KERNEL_EDITS #002`. A newly typed / rail-clicked top-level command **supersedes**
whatever is running (`app.rs:~5252`):

```rust
// Every mode that owns the command line already intercepted ABOVE and returned,
// so a successful parse HERE is a genuinely NEW command → cancel the previous one
// so no stale state bleeds in (e.g. `dim` leaving self.tool = Tool::Dim, which the
// pill chip reads; or `offset` leaving offset_state armed under the new command).
if matches!(&parsed, Ok(c) if !matches!(c, Command::SnapOverride(_))) {
    /* cancel_running_command() */
}
```

**Two deliberate exclusions — both "transparent, not new commands":**
- **Snap overrides** (`PER`/`TAN`/`END`…) — mid-pick modifiers (§10).
- **ZOOM** — transparent; its state intercepts earlier and never reaches here.

This is the seed of the future **soft/transparent command** model (§12): the cascade
already distinguishes *"new command"* from *"transparent modifier"*.

> **Commit-on-interrupt:** starting a real command during a PLINE/SPLINE draw
> **FINISHES** it — placed vertices are never discarded.

---

## 7. ⭐ Live prompt + sub-command chips (new — old doc is wrong here)

**The prompt is NOT in the history log.** (`COMMAND_LINE_CURRENT.md` §12 is outdated.)
Per `COMMAND_BAR §5`:
- **History log** = **past output only**, `CMD_HIST_LINES = 3` visible lines, F1 for full.
- **Live prompt** lives **in the command pill**, rendered by `render_prompt_inline`.

**The chip rule** (`app.rs:~23251`) — one source of truth for every clickable
sub-command:

> Only a **SINGLE command word** inside `[...]` becomes a clickable chip. **Multi-word**
> bracket content (`[Esc cancels]`, descriptions) stays plain muted text so it never
> becomes a dead button.

So a prompt like `pline (3 vert): click next [Arc/Halfwidth/Undo/Width | Enter=finish]`
auto-renders `Arc`/`Halfwidth`/`Undo`/`Width` as chips. **Clicking a chip routes back
through `run_command`** — identical to typing it. One path, not two.

**Consequence for you:** write prompts in the `[Verb/Verb]` convention and chips come
free. Change `CHIP_*` once and every command updates together.

---

## 8. Selection sessions + the letter rewrite

Edit commands are **select-first**: typed with an empty selection they start a session
(`begin_selection`, `app.rs:6121`) and stash the follow-up in `QueuedOp`; Enter runs it
against the basket.

**The letter rewrite** (`app.rs:5198`) — while `select_mode != Off`, a bare letter is a
**selection** sub-command, not the same-letter global command:

```rust
let effective = if self.select_mode != SelectMode::Off {
    match raw.trim().to_ascii_lowercase().as_str() {
        "w"        => "window",   "c" | "cr" => "crossing",
        "a"        => "all",      "b" | "bef" => "before",
        "l"        => "last",     "n"        => "none",
        _ => raw,
    }
} else { raw };
let parsed = parse(&effective);
```

> ⭐ **The invariant that keeps the parser pure: single-letter ambiguity is resolved by
> the APP, never the parser.** `c` = **Copy** globally, **Crossing** while selecting,
> **Close** while drawing a pline. The parser is context-free; the app rewrites *before*
> calling it. **Never push context into the parser.**

Also: `p`/`l`/`d` → previous/last/remove; trim/extend are two-basket
(`ForCuttingEdges`/`ForBoundaryEdges`), where empty-Enter means **"use ALL"** — so
they're *excluded* from the 2-stage-cancel rule.

---

## 9. The parser (kernel — pure, reusable as-is)

`cad_kernel/src/parser.rs` — no app state, fully unit-testable:
- `parse(line) -> Result<Command, String>` (`:297`); `split_whitespace`, head
  lowercased, **case-insensitive**.
- **Snap keywords first**: a single token naming a `SnapKind` → `Command::SnapOverride`.
- **Aliases inline** in each arm: `"fillet"|"flt"|"f"`, `"copy"|"c"|"cp"|"co"`.
- **Bare keyword → tool; with args → immediate geometry.** `line` enters interactive
  mode (`Command::SetTool`); `line 0,0 10,10` draws at once (`Command::Add`). Keep this.
- `Command::canonical_name()` (`:207`) → the readable echo, so history shows `Fillet`
  regardless of which alias was typed.

**Esc** is the symmetric cancel ladder — one cancel per press, mirroring Enter.

---

## 10. Coordinates, snap overrides, repeat-last

- **Point answers:** a click **or** a typed coordinate — interchangeable, both funnel
  to the same point handler. `parse_point()` (`app.rs:871`) parses **absolute `x,y`
  only**. ⚠️ Relative `@dx,dy` / polar `@d<ang` are **NOT built** (see the Awaiting list).
- **Inline snap override:** typing `END`/`MID`/`CEN`/`INT`/`PER`/`TAN`/`NEA`/`QUA` arms a
  **one-shot** snap for the next click, superseding the persistent setting — and is
  *excluded* from supersede-previous (§6).
- **`last_command`** is set **only on a successful parse of non-empty text**
  (`app.rs:5235`). This gate matters: a typo like `1` once overwrote it and empty-Enter
  re-ran the typo forever. Flows that bypass the parser set it manually
  (`circle` `:16632`, `zoom` `:17278`, `pedit` `:4028`).

---

## 11. The metadata registry (`cad_app/src/command.rs`)

Metadata **separate from execution**: `CommandInfo { id, dispatch, title, tooltip,
category, icon, keywords, section, visible(&Ctx), enabled(&Ctx) }` +
`CommandRegistry { commands, order }` with `by_category()`.

It drives menus, rails, and the **Ctrl+Shift+P palette** — and **never executes**:
`dispatch` is just a string handed to `run_command`. Every surface (typed / menu / rail
/ chip / palette) converges on that one function. **Keep that convergence** — it's why
the recorder sees every command regardless of source.

---

## 12. Soft (transparent) commands — NOT built

A leading `'` should **suspend** the active command, run, and **resume** it —
AutoCAD `'ZOOM` / `'-LAYER` / `'DIST`. **The defining property: `'cmd` must NOT break
the running command** — picked points, prompt and sub-mode all survive, and control
returns exactly where it was.

Design: another early slot in the §4 cascade, but one that **saves and restores** state
instead of consuming the input. §6 already models the distinction (ZOOM and snap
overrides are treated as transparent today) — generalise that. Only view/aids/inquiry/
setters/sysvars are ever soft; **object-creating commands never are**; no nesting.

---

## 13. Build order for the 3D agent

1. `self.cmd` + TextEdit + **Enter *and* Space** submit, with the `in_text_body` gate (§2–3).
2. `run_command()` with the **cascade** — even with zero intercepts, get the shape right (§4).
3. The kernel `parse()` + `Command` IR; extend for 3D verbs (§9).
4. The **empty-Enter cascade**, one-transition-per-frame (§5).
5. **Letter rewrite in the app**, never in the parser (§8).
6. **One-command-at-a-time**, with transparent exclusions (§6).
7. **Live prompt in the pill** + `[Verb/Verb]` chips → `run_command` (§7).
8. The **registry** for menus/palette (§11).

### Do-not-regress invariants
- Single-letter meaning is resolved by the **app**, never the parser.
- **One Enter / one Esc = one transition per frame.** Never auto-chain phases.
- Empty input **never** reaches `run_command`.
- **Intercept order is load-bearing** — a live flow consumes the line before any word matching.
- `last_command` only on a **successful, non-empty** parse.
- **Space = Enter, except in a text body.**
- Commit-on-interrupt: an interrupted PLINE/SPLINE **commits**, never discards.
- Trim/extend cutter step: empty-Enter = **use ALL** (exempt from 2-stage cancel).
- Every new flow needs **three** arms: intercept + empty-Enter + Esc.

### Known gaps (don't assume these exist)
Relative/polar coordinates (`@dx,dy`, `@d<ang`); transparent/soft commands; command
history recall (Up/Down); undo **grouping** (one command = one undo transaction);
user-editable aliases (today hardcoded in `parse()`); Tab autocomplete; dynamic input.
Full list: `coding agent md/COMMAND_LINE.md` → "Awaiting list".

### Anchors
`run_command` `app.rs:3809` · `dispatch_base` `:12175` · `set_prompt` `:3699` ·
letter rewrite `:5198` · supersede-previous `:5252` · `last_command` `:5235` ·
Space submit `:12706` · empty trigger `:25723` · chips `:23251` ·
`begin_selection` `:6121` · `flow_input_text` `:16916` · `circle_flow_start` `:16632` ·
`feed_first_point_from_last` `:16774` · `parse_point` `:871` ·
parser `cad_kernel/src/parser.rs:26/297` · registry `cad_app/src/command.rs`
