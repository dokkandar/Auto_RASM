# PLINE (Polyline) Command — Comprehensive Guide

**Purpose:** a full, code-referenced walkthrough of the PLINE tool — the richest draw
command in the app. Unlike LINE (2 clicks → one segment, `try_finalise`), PLINE is an
**open-ended, Enter-committed state machine** with Line/Arc sub-modes, per-segment
**bulges** (curved segments), per-segment **widths**, a **Direction** tangent
override, a 3-click **Second-point** arc flow, **Undo**, **Close**, and **auto-close**.
Read [SHAPE_DRAFTING_AND_DOBJECT_CREATION.md](SHAPE_DRAFTING_AND_DOBJECT_CREATION.md)
first for the shared drafting pipeline; this doc is PLINE-specific.

> References are `path:line — symbol`; line numbers are accurate 2026-07-04 but drift —
> the **name is the stable anchor**. `cad_app/src/app.rs` unless a `cad_kernel/` path is
> given.

---

## 1. What makes PLINE different

| | LINE | PLINE |
|---|---|---|
| Finalize | count-based (`try_finalise`, 2 pts) | **never by count** — Enter / Close / interrupt |
| Segments | one `Geom::Line` per pair | one `Geom::Polyline` for the whole run |
| Curves | no | yes — per-vertex **bulge** (arc segments) |
| Widths | no | per-segment `(start,end)` taper |
| Sub-modes | none | **Line ⇄ Arc**, plus arc sub-flows |

PLINE is explicitly excluded from the count-based `try_finalise` dispatch — the comment
at `app.rs:17875` ("Polyline never finalises via the click-count path") marks this.

---

## 2. Data model (kernel)

`cad_kernel/src/geom.rs:209 — pub struct Polyline`
```rust
pub struct Polyline {
    pub vertices: Vec<PolyVertex>,   // the run
    pub closed:   bool,              // last→first segment present
    pub widths:   Vec<(f64,f64)>,    // per-segment (start,end); EMPTY = thin
}
```
`cad_kernel/src/geom.rs:203 — pub struct PolyVertex`
```rust
pub struct PolyVertex { pub pos: Vec2, pub bulge: f64 }
```
- **Bulge = `tan(sweep/4)`** (DXF/AutoCAD convention, `geom.rs:28`). `0` = straight
  segment to the next vertex; non-zero = an arc whose mid-deviation is
  `chord_len * bulge / 2`. Sign = CCW(+)/CW(−). `PolyVertex::is_curved()` (`geom.rs:37`).
- `bulge[i]` describes the segment **from vertex i to i+1**. For an open pline only
  `i < n-1` matter; for closed, slot `n-1` is the closing segment.
- **`widths`**: parallel to segments. Empty vec = every segment thin (the common case).
- Kernel bulge → geometry helpers live in `cad_kernel/src/join.rs`:
  `bulge_arc(start, end, bulge) -> Arc` (used by `geom.rs:46/77`) and
  `polyline_segments(...)` — the canonical way to walk a polyline's segments as
  lines/arcs. **Reuse these; don't re-derive bulge math.**

---

## 3. The in-progress state (app)

While drawing, the run lives in transient app fields (NOT in the document until commit):

| Field | Ref | Role |
|---|---|---|
| `pending: Vec<Vec2>` | `app.rs:1186` | the vertices clicked so far |
| `pending_bulges: Vec<f64>` | `app.rs:1245` | bulge per committed segment (`len == pending.len()-1` while drawing) |
| `pending_widths: Vec<(f64,f64)>` | `app.rs:1269` | width per committed segment |
| `pline_mode: PlineMode` | `app.rs:1249` (enum `:419`) | `Line` or `Arc` |
| `pline_arc_sub: PlineArcSub` | `app.rs:1255` (enum `:427`) | `Normal` / `AwaitingSecondPt` / `AwaitingSecondPtEnd(Vec2)` / `AwaitingDirection` |
| `pline_dir_override: Option<Vec2>` | `app.rs:1260` | one-shot start-tangent for the next arc segment |
| `pline_next_width: (f64,f64)` | `app.rs:1264` | sticky current width (AutoCAD PLINEWID) |
| `pline_width_cap: PlineWidthCap` | `app.rs:1266` (enum `:439`) | width-entry sub-state (`AwaitingStart`/`AwaitingEnd`) |

Init defaults at `app.rs:2767`. All are reset by `drain_pline_pending` on commit (§6),
**except** `pline_next_width`, which persists as the sticky default.

---

## 4. Lifecycle — clicks

### 4.1 Enter the tool
Typed `pline`/`pl` (or ribbon) sets `self.tool = Tool::Polyline` and calls
`update_pline_prompt()`.

