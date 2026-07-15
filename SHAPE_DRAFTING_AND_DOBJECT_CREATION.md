# Shape Drafting & DObject Creation — Reference for the 3D Shape Agent

**Purpose:** a precise, code-referenced map of how the 2D app turns *clicks on the
canvas* into *stored geometry*, for LINE, CIRCLE, PLINE (polyline) and ARC. The 3D
agent should mirror this pipeline so the 3D drafting workflow feels identical to the
2D one (command → click points → live preview → finalize → create object).

> **How to read the references.** Every reference is `path:line — symbol`. Line
> numbers are accurate as of 2026-07-04 but **drift as the file changes** — the
> **function / type name is the stable anchor**; grep for it if the line moved.
> Two crates matter:
> - **`cad_kernel/`** — pure geometry + document model (no UI). This is what the 3D
>   side can reuse almost verbatim (swap `Vec2` → `Vec3` where a shape is genuinely 3D).
> - **`cad_app/`** — egui interaction: tools, click capture, preview, finalize.

---

## 0. The 10,000-ft pipeline

```
 typed cmd / ribbon        canvas click                per-click            click-count OR Enter
──────────────────►  run_command()  ──►  point capture ──►  self.pending ──►  try_finalise()  ──►  add_dobject()
   sets a Tool or a         (constraint chain:            Vec<Vec2>          builds a Geom       DObject::new + doc.push
   CmdFlow state machine    osnap>track>CARD>grid)        accumulator        from the points     + dirty flags + recorder
```

There are **two drafting paradigms** in the codebase. The 3D agent only strictly
needs the first; the second is an optional richer pattern.

| Paradigm | Used by | Driver | Finalize trigger |
|---|---|---|---|
| **A. Tool + `pending` (count-based)** | LINE, ARC, PLINE, POINT, RECTANGLE, ELLIPSE, WALL, TEXT, SPLINE | `self.tool: Tool` + `self.pending: Vec<Vec2>` | `try_finalise()` fires when `pending.len()` hits the shape's needed count |
| **B. `cmd_flow` prompt state machine** | CIRCLE (and ZOOM) | `self.cmd_flow: Option<CmdFlow>` with a per-step enum (`CircleStep`) | each click advances the state; a terminal step calls `add_dobject` directly |

Paradigm A is the workhorse; start there. Paradigm B exists because CIRCLE has many
construction methods (center-radius, 2P, 3P, Ttr) that are cleaner as an explicit
prompt flow than as a click count.

---

## 1. Data model (kernel) — what a "shape" IS

### 1.1 `Geom` — the geometry enum
`cad_kernel/src/geom.rs:463 — pub enum Geom`
```rust
pub enum Geom {
    Line(Line), Circle(Circle), Arc(Arc), Ellipse(Ellipse), EllipseArc(EllipseArc),
    Point(Point), Polyline(Polyline), Hatch(Hatch), Spline(Spline),
    Wall(Wall), Text(Text), Dim(Dim), BlockRef(BlockRef),
}
```
`Geom` owns pure geometry only. Transforms live on it as methods returning a new
`Geom`: `translated()`, `rotated()`, `scaled()`, `mirrored()`, `bbox()`,
`distance_to_point()` (see `cad_kernel/src/geom.rs`). The 3D analog is a `Geom3`
enum with the same method surface.

### 1.2 The four shapes this doc covers
| Shape | Struct | Reference | Fields |
|---|---|---|---|
| Line | `Line` | `cad_kernel/src/geom.rs:7` | `a: Vec2, b: Vec2` |
| Circle | `Circle` | `cad_kernel/src/geom.rs:137` | `center: Vec2, radius: f64` |
| Arc | `Arc` | `cad_kernel/src/geom.rs:140` | `center: Vec2, radius: f64, start_angle: f64, sweep_angle: f64` (radians; sweep `(0,2π]`, +CCW) |
| Polyline | `Polyline` | `cad_kernel/src/geom.rs:209` | `vertices: Vec<PolyVertex>, closed: bool, widths: Vec<(f64,f64)>` |
| ↳ vertex | `PolyVertex` | `cad_kernel/src/geom.rs:203` | `pos: Vec2, bulge: f64` (bulge = tan(θ/4), 0 = straight) |

