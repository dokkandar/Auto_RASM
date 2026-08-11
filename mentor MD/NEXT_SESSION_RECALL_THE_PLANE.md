# Next session — recall the plane when it has a drawing on it

**Owner, 2026-08-11:** *"we need to recall the plane if there is drawing in 3d."*

## The requirement

If geometry has been drawn on a plane, that plane must be **recallable** — findable, nameable,
and returnable-to. A plane that holds work is not a transient pick; it is a place in the model,
and the user must be able to get back to it.

## Where it stands

The mechanism is half-built, and the two halves came from different places:

| Piece | State |
|---|---|
| Geometry is separated **by container** — one `cad_kernel::Document` per sketch | ✅ present |
| Re-entering the same plane reopens the SAME sketch (`frames_coplanar`) | ✅ present — came with the 13cdd07 re-port |
| A plane has a **name** and a stable **id** | ❌ **deferred** — written, then dropped in the re-port |
| A **list** of planes that hold drawings, to pick from | ❌ missing |
| Planes/sketches survive save→reload | ⚠️ partial — `Model.sketches` is `#[serde(skip)]` (`cad_kernel::Document` is not `Serialize`) |

**Why the naming work was dropped:** it was built against the older `cad_solid` (P1, commit
`968269d` — `PlaneId` / `NamedPlane` / `Model.planes` / `sketch_for()`), and the re-port from
`13cdd07` replaced that crate wholesale with a version 3× richer. Their base solves *reuse* by
geometric coplanarity but has no *identity*: planes cannot be named, listed, or referred to.

So recall works today only by picking the same face again. You cannot ask "which planes have work
on them?" or "take me back to the Floor".

## What tomorrow needs

1. **Re-apply named planes onto the current `cad_solid`.** The design is settled and recorded
   (owner: *"one for machine, one for human"*) — keep all three, none derived from another:
   - `frame: Frame` — the machine's authority for every calculation (uv↔world, CSG, snapping).
   - `name: String` — the human handle ("Floor", "North Wall").
   - `id: PlaneId` — the stable link, so lookup never depends on a float compare and a rename
     cannot orphan geometry.
   Keep their `frames_coplanar` for **create-time dedup only**; identity/lookup is by id.
   Reference implementation: `git show 968269d -- cad_solid/src/lib.rs` (+7 tests, including the
   re-entry regression).
2. **Recall UI** — list planes that hold geometry, with their object count (`Ground · 4`), and
   enter one on click. The menu scaffold for this already exists in `factory3d.rs`
   (`factory_planes_menu`, written in P2 and currently stripped back).
3. **Persist them** — planes are plain serde; sketches go through `cad_io::rsm::write_rsm` into
   the `.simlux.json` sidecar keyed by `PlaneId` (hex-encoded — `Document` is not `Serialize`).
   The `on_save`/`on_open` plugin hooks are already in place and were doing exactly this before
   the re-port; see `git show 55004c6`.

## Acceptance

Draw on two different planes → both appear in the list with their counts → switch between them and
each keeps its own geometry → save, reload, and both are still there and still named.

## Also still owed (from the Units work)

`cad_light::extrude` / `extrude_handles` / `bbox` must multiply by `doc.units.metres_per_unit`.
Only affects the "keep the numbers" answer to the startup unit prompt — the "scale about 0,0"
answer already leaves a genuinely metric document. See `UNITS_DECISION_AND_PLAN.md` §4.