### 4.2 Click accumulation (the draw handler)
`app.rs:24259`+ (inside the shared click block; `click_world` is the constrained point,
see the drafting doc §2):
```rust
if self.tool == Tool::Polyline && !self.pending.is_empty() {
    let new_bulge = if self.pline_mode == PlineMode::Arc {
        self.pline_arc_bulge_to(click_world)   // tangent-continuous arc
    } else { 0.0 };                            // straight
    self.pending_bulges.push(new_bulge);
    self.pending_widths.push(self.pline_next_width);
    self.pline_next_width = (self.pline_next_width.1, self.pline_next_width.1); // taper carries
    self.pline_dir_override = None;            // Direction is one segment only
}
…
self.pending.push(click_world);                // app.rs:24286
self.update_pline_prompt();
```
So each click: compute the segment's bulge (0 in Line mode), record width, THEN push
the new vertex. `bulge[i]`/`width[i]` describe the segment that just closed
(vertex i → i+1).

### 4.3 Arc mode — tangent-continuous bulge
`app.rs:17534 — fn pline_arc_bulge_to(&self, end) -> f64`. The next arc is G1-continuous
with the previous segment. Tangent priority:
1. explicit `pline_dir_override` (this segment only),
2. else `pline_previous_exit_tangent()` (`app.rs:17379` — rotates the previous chord by
   the previous bulge angle),
3. else `+X`.
Then `bulge = tan(α/2)` where α is the signed chord→tangent angle. This is what makes a
run of arc clicks flow smoothly like AutoCAD PLINE arc mode.

---

## 5. Sub-options — the `Tool::Polyline` command intercept

While `tool == Tool::Polyline`, typed input is intercepted **before the parser** in the
block at `app.rs:3842` (part of the `run_command` cascade — see
[COMMAND_LINE_AND_MOUSE_RULES.md](COMMAND_LINE_AND_MOUSE_RULES.md) §A.2). Order:

1. **Width entry** (`app.rs:3847`) — highest priority. `PlineWidthCap::AwaitingStart` →
   read start width; `AwaitingEnd` → read end (empty = same as start). `h`/halfwidth
   doubles the entered value. Result sets `pline_next_width`.
2. **Arc Direction angle** (`app.rs:3890`) — a typed number while
   `AwaitingDirection` sets the start tangent from `deg`.
3. **Letter sub-options** (`app.rs:3901`):
   - `a`/`arc` → `pline_mode = Arc` (`:3902`)
   - `l`/`line` (Arc mode only) → back to Line (`:3925`)
   - `c`/`close` → commit as **closed** if ≥2 verts (`:3912`) — was once leaking to the
     global Copy command; now handled here.
   - `u`/`undo` (`:3931`) → if an arc sub-flow is mid-step, cancel it; else pop the last
     vertex + its bulge + width.
   - `s`/`second` (Arc mode) → enter `AwaitingSecondPt` (3-click arc, §6.1).
   - `d`/`direction` (Arc mode) → enter `AwaitingDirection` (§6.2).
   - `w`/`width`, `h`/`halfwidth` → start the width-entry flow (`:3980`).
   - `len`/`ce`/`r`/`ang` → recognised but **not yet wired** (Phase 2, `:3997`).

---

## 6. Arc sub-flows (multi-click within a segment)

Handled in the pline-specific click branch `app.rs:24189` (`pline_handled`), matching
`self.pline_arc_sub`:

### 6.1 Second-point arc (`s`) — 3-click arc
- Click 1: `AwaitingSecondPt` → store the on-arc mid point →
  `AwaitingSecondPtEnd(mid)` (`app.rs:24191`).
- Click 2: `AwaitingSecondPtEnd(mid)` → `bulge_from_three_points(start, mid, end)`
  (`app.rs:24202`), push bulge+width+vertex, back to `Normal` (`app.rs:24200`).

### 6.2 Direction (`d`) — explicit start tangent
- `AwaitingDirection` click sets `pline_dir_override = (click - last_vertex).unit`
  (`app.rs:24218`); NO vertex committed. The **next** endpoint click builds the arc with
  this tangent (via `pline_arc_bulge_to`, §4.3), then the override clears.

---

## 7. Finishing the run

Four ways to commit — all funnel through `drain_pline_pending` for a single source of
truth:

| Trigger | Ref | Result |
|---|---|---|
| **Enter** (empty cmd line) | `app.rs:21209` → `commit_active_draw()` | OPEN polyline (≥2 verts) |
| **Interrupt** (start another command) | `commit_active_draw()` `app.rs:17760` | OPEN polyline — picked points are never discarded |
| **Close** (`c`/`close`) | `app.rs:3912` | CLOSED polyline |
| **Auto-close** (click on vertex[0], ≥3 verts) | `app.rs:24244` | CLOSED polyline |

`commit_active_draw()` (`app.rs:17760`):
```rust
if self.tool == Tool::Polyline && self.pending.len() >= 2 {
    let (verts, widths) = self.drain_pline_pending(false);
    self.add_dobject(Geom::Polyline(Polyline { vertices: verts, closed: false, widths }), "canvas");
}
```
`drain_pline_pending(closed)` (`app.rs:17433`): builds `Vec<PolyVertex>` (pos+bulge),
maps `pending_widths` to segment count (n-1 open / n closed), **drops the widths vec if
every segment is thin**, and RESETS all transient pline state (mode→Line, sub→Normal,
override/width-cap cleared) — except sticky `pline_next_width`.

**Auto-close** test (`app.rs:24244`): in Polyline with ≥3 verts, a click within pickbox
tolerance of `pending[0]` commits closed and re-arms for a fresh run.