### 1.3 `DObject` — geometry + style + identity
`cad_kernel/src/dobject.rs:20 — pub struct DObject`
```rust
pub struct DObject { pub geom: Geom, pub style: Style, pub handle: Handle }
```
- `Handle = u64` (`dobject.rs:17`), a **stable per-object id** independent of the
  array index. Assigned by `next_handle()` (`dobject.rs:117`, a monotonic counter).
- Constructors: `DObject::new(geom)` (`dobject.rs:28`, default style + fresh handle)
  and `DObject::with_style(geom, style)` (`dobject.rs:33`).
- **Why handles matter for you:** referential shapes (our Hatch stores
  `boundary_handles: Vec<Handle>`) point at other objects by handle, so copy/duplicate
  must remap them. If any 3D shape references another (e.g. an extrude referencing a
  profile), copy handles the same way — see `duplicate_dobjects()` in
  `cad_app/src/app.rs`.

### 1.4 `Document` — the object store
`cad_kernel/src/document.rs` — holds `dobjects: Vec<DObject>`, layers, blocks,
linetypes, text/dim styles.
- `Document::push(d) -> usize` (`document.rs:86`) appends and returns the index. It
  **preserves `d.handle`** (does NOT reassign) and inherits the active layer if the
  style is default. This is the single insertion point.

---

## 2. Point capture & the constraint chain (shared by ALL shapes)

Every drafted point flows through one constraint chain. **Getting this identical is
the single most important thing for parity.** Priority (highest wins):

```
object-snap (END/MID/CEN/…)  >  extension-tracking  >  CARD (H/V lock)  >  grid-snap  >  raw cursor
```

### 2.1 The click-capture block
`cad_app/src/app.rs:23391` — `if click_fired { if let Some(pos) = resp.interact_pointer_pos() { … } }`
- `world = self.s2w(pos, rect)` — raw cursor → world (unconstrained).
- **`click_world`** (`app.rs:23402`) — the constrained point, used for the recorder
  log, `last_point`, and edit-ops (move/copy):
  ```rust
  let click_world = snap_hit.map(|h| h.point)          // 1. object-snap wins
      .or_else(|| self.track_project(world))            // 2. extension tracking
      .unwrap_or_else(|| self.apply_constraints(world)); // 3. CARD + grid
  ```

### 2.2 The DRAW-commit point (⚠ a second, separate `click_world`)
`cad_app/src/app.rs:24150` — inside the `self.tool != Tool::None` branch there is a
**second** `let click_world = match snap_hit { … }` that shadows §2.1. This is the
value actually pushed into `pending`. It MUST apply the same priority:
```rust
Some(h) => h.point,                                   // object-snap wins
None    => self.track_project(world)                  // extension tracking …
             .unwrap_or_else(|| self.apply_constraints(world)), // … then CARD+grid
```
> **Lesson (do not repeat):** these two `click_world`s once diverged — the preview
> used the tracked point but the commit used the raw cursor, so lines committed to
> the wrong spot. If the 3D side has separate preview vs commit point paths, route
> **both** through one shared resolver. Prefer a single helper.

### 2.3 The constraint helpers
| Helper | Reference | Role |
|---|---|---|
| `cursor_world_constrained()` | `app.rs:17642` | the shared resolver for **preview** rendering: osnap > track > CARD > grid |
| `apply_constraints()` | `app.rs:17602` | CARD (H/V axis lock from `card_anchor`) then grid-snap rounding |
| `card_anchor()` | `app.rs:17558` | the "from" point CARD locks against — for a draw tool it's `pending.last()` |
| `track_project()` | `app.rs:17632` | extension tracking: project onto an acquired line's ray (`TrackAnchor`, `app.rs:678`) |
| object-snap engine | `cad_kernel/src/snap.rs:199 — find_all_snaps` / `:180 — find_snap` | END/MID/CEN/QUA/INT/PER/TAN/NEA against the document |

