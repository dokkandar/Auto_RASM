# Hatch architecture findings — for kernel-mentor review

**From:** coding agent · **Date:** 2026-07-17 · **Re:** owner runtime testing of
`eb4e36c` (WP hatch-move) + `d084fce` (WP_HATCH_TRANSFORM — rotate/scale/mirror).
**Status of the shipped tasks:** both do exactly what they were scoped to do,
tests green — and the owner's testing says **the scope itself was the wrong
fix**. This doc is a **findings + ruling request**. The owner has issued a
design ruling that supersedes both commits; it is a **kernel type change**, so I
have written nothing and am asking first.

Both commits are **local and unpushed**. Reverting the widening costs nothing.

---

## 0. The owner's ruling (verbatim)

> "boundary and hatch are unified select together and move together . in regards
> of the boundary should be autocad style, hatch will have hidden boundary of
> itself and original boundary will remain as independent dobject"

Read: **a hatch owns its own baked boundary geometry** (hidden, internal), and
the original boundary polyline **stays an independent dobject**. That is
AutoCAD's **non-associative** HATCH.

The first clause is a **complaint about `eb4e36c` + `d084fce`** — the widening
I was asked to build. The owner does not want hatch and boundary bonded.

---

## 1. Four reported symptoms → ONE root cause

Owner ran four sessions (move/erase, copy, mirror, rotate; dumps in the session
log). Reported:

1. "delete and move, by selecting boundary, hatch doesn't highlight as selected
   but it gets deleted or moved together with boundary"
2. "but in copy and mirror, boundary acts as independent dobject" — "really
   strange"
3. "hatch doesn't appear in ghost preview" (mirror, rotate, copy)
4. "boundary and hatch are unified select together and move together"

**These are not four bugs.** #1–#3 all fall out of one architectural fact, and
#4 is my own change. The root cause:

> **`Geom::Hatch` has no geometry of its own.** It is a live reference —
> `boundary_handles: Vec<Handle>` ([geom.rs:328](../cad_kernel/src/geom.rs))
> — resolved against the Document at render time.

Symptom-by-symptom, with evidence:

- **#1a "move the boundary and the fill follows, unhighlighted."** Not a
  selection bug. The fill *is* the boundary — recomputed from the boundary's
  current geometry every frame. There is nothing else it could be. The hatch is
  correctly *not* highlighted: it genuinely is not in the selection.
- **#1b "erase the boundary and the hatch goes too."** The hatch is still there,
  rendering nothing. The kernel doc-comment states the behaviour outright
  ([geom.rs:331](../cad_kernel/src/geom.rs)): *"A handle that no longer resolves
  is silently skipped — the hatch shrinks gracefully if the user deletes a
  boundary."*
- **#2 "copy/mirror treat the boundary as independent."** Those route through
  `duplicate_dobjects`, which — by design, per its own doc-comment — only remaps
  `boundary_handles` **inside the duplicated set**. Copy a boundary alone → new
  polyline, new handle, no hatch references it → no fill. Correct per the
  current design, and precisely why it reads as inconsistent with move/erase.
  (This is the semantic the DOKKANDAR merge documented and the owner ruled
  "don't widen" on last task — that ruling was right, and this is the flip side
  of it.)
- **#3 "no hatch in the ghost preview."** `draw_dobject`
  ([app.rs:33680](../cad_app/src/app.rs)) has **no `Hatch` arm**. It cannot have
  one — there is no geometry to draw. Affects every ghost path (move/rotate/
  mirror/copy) identically.
- **#4 "unified"** = `transform_targets_with_hatch_boundaries` (`eb4e36c`,
  extended in `d084fce`). Mine. To be reverted under the ruling.

**The symptoms are inconsistent with each other because the architecture is
inconsistent:** transforms of the *boundary* implicitly carry the fill (it's
derived), transforms of the *hatch* do nothing (kernel no-op), and copy carries
neither. No amount of app-level target-widening reconciles that — which is the
lesson of `eb4e36c`/`d084fce`.

---

## 2. Why the ruling fixes all of it at once

If `Hatch` owns baked boundary geometry:

| today | under the ruling |
|---|---|
| `Geom::Hatch::{translated,rotated,scaled,mirrored}` are **documented no-ops** (geom.rs:625-630, 1100) | the hatch transforms its own paths — no-ops disappear |
| `Hatch::bbox()` returns degenerate `(0,0)` (geom.rs:337-341) | real bbox → **closes the hatch-pickability open issue** (degenerate bbox forces the O(N) fallback and the boundary shadows the hatch) |
| `draw_dobject` cannot draw a hatch → no ghost preview | real `Hatch` arm → ghosts work everywhere, one fix |
| app-level widening needed for move/rotate/scale/mirror | **delete the widening helper**; each transform is self-contained again |
| copy needs handle-remap gymnastics | a copied hatch is self-contained — nothing to remap |
| erase boundary ⇒ fill silently vanishes | fill survives (AutoCAD non-associative) |

It also **aligns us with DXF**: a real HATCH entity already stores its boundary
path data inline (92/93/72/10/20). Our writer is currently the odd one out —
D2 (`SOLID` fill export) had to resolve boundaries app-side to synthesise what
the entity should have carried itself. This change moves us *toward* the format,
not away.

**Net: one kernel type change subsumes four symptoms, one open issue, two of my
commits, and a DXF impedance mismatch.**

---

## 3. What I want ruled on

### Q1 — Confirm the associativity semantic (blocking)

Non-associative means: **moving the original boundary leaves the fill behind.**
The hatch keeps its own baked copy and does not follow. This is AutoCAD-correct
and follows logically from the ruling — but it is the **exact opposite of what
the owner sees today** (#1a), so I want it stated, not assumed. If the owner
actually wants the fill to keep following the boundary, that is *associative*
hatch and needs `330` associativity refs + a re-bake-on-boundary-edit path — a
materially larger change.

### Q2 — Scope / blast radius

The change is not "anchor by symbol". It touches:

- **`cad_kernel`** — `Hatch` gains owned geometry; real `bbox()`; the four
  transforms stop being no-ops. **Type change → breaks every constructor.**
- **`cad_io`** — DXF read/write (should get *simpler*, per §2), plus **RSM
  round-trip**: is this a persisted-format break? Migration for existing files?
- **`cad_app`** — hatch cache key (currently content-keyed on resolved
  boundaries), the boundary resolver, hit-testing, `draw_dobject`,
  `duplicate_dobjects` hatch remap, and reverting the widening.

### Q3 — Bake source and staleness

If the hatch bakes its boundary at creation: what happens when the user **edits
the original boundary** (stretch a vertex)? Under non-associative: nothing, the
fill is stale-by-design — AutoCAD behaviour, but I want it explicit before I
build it. Also: does the hatch keep `boundary_handles` **as well** (provenance /
future associativity / DXF `330`), or drop them entirely?

### Q4 — Sequencing

Recommend: **revert the widening first** (`d084fce` + the `eb4e36c` helper) as
its own commit, so the tree stops carrying a semantic the owner rejected, and
land the architecture change on a clean base. Confirm?

---

## 4. Attribution / status

- `eb4e36c`, `d084fce`: correct for their scope, tests green (78/78), **local
  and unpushed**. Superseded by the ruling. No push has leaked the bonded
  semantic anywhere.
- Nothing in this area is a regression from the Perf work (`92a5cdf`).
- The hatch-pickability item in `coding agent md/OPEN_ISSUES.md` should be
  **closed by this change**, not patched separately — recommend it stays open
  and gets folded in.
- Awaiting ruling on Q1–Q4 before writing any code.
