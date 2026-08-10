# RUST-AutoRASM — Open Issues / Unfinished Work

A living list of bugs that are NOT fully fixed and jobs not finished. Updated as
work progresses. Ask any time and I'll give you the current list.

Branch: `windows-ui-session-2026-06-20`
Last updated: 2026-07-17 (hatch architecture rework — APPROVED, PARKED by owner)

## ⏸️ PARKED — Hatch owns its boundary (architecture rework) — APPROVED, NOT STARTED

**Owner decision 2026-07-17: on hold.** Mentor-approved, scoped, and ready to
build — parked by the owner, not blocked. **Nothing has been written.** Resume by
reading the two docs below; no re-analysis needed.

**Owner's ruling (verbatim):** *"boundary and hatch are unified select together
and move together . in regards of the boundary should be autocad style, hatch
will have hidden boundary of itself and original boundary will remain as
independent dobject"* → AutoCAD **non-associative** hatch: the hatch owns baked
boundary geometry; the original boundary stays an independent dobject.

**Root cause (four owner-reported symptoms, ONE cause):** `Geom::Hatch` has **no
geometry of its own** — it is a live handle reference (`boundary_handles`)
resolved at render time. Hence: moving the boundary drags the fill (it IS the
boundary, unhighlighted); erasing the boundary silently blanks the fill
(`geom.rs:331` "silently skipped"); copy/mirror leave the fill behind
(`duplicate_dobjects` only remaps handles inside the duplicated set); and no
ghost preview ever shows a hatch (`draw_dobject` has no `Hatch` arm — there is no
geometry to draw). The behaviours are mutually inconsistent because the model is.

**Supersedes `eb4e36c` + `d084fce`** (the app-level transform-widening). Both are
**local and unpushed** — nothing leaked. They treated the symptom; the owner
rejected the bonded semantic they produce. **Step 1 on resume is to revert them**
and delete `transform_targets_with_hatch_boundaries` (dead under the new model).

**Docs (read these, they carry the full analysis):**
- `kernel mentor MD/HATCH_ARCHITECTURE_FINDINGS_FOR_MENTOR.md` — diagnosis +
  evidence (coding agent, `27b2fa1`).
- `kernel mentor MD/HATCH_ARCHITECTURE_RULING_MENTOR.md` — **authoritative
  ruling. APPROVED.** Q1 non-associative confirmed (and baked geometry is the
  prerequisite for *both* associative and non-associative — not a fork, no rework
  if the owner later wants associativity); Q2 blast radius; Q3 retain
  `boundary_handles` as **provenance-ONLY behind a hard invariant**; Q4 revert
  first, then land kernel+io+app as ONE compile-coherent commit.

**Why it's cheaper than it looks:** the bake function already exists —
`cad_kernel::resolve_hatch_loops(hatch, &Document)` ([hatch_resolve.rs:31]) is
tested and already shared by the D2 exporter and the renderer. The change is
largely *"call the existing resolver once at creation and store the result,
instead of every frame."* Only ~6 real constructor sites. The DXF **reader has no
HATCH arm** (write-only) → zero read migration; the **writer gets simpler**. RSM
is versioned (`VERSION = 7`, reader accepts `<= VERSION`, and v7 itself added a
count-prefixed field — precedent): bump to **v8**; **v≤7 files re-bake on load**
via the existing resolver, so migration is automatic and lossless.

**Two additions not yet in the ruling doc (fold in on resume):**
1. **Edge-vs-fill pick tie-break.** The ruling says real hit-testing closes the
   pickability issue below — necessary but *not sufficient*. A baked hatch's bbox
   **coincides with its boundary's**. Clicking *inside* the fill resolves cleanly
   (point-in-polygon → distance 0 beats the boundary's > 0), but clicking *on the
   edge* leaves both at ~0 — an order-dependent tie, i.e. the original "boundary
   shadows the hatch" complaint in miniature. Need one explicit rule: within pick
   tolerance of an edge → **edge wins**; strictly inside → **fill wins**.
2. **Housekeeping fence** (absent from the ruling): RSM **v≤7 → v8 load-bake
   round-trip test is REQUIRED**; `cargo test -p cad_kernel -p cad_io -p cad_app`
   + `--release` 0 errors; **KERNEL_EDITS.md** entry (kernel type + pick path);
   **commit locally only, do NOT push**; dokkandar fetch-only.

**Known consequence to re-confirm with the owner before shipping:** after this,
moving or editing the original boundary **no longer moves the fill**, and
deleting the boundary **no longer erases it**. That is AutoCAD-correct and
intended — but it is the opposite of today's behaviour.

**Unblocks (separate commits, do NOT bundle):** DXF HATCH *reader* (the
representation mismatch that deferred it disappears), hatch-cache simplification
(fill stops depending on other dobjects), hatch-as-cutter (B19b — a baked hatch
can finally be intersected).

**Also parked with it:** owner runtime verification of `eb4e36c`/`d084fce` — moot
if they're reverted as step 1.

---

## 🐞 OPEN — Hatch is effectively UNPICKABLE (owner-reported, 2026-07-17)

> **⚠️ 2026-07-17: to be CLOSED BY the parked architecture rework above** — do not
> patch this separately. A baked hatch gets a real `bbox()` and a real
> `distance_to_point()` (point-in-polygon; today it returns `INFINITY`,
> `geom.rs:349`), which fixes cause (2) below outright and makes cause (1)
> tractable via the edge-vs-fill tie-break. Kept open, with its analysis intact,
> until that ships.

**Symptoms (owner):** "click on hatch doesn't select" (but clicking the boundary
selects it fine); "showing 2 selections but alt+click doesn't remove the hatch";
earlier framed as "click but never select" / "selection is fake". Worse "after a
few copy or move on the hatch."

**Diagnosis so far (session dumps confirm):** the hatch and its boundary sit on
top of each other and share a bbox — **every click returns the BOUNDARY, never
the hatch**. So the hatch can't be selected, and therefore can't be alt-removed
either (alt+click correctly removes the *boundary*, which isn't what the user
meant). The selection itself is NOT fake — dumps show real `SEL [n]` events.

**Owner's chosen behavior: option A (AutoCAD-like)** — click *on the boundary
line* → select the boundary; click *in the fill interior, away from the edge* →
select the hatch.

**Key finding: A is ALREADY the coded rule** in `nearest_entity_under`
(`cad_app/src/app.rs`): main pass returns any real object within the ~10px pick
tolerance ("clicked the line"); only if nothing is hit does the hatch fallback
(~:20751) test point-in-fill and return the hatch. So this is NOT a rewrite —
it's finding why the hatch never wins. Two candidate blockers, needing OPPOSITE
fixes (undetermined — owner test pending):
1. **Pick tolerance swallows the fill.** `tol_world = 10.0 / scale`; zoomed out
   that's ~10 *world* units, and the dump's shape is only ~30 units across — so a
   click 8 units inside the fill is still "within 10px of the boundary line" and
   the boundary legitimately wins. Hatch unreachable at that zoom.
   → Fix: make the fill pickable independent of zoom (e.g. prefer the hatch when
   the click is inside its fill and the only competitor is that hatch's OWN
   boundary), instead of a world-scaled tolerance swallowing it.
2. **The hatch doesn't resolve at all.** The fallback does `resolve_hatch_loops(h)`
   and **skips the hatch entirely when the loops are empty** (`if loops.is_empty()
   { continue; }`). If `boundary_handles` stop resolving — plausible **after
   copies** — the hatch is unpickable at ANY zoom. Would also explain the
   copy/move-specific reports.
   → Fix: repair handle resolution / copy remap.

**Deciding test (10 s):** zoom IN so the fill is large, click **dead centre of
the fill** far from any boundary line. Selects the hatch → cause (1). Still
doesn't → cause (2). (A dump of that single click answers it: `hit=Some(<hatch>)`
vs `Some(<boundary>)`/`None`.)