The kernel snap engine is pure and reusable; a 3D version would extend `SnapKind` and
work in the active drawing plane.

---

## 3. Object creation & bookkeeping (shared)

`cad_app/src/app.rs:17139 — fn add_dobject(&mut self, geom: Geom, origin: &str)`
Every shape ends here. It:
1. `self.doc.push(DObject::new(geom))` — store with a fresh handle.
2. Emits a **session-recorder** `DocPush` event (`➕ PUSH #i …`) and a `history` line.
3. Sets `self.intersections.clear(); self.index_dirty = true; self.gpu_dirty = true;`
   — invalidates the spatial index and the GPU vertex cache. **Any 3D create/edit must
   set the equivalent dirty flags** or the object won't re-index / re-render.

Undo: draft flows call `self.snapshot_doc()` **before** mutating (see
`flow_finish_circle`, `apply_*`), which pushes a document snapshot onto the undo stack.
Note the `pending`-based finalize path relies on the snapshot taken at command
start / first click — mirror whatever the 2D tool does per shape.

---

## 4. Paradigm A — Tool + `pending` + `try_finalise`

### 4.1 Entering a tool
Typed command / ribbon → `run_command()` (`app.rs:3207`) → sets `self.tool`. The
tool set for draw tools is `app.rs:4429` (`self.tool = match kind { ToolKind::Line => Tool::Line, … }`).
`Tool` enum: `cad_app/src/app.rs:413`
```rust
pub(crate) enum Tool { None, Line, Circle, Arc, Ellipse, EllipseArc, Point,
                       Polyline, Spline, Wall, Text, Dim, Rectangle }
```

### 4.2 Accumulating clicks
Draw-tool click handler: `cad_app/src/app.rs:24281`
```rust
self.pending.push(click_world);   // the constrained draw point from §2.2
self.try_finalise();              // count-based dispatch
```
`self.pending: Vec<Vec2>` is the shared point accumulator (declared near
`app.rs:1186`).

### 4.3 The finalize dispatcher
`cad_app/src/app.rs:17784 — fn try_finalise(&mut self)` matches `(self.tool, self.pending.len())`:
- **LINE** — `app.rs:17786`, arm `(Tool::Line, 2)`:
  ```rust
  let g = Geom::Line(Line { a: self.pending[0], b: self.pending[1] });
  let last = self.pending[1];
  self.pending.clear();
  self.add_dobject(g, "canvas");
  self.pending.push(last);          // CHAIN: last endpoint seeds the next segment
  ```
  So LINE is *continuous* — successive clicks draw connected segments until Esc/Enter.
- **POINT** — `app.rs:17868`, arm `(Tool::Point, 1)`.
- **CIRCLE (2-click center-radius)** — `app.rs:17878`, arm `(Tool::Circle, 2)`
  (`r = center.dist(p)`). *Note:* CIRCLE has both this simple path AND the richer
  Paradigm-B flow (§5).
- **ARC** — `app.rs:17944`, arm `(Tool::Arc, n) if n >= self.arc_method.click_count()`
  (see §6).
- ELLIPSE (`:17889`), ELLIPSE-ARC (`:17911`), RECTANGLE (`:17797`), WALL (`:17820`,
  chained like line), TEXT (`:17834`) follow the same shape.

### 4.4 Enter-committed shapes (open-ended point count)
PLINE and SPLINE never finalize by count — they accumulate until the user presses
Enter: `cad_app/src/app.rs:17760 — fn commit_active_draw()`
```rust
if self.tool == Tool::Polyline && self.pending.len() >= 2 { … Geom::Polyline … }
else if self.tool == Tool::Spline && self.pending.len() >= 3 { … Spline::new_bspline … }
```