---

## 8. Snapping while drawing — the phantom

`app.rs:17362 — fn pline_phantom_dobject() -> Option<DObject>`: builds a throwaway
`Polyline` from the current `pending` + `pending_bulges` (≥2 verts) so the snap engine
can offer END/MID/CEN against vertices already clicked but not yet committed. It is NOT
inserted into the document — it's merged into the snap candidate set each frame (the
snap block at `app.rs:22776` extends `hits` with `find_all_snaps(phantom_slice, …)`).
> **Gotcha for handle logic:** the phantom's snap hits carry a slice-local `dobject`
> index (often `Some(0)`) — do not treat that as a real `doc.dobjects` index (this is
> why extension-tracking's `from_line_end` guards the endpoint match).

---

## 9. Live preview

- Committed segments + the rubber-band to the cursor render via
  `draw_pline_preview_segment(a, b, bulge, …)` (`app.rs:17475`): straight if `bulge≈0`,
  else tessellated arc. The Arc-mode rubber-band previews the *bulge the next click will
  produce* by calling the same `pline_arc_bulge_to` used at commit — so preview == result.
- Tool preview dispatch: `Tool::Polyline => …` at `app.rs:20271`.

---

## 10. Prompt

`app.rs:17331 — fn update_pline_prompt()` builds the context prompt from
`(pline_mode, vertex_count, pline_arc_sub)`, e.g.:
- Line: `"pline (3 vert): click next [Arc / Halfwidth / Length / Undo / Width | Enter=finish, 'c' Enter=close]"`
- Arc·Normal: `"pline·ARC (…): click endpoint [Angle / CEnter / Direction / Halfwidth / Line / Radius / Second / Undo / Width | …]"`
- Arc sub-flows show their own one-line hint. Called after every state change.

---

## 11. Bulge math cheat-sheet

- Convention: `bulge = tan(sweep/4)`, sign = CCW(+)/CW(−) (`geom.rs:28`).
- Next-segment bulge from tangent: `pline_arc_bulge_to` (`app.rs:17534`) →
  `α = signed_angle(chord, tangent); bulge = tan(α/2)`.
- Previous exit tangent (for G1 continuity): `pline_previous_exit_tangent`
  (`app.rs:17379`) → rotate previous chord by `2·atan(prev_bulge)`.
- 3-point bulge: `bulge_from_three_points(start, mid, end)` (used `app.rs:24202`).
- Kernel segment/arc reconstruction: `bulge_arc` / `polyline_segments`
  (`cad_kernel/src/join.rs`).

---

## 12. What the 3D agent should reuse / adapt

1. **The state-machine shape** — `pending` + parallel `pending_bulges`/`pending_widths`
   + a `mode` enum + a `sub` enum, committed on Enter/Close/interrupt through ONE
   `drain_*` function. This scales to any multi-click, multi-mode tool.
2. **`bulge[i]`/`width[i]` describe the segment that just closed** — push them *before*
   the new vertex. Keep this ordering or off-by-one bugs appear.
3. **One commit path** (`commit_active_draw` → `drain_pline_pending` → `add_dobject`) so
   Enter, interrupt, close, and auto-close can't diverge. Never discard picked points on
   interrupt.
4. **Preview must call the SAME bulge function as commit** (`pline_arc_bulge_to`) —
   what-you-see-is-what-you-get.
5. **Reuse the kernel bulge helpers** (`join.rs`); a 3D polyline on a workplane keeps the
   same 2D bulge in-plane. A genuinely 3D polyline (space curve) needs a different curve
   type — don't force bulge onto it.
6. **Sub-options intercept before the parser** (§5) — the same cascade rule as every
   modal command.

### Quick reference index
- Enums — `PlineMode` `app.rs:419` · `PlineArcSub` `:427` · `PlineWidthCap` `:439`
- State — `pending` `:1186` · `pending_bulges` `:1245` · `pending_widths` `:1269` ·
  `pline_mode` `:1249` · `pline_arc_sub` `:1255` · `pline_dir_override` `:1260` ·
  `pline_next_width` `:1264` · `pline_width_cap` `:1266`
- Sub-option intercept — `app.rs:3842` (width `:3847`, direction° `:3890`, letters `:3901`)
- Click accumulation — `app.rs:24259` · push vertex `:24286`
- Arc sub-flows (clicks) — `app.rs:24189` (SecondPt `:24191`, Direction `:24218`)
- Auto-close — `app.rs:24244`
- Bulge — `pline_arc_bulge_to` `:17534` · `pline_previous_exit_tangent` `:17379`
- Phantom (snap) — `pline_phantom_dobject` `:17362`
- Preview — `draw_pline_preview_segment` `:17475` · tool arm `:20271`
- Prompt — `update_pline_prompt` `:17331`
- Commit — `commit_active_draw` `:17760` · `drain_pline_pending` `:17433` · Enter `:21209`
- Kernel — `Polyline` `geom.rs:209` · `PolyVertex` `geom.rs:203` · bulge conv `geom.rs:28` · `bulge_arc`/`polyline_segments` `join.rs`