**Related structural note:** `Geom::Hatch::bbox()` returns a **degenerate
(0,0)→(0,0)** bbox (a Hatch can't resolve its own boundary without the Document),
so hatches are invisible to the spatial index and ALL hatch picking goes through
the O(N) fallback that re-resolves every hatch's loops per click. That's also a
perf sink (part of the perf cluster B24 founded) — a real resolved bbox for
hatches in the index would fix pick cost *and* reduce reliance on the fallback.

**NOT caused by:** B24 (`0e8a809`, hatch render-cache invalidation) or the hatch
move fix (`eb4e36c`) — both verified correct and unrelated (`git blame` shows the
pick path last touched 2026-06-20/22).

**Also still open (same root cause, deferred):** `rotate` / `scale` / `mirror` on
a hatch are still NO-OPS — `Geom::Hatch::{translated,rotated,…}` are documented
no-ops (geom.rs:625-630). `apply_move` was fixed (KERNEL_EDITS #040) to also
transform the hatch's boundary dobjects; the other three transform ops need the
same treatment (they can reuse `move_targets_with_hatch_boundaries`).

## 🔧 TOOL-LAYER FOLLOW-UP — Polar array geometry (command-line exception)
- **Polar array is a UI-only stub — NOT complete.** The Modify rail's Array
  method flyout (MODIFY_RAIL §2) offers **Rectangular + Polar** and remembers the
  pick, but `dispatch_method("array", …)` currently runs the **base
  (rectangular) `array` command for BOTH** methods. Picking **"Polar" does NOT
  build a circular pattern yet** — the rail glyph/flyout just record the choice.
  - **Done:** the whole UI (triangle → flyout → method persistence → dispatch).
  - **Remaining (engine):** the actual polar-array CONSTRUCTION in the array
    command/tool — count, center point, fill angle, rotate-items option. That's a
    parser/`run_command`/tool-state change → falls under the command-line
    exception, so **log it in `KERNEL_EDITS.md`** when built.

## ⏸ HELD — come back to fix (dock/panel polish, revisit together)
- **Inspector dock resize won't stick.** When a dobject is selected, dragging
  the docked Inspector's left-edge splitter snaps back to the content's natural
  width and won't accept a smaller size (works fine when nothing is selected).
  Root cause: egui refuses to shrink a `SidePanel` below its content min width;
  fixing needs `render_props_body` rows to allow shrinking (ellipsis/clip values,
  flexible label column) or a self-managed width.
- **Inspector float header not full-width in all cases.** Floating Inspector is
  hard-capped at `float_w` (264) so the header spans it, but a wide selection's
  values can still clip; a proper fix ties into the resize/content-width rework
  above (flexible/clipping rows). Same root cause.
- **Inspector float height doesn't cap at 50% of canvas.** The floating
  Inspector grows to content height; the intended `float_max_h_frac = 0.5` cap
  isn't visibly limiting it. Revisit with the width rework.

All three share the "content drives the panel size" root cause — fix as one pass.

## ✅ Command bar rebuild (COMMAND_BAR_MENTOR, 2026-07-18, app-layer, LOCAL commit)
Edits to the existing command bar — chrome/grip/running-command re-render only; no
parser/run_command/tool-state edits. `cad_app/src/{app.rs,dock.rs,settings.rs}`.
- **§1 remove:** dropped the HEADER_STANDARD band (title + ×) and the run button.
  (HEADER_STANDARD §4 updated — command bar no longer a header surface.)
- **§2 left grip:** dock host gained `grip_left` (gated; only the command bar). A
  full-height 16px `#34414B` strip carries the standardized 5-line grip (`#1A2430`,
  5×1.5px) pinned to TOP; grab cursor on hover; it's the move handle. `grip_body`
  takes `known_height` — docked passes panel height so the body keeps its full
  `available_height` (was the "pill hidden behind status bar" bug).
- **§3 docking:** defaults **Docked(Bottom)** (`cmd_dock_state` init). Floating is a
  FREE window (grip drag moves it anywhere) — the host's auto-redock is gated off for
  `grip_left`; docking back is via the grip flyout's "Dock".
- **§5 running command in the pill:** `[icon] NAME  prompt  [ options ]:` + cursor,
  mono. icon = `draw_draw_glyph(tool_chip(self.tool).key)`; NAME = keyword
  (text-primary); prompt muted; brackets muted + keywords `#C5CDD5`
  (`append_prompt_runs`). Chip sticks across the command's prompts; idle = `>` +
  "type a command". Frameless inline `TextEdit`, cyan focus border.
- **§6 spacing:** pill + history share a 32px-inset column; 8px symmetric around the
  pill; 16px grip strip outside the column.
- **§7 height:** FIXED `CMD_BAR_H = 116` (~4 history lines + pill + pad), NOT
  resizable; removed the top-edge handle + `env.CmdH` persistence. History scrolls
  inside; pill pinned bottom.
- **Grip flyout (§2):** right-click grip → STICKY shared flyout (`FlyMenu::CommandBar`,
  new `open_flyout_sticky` + `menu_flyout_sticky` — no hover-leave close; dismiss on
  outside-click / Esc / item): "Close command bar" (reopen via Tools → Command line)
  + Float/Dock.
- **Follow-up:** owner to eyeball `CMD_BAR_H` (my 4-line estimate) + pill spacing.

## ✅ Canvas rails — Zoom rail (CANVAS_RAIL_MENTOR, 2026-07-16, app-layer)
First floating→docked icon-rail over the canvas. All in `cad_app/src/app.rs`
(+ `settings.rs` for the `ZmRail` open flag).
- **Top dock (§1):** reserved `TopBottomPanel::top("canvas_rails")`, added AFTER the
  left rails + Inspector so it spans only the centre column and pushes the canvas
  down — the horizontal analog of the left Draw rail. Height = EXACTLY `SPECS_TRAY_H`
  (no padded band), flush-left (zero inner margin), band filled with the canvas
  colour `rgb(18,22,28)`.
- **Rails model:** `enum CanvasRail { Zoom }` + `canvas_rail_order: Vec<CanvasRail>`;
  open rails render side-by-side left→right; whole-rail **drag-reorder** wired
  (`CanvasRailDnd`) — only visible with 2+ rails.
- **Border + shadow:** 1px `#46525E` border; drop shadow on **bottom + right** (the
  canvas-facing edges) painted on a **Middle-order layer** so it falls into the
  canvas below the rail-height strip.
- **Icons (§2/§6):** 5 thin monochrome glyphs (Extents/Window/Previous/Selected/
  Reset) at a shared `RAIL_ICON_STROKE = 0.75`, tone `#C2CAD2`, hover tint. Wired to
  EXISTING entry points only: `zoom_extents()`, `zoom_start("w")`, `zoom_previous()`,
  `zoom_start("o")`, and the View-menu Reset View action. Click runs; right-click
  icon → Close (that icon); right-click grip → Close Zoom rail / Reset.
- **Unified grip (§5):** one `paint_rail_grip` used by BOTH the Specs rail and the
  canvas rails — five **5×1.5px** lines, 1.5px gap, **`#1A2430`** (surface-1), **5px**
  inset. (Replaced the Specs rail's old 3×1/2px `#223040` grip.)
- **Tools toggle (§4):** "Zoom rail" cyan-check row, persisted to `env.ZmRail`.
- **Follow-ups:** owner to eyeball icon-stroke crispness (bump 0.75→≤1.0 if soft).

## ✅ Dimension rail + rail polish (CANVAS_RAIL §6b/§1/§2, 2026-07-17, app-layer)
Second canvas rail + a batch of shared-rail refinements. `cad_app/src/app.rs`
(+ `settings.rs`: `DmRail`, `CnvRlO`).
- **Dimension rail (§6b):** 7 flat icons, no flyouts — Dimension(auto, cyan spark),
  Horizontal/Vertical/Aligned/Radius/Diameter, Dim Style. Wired to EXISTING entry
  points only: type icons `run_command("dim")` then the matching keyword (the
  DimForce intercept); Dim Style `run_command("dimstyle")`. Tools "Dimension rail"
  toggle (`env.DmRail`).
- **Unified `RailIcon`** enum (`Zoom(ZoomIcon)`|`Dim(DimIcon)`) so both rails share
  the whole renderer (dock/grip/shadow/close/reset/reorder) — no per-rail fork.
- **Flush dock (§1):** rails butt with 0 gap (`item_spacing.x=0`); the 1px `#46525E`
  border + a per-rail RIGHT shadow are the seam separator.
- **Shadow (§1/§2):** `paint_rail_shadow(tray, steps)` — soft ~46%→5% gradient on
  bottom + right, Middle-order layer so it lands on the canvas. Bottom tiles
  continuously; right on EVERY rail. Specs rail got the SAME shadow (§2) but its
  tray is inset within the 30px row (currently 29px, 1px margin, 1-step reach) so
  the shadow stays on the menu-bar chrome, not the dock below. (Height owner-tuned
  27→28→29; a taller *row* is the alt if a fuller specs shadow is wanted.)
- **Uniform icon sizing (§2):** every glyph fit to a shared `inner = r.shrink(7%)`
  (~86%); circles use r*0.45 (~90%, round allowance). Radius/Diameter/Previous
  enlarged to match.
- **Drag-reorder (§1) restored:** regressed when the rail became a reserved panel
  (icon cells ate the drag). Now icon cells + grip are `click_and_drag` drag
  SOURCES (click still runs; drag reorders), tray is the drop TARGET; SWAP in
  `canvas_rail_order`; order persists via `env.CnvRlO`.

## ✅ DIM + draw command-flow fixes (2026-07-15, app-layer, all in `cad_app/src/app.rs`)
- **`dim` keeps running** — after committing a dimension it loops back to
  first-point (`WaitingForP1`, tool stays `Tool::Dim`) instead of exiting; Esc
  exits. (`place_dim_point` commit arm.)
- **`dim` subcommands now work** — type `horizontal`/`vertical`/`aligned`/
  `radius`/`diameter` (or `h`/`v`/`a`/`r`/`d`, plus `auto`) to force the next
  dim's TYPE. New `DimForce` enum + `dim_force` field, honoured in
  `place_dim_point` (`WaitingForP1`/`WaitingForP2`). Intercepted at the TOP of
  `run_command` (pre-parser) — the OLD post-parser flip was dead because the cmd
  line does `mem::take(self.cmd)` on submit, so `self.cmd` was already empty.
  Sticky across the loop; reset to `Auto` on a fresh `dim`.
- **Esc = exit for pline/spline** — a single Esc now exits the command (commits
  the drawn run via `commit_active_draw`, matching LINE + Enter), instead of
  popping ONE vertex per press. (Owner rule: inside a command Esc = exit.)
  Note: Esc no longer removes just the last vertex — add a separate `U`/Backspace
  handler later if per-vertex undo mid-draw is wanted.
- **Radius/diameter no doubled leader** — `dim_render_geometry` drew TWO leader
  segments (`center→on_circle` AND `on_circle→leader_end`); the 2nd tracked the
  cursor and overlapped the radius line as a doubled "dragging line". Removed it —
  `leader_end` now positions the TEXT only. (If text is dragged outside the
  circle it floats with no connector; add an AutoCAD leader-shoulder later if
  wanted.)

## ▶ RESUME HERE (next session)
UI redesign of the top bar is in progress and looking good. Done so far: two-line
top bar (customizable Quick Access row + menu categories), tall logo column with
the real PNG (Lanczos-downscaled), slim "Quick access" drop window under the
chevron with painted checkmarks + auto-width. Latest commit: `63c8936`.
**Next, pick up with:**
  1. **Window buttons (min/max/close)** next to "AutoRASM 2026" — needs the user's
     **A** (frameless custom title bar, modern look, needs Win resize handling) vs
     **B** (keep OS title bar). Waiting on the user's choice. (issue U3)
  2. Possibly enlarge the logo column if it still reads small/soft.
  3. The command-icon (drafting tools) strip restyle — "later" per the user.
  4. QAT persistence across restarts (issue U2).
Also still open and parked: the **line↔polyline FILLET bug** (issue #1) — needs a
session dump + the polyline's vertex data.
NOT pushed yet — many local commits (UI + geometry fixes); push when the user OKs.

Legend: 🔴 broken / confirmed not working · 🟡 partial / needs follow-up · 🔵 not started · ⚪ needs info from user

---

## 🔴 OPEN BUGS (confirmed still broken)

### 1. FILLET line ↔ polyline still produces a wrong result
- **Symptom:** filleting a line to a polyline distorts the polyline. Exploding
  the polyline first, then filleting a bare segment, works correctly.
- **Status:** attempted fix `c78af96` (move corner-side free tip / refuse interior)
  did NOT rectify it. Still broken.
- **What I need to diagnose:** ⚪ a SESSION DUMP of the failing fillet **plus the
  polyline's data** — specifically: is the polyline open or closed? how many
  vertices, and which segment is clicked? Possible causes still on the table:
  (a) the polyline is closed → my code errors, but user sees a change from a
  prior step; (b) the clicked segment is interior so it should error but doesn't;
  (c) the solver picks a tangent point far from the pick so the free tip still
  yanks; (d) the fillet arc is added but the trim direction is wrong.
- **Files:** `cad_kernel/src/fillet.rs` (`fillet_geoms`, `rebuild_side`,
  `poly_moved_vertex`), `cad_app/src/app.rs` (`apply_fillet_general`).

---

## 🟡 PARTIAL / NEEDS FOLLOW-UP

### 2. Two-segment polyline corner fillet doesn't auto-update on re-fillet
- Re-filleting with a new radius UPDATES corners only in **P (whole-polyline)**
  mode. Picking the same two segments again after a fillet won't update (they're
  no longer adjacent — an arc sits between them).
- **Files:** `cad_kernel/src/fillet.rs` (`fillet_polyline_corner`).

### 3. FILLET/CHAMFER on SPLINE and ELLIPSE-ARC not implemented
- They have no simple offset locus. Plan: tessellate to a dense polyline first
  (result becomes a polyline), or add a numerical tangent-circle solver.
- Currently returns a clear "not supported" message.

### 4. FILLET/CHAMFER of two NON-ADJACENT segments of one polyline
- Currently errors ("segments must be adjacent"). AutoCAD removes the
  intervening segments. Not implemented.

---

## 🟡 SETTINGS / VARIABLES — registry-driven (mostly done)
- **Single source of truth is now `cad_app/src/varreg.rs`** (240 vars, 40 wired
  = the real UserEnv fields). `Variables.md` + the HTML mockup are superseded by
  it — keep `varreg.rs` updated; reconcile `Variables.md` to match when time
  permits. Decisions locked: show ALL vars, code defaults win, Option A (unwired
  disabled), all three CLI styles.
- DONE: registry `c4998fb`; settings page (sidebar + typed rows + status badges)
  `0199360`; CLI `setvar`/bare-name `b9b53c3`.
- OPEN follow-ups: (1) wire the ~6 overlap vars to LIVE state (OsnOpt↔snap_enabled,
  PkAdd↔select_remove_mode, SnpPri, audit colours) instead of independent fields;
  (2) flip Planned→Active + wire read-sites as features land; (3) old env_bool/
  env_u8/draw_settings_preview helpers now dead (remove or repurpose);
  (4) section icons in the sidebar (mockup has emoji per section).

## 🟡 UI REDESIGN — in progress

### U2. Quick Access Toolbar — persistence + real icons
- `qat_actions` customization is in-session only (resets on restart) — persist it
  (e.g. in UserEnv / a small config). Shortcut glyphs are simple painted
  placeholders; swap for real icon art when the command-icon set is designed.

### U3. Custom title bar / window buttons (min · max · close)
- User wants min/maximize/close buttons next to "AutoRASM 2026" and questions the
  OS "RUST_CAD" title bar. Proper fix = frameless window (`with_decorations(false)`)
  + a custom draggable title bar with the three window buttons, plus resize
  handling on Windows (borderless winit windows need explicit edge-resize, e.g.
  `ViewportCommand::BeginResize`). Deferred pending user OK (resize risk). The OS
  title was renamed to "AutoRASM 2026" in the meantime.

## 🔵 NOT STARTED / DEFERRED

### E1. Ellipse, Ellipse-arc & Point commands don't start an interactive tool 🟡
- **Symptom (session dumps 2026-07-02/03):** `ellipse` errors `usage: ellipse
  cx,cy …`, `point` errors `usage: point x,y` (both **parametric**, needing
  coords — no interactive click-tool); `ellipsearc` → `unknown command`. Because
  the tool never switches, the next canvas click draws with the **previously-
  active tool** (e.g. a Rectangle). Same result whether typed OR clicked on the
  rail — the rail dispatches the identical token.
- **Where:** `DRAW_CMDS` tokens `ellipse` / `ellipsearc` / `point`; the parser/
  `run_command` provide no interactive tool for them.
- **Status:** **ellipse/ellipsearc FIX MERGED** from dokkandar (`f15b0c6`,
  parser.rs: bare `ellipse` enters the tool + adds `ellipsearc`) — pending owner
  visual verification. `point` may still need its own tool. Was surfaced by the
  Command-Registry work (the registry faithfully mirrors the arrays).

### E3. PLINE has no interactive sub-options 🔴
- **Symptom:** while the Polyline tool is active, typing `l` runs the global
  **Line** command (parser alias `l→line`) instead of a PLINE sub-option
  (AutoCAD: Line/Arc/Close/Undo/Length…). The tool switches to Line mid-run.
- **Status:** PRE-EXISTING; the parser resolves single-letter aliases globally
  and PLINE's tool state machine doesn't intercept them. Frozen (parser + tool
  state) — separate from the registry migration.

### E4. WALL tool — thickness sub-option + stale prompt line
- **Symptom (2026-07-02):** wall prompt offers `(t = thickness)` but not a `d`
  option the owner expects; and a **stale command-procedure line** renders above
  the command bar/pill during the wall run.
- **Status:** PRE-EXISTING; wall tool state machine + command-bar prompt render.
  Frozen tool logic — separate track.

### E5. DIM / osnap — vertex snap & radial dimensions
- **Symptom (2026-07-02):** DIM snaps the two free ends of a standalone line, but
  does NOT recognise the **shared joint vertex** of a continuous polyline;
  picking an **arc/circle** gives no radial (radius) dimension.
- **Status:** PRE-EXISTING; DIM tool + object-snap logic (related to E2). Frozen
  tool/snap code — separate track.

### E2. DObject-snap extension / tracking lines not implemented
- **Symptom:** object snaps don't project **extension lines** (AutoCAD-style
  osnap tracking — hovering an endpoint/edge should rubber-band an alignment
  guide). Requested 2026-07-02; not part of the original UI/registry work.
- **Status:** pending feature — parked for later.

### R1. Command-registry Phase-2 debug dump — issue to revisit ⚪
- **Reported (2026-07-03):** owner hit an issue with the temporary
  **Tools ▸ Debug ▸ "Command registry dump"** window (Phase 2 verification).
  Details to be captured when we revisit.
- **Status:** DEFERRED by owner — **revisit after the registry migration
  (Phases 5/6/6b/7) is finished**, then check it together. The dump is a
  temporary diagnostic, so this does not block the registry phases.
- **Where:** dump block in `cad_app/src/app.rs` (search `cmd_dump_open` /
  "Command registry dump"); data from `cad_app/src/command.rs` `build()`.

### M1. Dropdown-menu conformance (MENU_DROPDOWN_MENTOR) 🟡
- **ALL 9 category menus DONE** — File / Edit / Draw / Modify / View / Formative /
  Utilities / Tools / Help all route through the ONE shared painter with the §1
  metrics (12 pad, 14 gap, 26 band, 20 icon, aligned arrow column, SM(4) flyout).
  Draw is committed+pushed (`5aba313`); the rest are working-tree (builds green,
  **UNCOMMITTED**). Verified on-screen (File icons, Formative→Styles→picker nesting,
  Tools headings+checkboxes, Import/Debug flyouts).
- **Shared machinery** (`cad_app/src/app.rs`): `paint_menu_row` (row painter),
  `menu_hug_geometry` (ONE width/arrow source, LINE vs ZONE trailing), `custom_menu`
  (edge-to-edge chrome), `menu_divider`, `menu_heading_row` (§8 caption),
  `RowT` (unified Code/Hint/Arrow/Shortcut/CodeArrow), `icon_for(key)` (§7 single
  icon lookup — File reuses the QAT New/Open/Save glyphs via `MenuIcon::Qat`),
  `MenuIcon::Check` (§8 cyan checkbox).
- **§9 generalized flyout** — `FlyMenu`/`FlyFrame`/`FlyItem`/`FlyAct` + a frame
  STACK (`menu_flyouts: Vec<FlyFrame>`), `flyout_items(&self)` (built fresh each
  frame) + `flyout_activate(&mut self)` + `render_menu_flyouts`. Hosts Method,
  Insert, Import, Dimension, Styles (→ nested DimStylePick / WallStylePick), Debug
  (checkboxes + headings + dynamic labels + destructive). Hover-open, commit-on-
  click, arbitrary nesting (verified 3 levels: Formative→Styles→picker).
- **Label trims applied:** `Zoom Extents`, `Distance`, `List` (Tools + Utilities).
  Kept verbatim (flagged): `Zoom Extents (fit all)`→done; Dimension flyout's
  `Dimension  (smart: linear · radius · diameter)` — owner may trim. Edit shortcuts
  `Ctrl+C/V/G` + Tools `Ctrl+Shift+P` now render right-aligned muted Mono (§1).
- **Edit category pass (2026-07-13):** `Erase selection`→`Erase` (label only, cmd
  unchanged). **New app-layer shortcuts** wired alongside Ctrl+C/V/G in the `update`
  input block: **Select All = Shift+A**, **Deselect All = Ctrl/Cmd+D** — both shown
  right-aligned in the menu, both verified on-screen (Shift+A→6 sel, Ctrl+D→0 sel),
  **no binding conflicts** (no prior A/D global bind). Shift+A drops its `"A"` text
  event so it selects instead of typing (gated by cmd-empty like Ctrl+C/V/G).
- **Shortcut font → Geist (GLOBAL, 2026-07-13):** the shared `RowT::Shortcut` path
  now renders in `typ::hint` (Geist 11, muted) not Mono — one change point in
  `paint_menu_row` + matching `hw` measurer in `menu_hug_geometry`. Mono stays only
  for `(CODE)` + numbers. Verified in Edit (Ctrl+C/V/G, Shift+A, Ctrl+D) AND Tools
  (Ctrl+Shift+P). **Undo/Redo cmd-glyphs recentered** on x=0 (`draw_cmd_glyph`) so
  they align in the icon column — those glyphs are Edit-menu-only, safe to change.
- **Arrow-column gap 6→32 (GLOBAL, §2, 2026-07-13):** new `MENU_ARROW_GAP=32` const;
  `menu_hug_geometry` decoupled so the submenu-▸ column = `base + 32` while shortcuts
  keep the 6 gap and right-align to the 12 right pad (independent). One change point →
  every menu. Verified on Draw (Circle/Arc/Insert-Block arrows ~32px past `Wall
  (t = thickness)`, menu hugs to the column). Shortcuts unaffected.
- **Tools category pass (2026-07-13):**
  - **§8 real checkbox in `MenuIcon::Check`** — now ALWAYS draws the Inspector-style
    16×16 r4 box: OFF = surface-0 fill + 1px `border` (muted, never a blank slot);
    ON = cyan fill + on-accent check. Applies to every toggle row (Command line,
    Layers, Pens, Inspector, DObjects, rails, Snap, Session Recorder).
  - **Session Recorder** — dropped the `🛰` (tofu □); now a plain toggle row.
  - **Text Style…** removed from Tools (lives in Formative → Styles).
  - **§10 menu-launch positioning + bring-to-front (2026-07-13):**
    - **Position:** `apply_dock_pos` applies a `menu_launch_anchor` (id→pos) as
      `default_pos` (first-open only; egui remembers user moves after). Tools records
      the anchor adjacent-right/top-aligned to the clicked row (`r.right()+8, r.top()`).
    - **Bring-to-front (`raise_windows` queue):** on every menu-open, the panel id is
      queued; consumed once when it renders. `raise_after_show` `move_to_top`s the
      egui::Window panels (Layers / Pens / DObjects / **Session Recorder**);
      `raise_dock_after_show` raises the `dock::HOST` float area `(id,"float")` for
      **Inspector / Command line** when floating (docked = pinned edge, no-op).
    - **Session Recorder** now anchors adjacent-right + raises (was left/behind); given
      `apply_dock_pos("Session Recorder")`.
    - Remembered geometry still wins for position; raise fires regardless of position.
    - **Snap window** toggle has NO renderer (dead toggle — nothing to position); left
      as a plain checkbox. Inspector/Command-line anchor entries are inert (those use
      the dock host, not `apply_dock_pos`) — raise is what applies to them.
- **Missing icons (reserved 20px slot — later icon-assign pass):** Edit → Paste,
  Group, Add to Group, Ungroup, Select All, Deselect All, Settings…; Modify →
  Inspector…; View → all 4 zoom; Help → both; File → Import/parametric/Exit;
  Formative → Layers/Pens/Styles; most of Tools. (Add via one `icon_for` entry each.)
- **Pending / notes:**
  1. **Owner visual review** → then assign missing icons (one `icon_for` line each)
     + confirm the Dimension-flyout label trim.
  2. **Commit** the whole conversion once reviewed.
  3. **`🛰` (Session Recorder) / `∩` (intersect) render as tofu □** — pre-existing
     (glyphs absent from Geist/JetBrains Mono; original had the same). Swap to ASCII
     or add an emoji fallback font if wanted.
  4. **Tools checkbox rows** omit `close_menu` so you can flip several — confirm egui
     keeps the menu open on a frameless-Button click (if it auto-closes, revisit).
  5. **Parked global hover sliver** (§3) — untouched by design; fixes everywhere at
     once when solved.

### SR1. Specs rail (SPEC_RAIL_MENTOR) — Phase 1 DONE (selection-aware), Phase 2 deferred 🟡
- **Built (2026-07-13, working tree, builds green):** horizontal current-spec tray
  after Help. State: `specs_rail_open`, `specs_box_order: Vec<SpecsBox>`,
  `specs_box_shown: [bool;4]`. Method `specs_rail`; glyphs `paint_bulb`/`paint_snowflake`
  /`paint_lock`; enum `SpecsBox` + `SpecsDnd`. Unified tray (`border` fill, **square**,
  fills the row), recessed surface-0 r4 boxes + 5-line grip; 1px border line flush on top.
- **SELECTION-AWARE (§0, two modes):** targets = same as the Inspector
  (`selection`/`selected`).
  - **With a selection** — boxes show the selected dobjects' Layer/Linetype/Color/Pen
    (mixed → `Various`, muted). Picking **applies to the selection** via the Inspector
    edit path: Layer/Linetype/Pen → `props_apply` (one undo step); Color → the shared
    ACI wheel (`aci_pick_many` + `AciPickRequest::DobjectMany`). Layer toggles act on
    the selection's **shared layer**; mixed layers (`Various`) → toggles **dimmed +
    disabled**. Live-updates on selection change.
  - **No selection** — Layer box ▼ sets the active layer + toggles are live;
    Color/Linetype/Pen show ByLayer **read-only, inert ▼** (Phase-2 seam).
- **Visual fixes:** names truncate to **8 letters + …** (8px before the toggles);
  toggle spacing **doubled** (t_gap 28); **square** tray, flush/full-height; linetype
  dash + pen thick previews share ONE `PREVIEW_LEN=28` const (can't drift).
- Grip right-click → box show/hide + Close rail; box right-click → close box;
  drag-reorder (`SpecsDnd`); **Tools "Specs rail"** cyan-check toggle.
- **Not verified on-screen** (screenshots off) — owner to eyeball box widths
  (Layer 208 / Linetype 156 / Color 138 / Pen 140), toggle spacing, tray flush.
- **PHASE 2 DONE (2026-07-14) — current specs for new dobjects (§11):**
  - **The ONE frozen touch:** `cad_kernel/src/document.rs` — added `current_color`
    (`Color`), `current_linetype` (`u32`), `current_lineweight` (`Lineweight`) fields
    (default ByLayer/Continuous/ByLayer), and in `Doc::push` a single gated read: a
    **fresh default-styled** dobject (`DObject::new` → `Style::default()`: layer 0 +
    ByLayer/Continuous/1.0/ByLayer/visible) picks up the current specs. Copies /
    derivatives come via `with_style` carrying an explicit style / non-zero layer →
    guard is false → untouched (**no leak into mirror/offset/copy**). Parser /
    run_command / tools NOT touched. Central draw path `add_dobject` uses `DObject::new`.
  - **Rail no-selection Color/Linetype/Pen now LIVE:** picking sets `doc.current_*`;
    `By Layer` resets the axis. Color swatch → ACI wheel (`AciPickRequest::CurrentColor`
    → `doc.current_color`); ▼ → popup with By-Layer reset. Linetype/Pen popups gained a
    By-Layer row. Writes route by mode (selection → `props_apply`; none → `doc.current_*`).
  - **Sticky** (persists until redefined); **read-back** works — a dobject stamped with
    an explicit current_* selects back as that value (Mode A). current_* are **session
    state** (not persisted to RSM; the reader defaults them via `..Document::default()`).
  - Undo snapshots clone current_* with the doc (undo also reverts them — minor).
- **Persistence:** box order/shown + current_* are session-only (not on disk yet).
- **Four fixes (2026-07-14):**
  1. **Grip right-click menu** → now exactly **Close specs rail** + **Reset** (Reset
     restores all 4 bars, default order). Per-box right-click still closes that box.
  2. **Tools "Specs rail" toggle** — confirmed present all along (`check_row!` at the
     Command-rails group, bound to `specs_rail_open`); earlier "missing" was a stale
     build (all Specs-rail work is uncommitted on top of `04d7aa2`).
  3. **Pen-width render bug FIXED.** Diagnosis: (a) the lineweight IS written to
     `d.style.lineweight` (props_apply / current_lineweight); (b) the renderer ignored
     it — CPU `draw_dobject`→`draw_dobject_thick(…, 1.6)` and GPU `half_w = 0.8/scale`
     were both **fixed constants**. Added `CadApp::lineweight_px(d)` (resolve_lineweight
     → px; 0.25mm=1.6px baseline, scales up, clamp [1,24]); CPU `paint_dobject_with_style`
     now threads it (dash stroke + `draw_dobject_thick`), GPU uses per-dobject
     `half_w = lineweight_px*0.5/sc`. Default mode is **CPU** → lines/polylines/circles/
     arcs all reflect the pen now. **Known gap:** GPU-mode circles/arcs/ellipses use
     their own shader pipelines (fixed hairline, not `half_w`) → they won't reflect
     lineweight in GPU mode until the shaders take a width (separate pass).
  4. **Grip spacing** → grip sits **2px** from the tray's right edge (`grip_edge`).
- **More fixes (2026-07-15):**
  - **Tools "Specs rail" → submenu** (`FlyMenu::SpecsRail`): **All** (whole rail) +
    **Layers/Ltype/Color/Width bar** checkboxes. Bars read checked only when All is on
    (`on && specs_box_shown[i]`) — All=off shows every bar unchecked. Grip menu still
    Close+Reset; per-box right-click still closes that box.
  - **Category-name alignment:** category row height pinned to `SPECS_TRAY_H` (30) via
    `interact_size.y` in `menu::bar` (always, not just when the rail's up), so the
    File/Edit/… text vertically centres — aligned with the rail box text, and centred
    (not top-stuck) even when the rail is hidden.
  - **Pen-width / thick-line corners:** wide separate `Line` dobjects can't miter per
    segment (butt=gap, round=rounded, square=overshoot — each tried + rejected). Root
    cause: a polyline is ONE `Shape::line` egui-miters; separate lines are separate
    paths. Fix = `paint_line_corner_fills` (CPU post-pass): bevel-fill each shared
    vertex with the convex hull (`convex_hull_px`) of the meeting wide lines' cap
    corners (`V ± perp·half_w`), grouped per vertex+colour — bounded (no overshoot),
    straight (no round), bridges the gap (sharp). Only wide (>2px) lines. **Owner
    verifying**; if acute corners read as a flat bevel, extend toward a true miter apex
    (with a limit). GPU-mode line/circle/arc lineweight still a separate shader pass.

### M2. Dialog header conformance (HEADER_STANDARD_MENTOR §4) 🔵
- The ~25 `egui::Window` dialogs (Hatch, Block, Insert Block, DWG, raster,
  parametric, + managers) still use egui's default title bar. Adopt the shared
  **Floating `dock::header_band`** (32 chrome band, close ×). Deferred — separate
  pass from the palette (which already conforms).

### E6. "End command" gesture — right-click = Esc = smart end 🔵
- **Requested (2026-07-04):** in the middle of any command, **right-click and Esc
  should do the SAME thing** — an "end command" that resolves by context:
  - **Multi-point draw with enough points** (Line ≥2, Polyline ≥2, Spline ≥3,
    Wall run ≥1 seg) → **commit up to the last PLACED point** (finish, keep the
    geometry; drop the rubber-band segment to the cursor) → then fresh
    (`Tool::None`). The exact primitive already exists: `commit_active_draw()`.
  - **Too few points / non-draw commands / prompt flows / block-insert** →
    **cancel** to fresh (clear pending, cancel flows, `Tool::None`).
  - **Active sub-session** (trim/extend/hatch/offset/array/select) → finish the
    session (as its Enter/Esc do today).
- **Decisions to confirm before building:**
  1. This **changes Esc's current pline/spline behaviour** (today Esc *drops only
     the last vertex*, stays in the tool). New rule = Esc/right-click *finish the
     run*. → move "remove last vertex" to **Backspace** (recommended), or make
     ONLY right-click finish while Esc keeps drop-last (breaks "Esc = right-click").
  2. Which tools commit-partial: proposed **Line / Polyline / Spline / Wall**;
     Circle/Arc/Ellipse/Rectangle/Point just cancel.
  3. **Right-click isn't wired to command-end today** (only logged; primary does
     the clicking) — confirm it doesn't collide with pan / context-menu first.
- **Where:** Esc handler `cad_app/src/app.rs` (search `Key::Escape` ~L21101 — the
  pline drop-last block); Enter/finish path (`commit_active_draw` ~L17964, called
  ~L21550); canvas right-click (`PointerButton::Secondary` ~L23293).
- **Status:** DEFERRED by owner — pending the three decisions above.

### 5. Groups not persisted to `.rsm`
- Groups are in-session only; saving/reloading drops them.

### 6. Hatch self-sufficiency
- Hatch is purely associative (no own baked boundary) → Move on a hatch is a
  no-op; deleting a boundary shrinks/removes it. User wants hatches to own a
  baked invisible boundary. (See PROJECT_NOTES "Hatch rules".)

---

## ⚪ NEEDS INFO / OLD UNCONFIRMED

### 7. "Arc curves the wrong way after pe + j" (old report)
- A diagnostic was added to `pedit_join_selected` (prints `src arc:` / `pl v[i]`).
  Needs a session dump with those lines to confirm whether it's still happening.

---

## 🔧 HOUSEKEEPING

### UI baseline snapshot (2026-06-25)
- Before the UI redesign, the current UI state was saved as branch + tag
  **`ui-baseline-2026-06-25`** (at commit `5e27101`). To revert the whole UI:
  `git checkout ui-baseline-2026-06-25`. To revert just one file:
  `git checkout ui-baseline-2026-06-25 -- cad_app/src/app.rs`.

### 8. Unpushed commits
- The branch has local commits not yet pushed to GitHub
  (`b0a2291` → `c78af96`, plus the Ctrl+Z work `a5a6327`). Push when ready.

### 9. Reconcile with `origin/main`
- `origin/main` is ~14 commits ahead from another machine with OVERLAPPING
  file-dialog / zoom / block work. Do NOT blind-merge — review first.

---

## ✅ RESOLVED THIS SESSION (for reference — move out when superseded)
- **dokkandar/Auto_RASM merge (2026-07-03, `7aecd7d`..`8ecbe47`, 13 commits on
  `windows-ui-session-2026-06-20`):** full GPU renderer (circle/arc/ellipse/line/
  fill pipelines + APX mode + hatch cache), backend crates wholesale +
  **cad_param & cad_raster**, ellipse parser fix (E1), hatch .pat, grips drag-only,
  open zoom-to-fit, PLINE Esc, wall X-junction + explode, DWG open (+ Windows
  dwgconv.cmd), raster→vector editor, parametric constraint mode. Whole workspace
  builds green. **Pending owner visual verification of each feature.** See memory
  `project_autorasm_dokkandar_merge`.
- EXTEND line → tangent circle (line∩circle tangent on large/long lines) `0afaa97`
- TTR tangent-object pick: object-snap suppressed `0afaa97`
- DIMENSION click-pick on the dim line `68e80c7`
- Fillet/chamfer object-snap noise while picking `73f0634`
- Fillet P re-apply updates radius (no stacking) `3fed3b2`
- Fillet too-big radius guard + re-prompt `113cab0`
- Generalized fillet/chamfer (polylines/arcs/P option) `b0a2291`
  — NOTE: the line↔polyline part is still buggy, see issue #1.
- UI: two-line top bar — customizable Quick Access row + menu categories,
  logo column spanning both rows (real PNG asset), slim "Quick access" drop
  window. `4a300d5` `6a8e075` `d733340`