---

## 5. Paradigm B — the CIRCLE prompt state machine

CIRCLE (when invoked as a flow, e.g. typed `circle`) uses `cmd_flow` instead of a raw
click count, because it supports center-radius / Diameter / 2P / 3P / Ttr.

- Flow struct: `cad_app/src/app.rs:2083 — pub struct CmdFlow { name, circle: CircleStep }`
- Step enum: `cad_app/src/app.rs:2093 — pub enum CircleStep`
  (`Center`, `Radius(Vec2)`, `Diameter(Vec2)`, `P3a/P3b/P3c`, `P2a/P2b`, `TtrObj1/2/Radius`).
- Start: `cad_app/src/app.rs:14285 — fn circle_flow_start()` → sets
  `cmd_flow = Some(CmdFlow { circle: CircleStep::Center })`.
- Does the flow want a canvas point right now? `flow_wants_point()` (`app.rs:14382`).
  The main click handler consults this and routes the click to the flow instead of a
  tool.
- Click consumer: `cad_app/src/app.rs — fn flow_input_point(&mut self, p: Vec2)`
  (search the name; near the `CircleStep` transitions). It matches the current step
  and advances, e.g.:
  ```rust
  CircleStep::Center      => self.flow_to(r, CircleStep::Radius(p)),           // capture center
  CircleStep::Radius(c)   => self.flow_finish_circle(r, c, (p - c).len()),     // radius by click
  CircleStep::P2b(p1)     => { let c=(p1+p)*0.5; self.flow_finish_circle(r, c, (p-p1).len()*0.5); }
  CircleStep::P3c(p1,p2)  => match arc_three_points(p1,p2,p) { Some(a)=>finish(a.center,a.radius), … }
  ```
- Transition helper: `flow_to()` (`app.rs:14434`). Terminal:
  `flow_finish_circle()` (`app.rs:14441`) → `snapshot_doc()` +
  `add_dobject(Geom::Circle(Circle{center,radius}), "circle")`.

The live preview for the flow is driven by a per-step "ghost" computation (the flow
returns the pending point(s) + a preview center/radius so the canvas can rubber-band
the circle before the last click).

---

## 6. ARC construction methods

`cad_app/src/app.rs:446 — enum ArcMethod` (`ThreePoints`, `StartCenterEnd`,
`CenterStartEnd`, `StartCenterAngle`, … ). The active method is `self.arc_method`;
`arc_method.click_count()` gives how many points that method needs.

Finalize arm `cad_app/src/app.rs:17944`:
```rust
(Tool::Arc, n) if n >= self.arc_method.click_count() => {
    let needed = self.arc_method.click_count();
    let pts: Vec<Vec2> = self.pending.drain(..needed).collect();
    let arc_opt = match self.arc_method {
        ArcMethod::ThreePoints     => arc_three_points(pts[0], pts[1], pts[2]),
        ArcMethod::StartCenterEnd  => arc_center_start_end(pts[1], pts[0], pts[2]),
        ArcMethod::CenterStartEnd  => arc_center_start_end(pts[0], pts[1], pts[2]),
        _ => { /* not yet implemented */ return; }
    };
    if let Some(arc) = arc_opt { self.add_dobject(Geom::Arc(arc), &tag); }
}
```
Note the per-method **argument reordering** into the kernel's canonical signature —
the click order (what feels natural to the user) is mapped to the constructor's
parameter order here, not in the kernel.

### Kernel geometry constructors (pure, reusable)
| Constructor | Reference |
|---|---|
| `arc_three_points(p1,p2,p3) -> Option<Arc>` | `cad_kernel/src/construct.rs:84` |
| `arc_center_start_end(center,start,end) -> Option<Arc>` | `cad_kernel/src/construct.rs:70` |
| `ellipse_center_major_minor(c,major_end,semi_minor) -> Option<Ellipse>` | `cad_kernel/src/construct.rs:54` |
| `Spline::new_bspline(degree, control_points)` | `cad_kernel/src/geom.rs:395` |

These return `Option` (None on degenerate/collinear/zero-radius input); the app turns
`None` into a `history` warning and draws nothing. Mirror that (never create a
degenerate object).

---

## 7. Live preview / rubber-band

The preview is drawn each frame in the canvas render section (the same big function as
the click handler, `cad_app/src/app.rs` ~24200+). Pattern: take the current cursor,
run it through `cursor_world_constrained()` (§2.3) to get the same point a click would
commit, then draw a ghost of the shape from `pending` + that preview point. Because
preview and commit share the resolver, **what you see is what you get**. The 3D side
must keep the same invariant.

---

## 8. Chaining, cancel, and "last point"

- **Chaining:** LINE (`app.rs:17795`) and WALL (`app.rs:17831`) re-push the last
  endpoint into `pending` after each commit, so they draw connected runs. PLINE keeps
  all vertices until Enter.
- **`self.last_point`** is set on every committed point (`app.rs:23409` and
  `flow_input_point`), so a fresh command started with empty-Enter continues from the
  previous endpoint (AutoCAD "last point").
- **Cancel:** Esc clears `self.tool`/`pending` (draw tools) or calls `flow_cancel()`
  (flows). Extension-tracking `TrackAnchor` auto-clears when no point-pick phase is
  active.

---

## 9. What the 3D agent should build (mapping guide)

To make 3D drafting feel identical:

1. **Reuse the kernel shape structs & constructors** (`Line/Circle/Arc/Polyline`,
   `arc_three_points`, etc.). Where a shape is genuinely 3D, add a `Vec3` variant /
   plane parameter; where it's a planar sketch on the active workplane, keep `Vec2`
   in-plane coordinates + a plane transform.
2. **Copy Paradigm A first** — a `Tool3` enum, a `pending: Vec<Point3>` (or in-plane
   `Vec2`), and a `try_finalise3()` that matches `(tool, pending.len())`. LINE and ARC
   port almost directly.
3. **Reproduce the ONE constraint chain** (osnap > track > CARD > grid) and route
   **preview and commit through a single resolver** (the §2.2 divergence bug). This
   is the highest-value invariant to preserve.
4. **Route every create through one `add_dobject3()`** that: pushes to the 3D
   document, assigns a handle, and sets the index/render dirty flags. Never insert a
   `Geom3` any other way.
5. **Snapshot before mutate** for undo, and **remap handles on duplicate** if any 3D
   shape references another by handle.
6. Add CIRCLE's Paradigm-B flow later only if you need multi-method construction.

---

### Quick reference index
- Tool enum — `cad_app/src/app.rs:413`
- `run_command` (command dispatch) — `cad_app/src/app.rs:3207`
- Point capture (`click_world` preview) — `cad_app/src/app.rs:23402`
- Point capture (`click_world` draw-commit) — `cad_app/src/app.rs:24150`
- `pending.push` + finalize — `cad_app/src/app.rs:24281`
- `try_finalise` — `cad_app/src/app.rs:17784` (Line 17786 · Circle 17878 · Arc 17944)
- `commit_active_draw` (PLINE/Spline on Enter) — `cad_app/src/app.rs:17760`
- `add_dobject` — `cad_app/src/app.rs:17139`
- Constraint chain — `cursor_world_constrained` `17642` · `apply_constraints` `17602` · `track_project` `17632` · `card_anchor` `17558`
- CIRCLE flow — `CmdFlow` `2083` · `CircleStep` `2093` · `circle_flow_start` `14285` · `flow_finish_circle` `14441`
- ARC methods — `ArcMethod` `446` · finalize `17944`
- Kernel: `Geom` `geom.rs:463` · `DObject` `dobject.rs:20` · `Document::push` `document.rs:86` · constructors `construct.rs:54/70/84` · snap `snap.rs:180/199`
