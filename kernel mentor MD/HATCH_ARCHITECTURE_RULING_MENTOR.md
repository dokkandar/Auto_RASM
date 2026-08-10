# Kernel-mentor ruling — Hatch architecture (baked boundary)

**Re:** `HATCH_ARCHITECTURE_FINDINGS_FOR_MENTOR.md` (coding agent, 2026-07-17,
`27b2fa1`). **Reviewer:** kernel/architecture mentor (review-only).
Verified against live source; where I diverge from the report I say so.

**Verdict up front: the diagnosis is correct and the ruling is APPROVED. Build it.**
"Four symptoms, one root cause" is right — I had independently verified every
premise this session (`Hatch` is handle-only (geom.rs:328), `bbox()` → `(0,0)`
(337-341), `distance_to_point()` → `INFINITY` (349), the four transforms are
documented no-ops, and D2 had to resolve boundaries app-side to synthesise what
the DXF entity should have carried itself).

---

## Q1 — Associativity: CONFIRMED non-associative. And it is **not a fork.**

**Ruled: bake the boundary into the hatch; the original polyline stays an
independent dobject; moving/editing the original does NOT move the fill.** That is
the owner's ruling read literally ("original boundary will remain as independent
dobject") and it is the correct first step.

**The key point the report misses — this decision is lower-risk than it looks.**
In AutoCAD a hatch **always** owns its boundary path data inline (the DXF HATCH
entity's `92/93/72/10/20` path data — which our own D2 writer already emits).
**Associativity (HPASSOC) is an *additional* link** (`330` refs to the source
objects) that triggers a **re-bake** when the boundary is edited. So:

> **Baked geometry is the prerequisite for BOTH associative and non-associative
> hatch.** We are not choosing a branch — we are building the foundation that
> either semantic requires. If the owner later wants the fill to follow boundary
> edits, we *add* the associative link on top. **No rework.**

That removes the risk from Q1: even if the owner later changes their mind on
associativity, this change is still correct.

**On the owner's first clause** — "boundary and hatch are unified select together
and move together." The report reads it as a complaint about `eb4e36c`/`d084fce`.
It's genuinely ambiguous (it also parses as "*[the hatch and **its own**]* boundary
are unified", describing the desired end state). **It doesn't matter — both
readings converge on the same plan:** revert the widening, bake the boundary. Under
reading A the widening is unwanted; under reading B the widening bonds the hatch to
the *wrong* boundary (the original) and is still the wrong mechanism. Proceed.

**Do surface this to the owner once, plainly** (the report is right to insist):
> After this change, **moving or editing the original boundary will no longer move
> the fill** — the hatch keeps its own baked copy. That is the opposite of today's
> behaviour and is AutoCAD-correct for a non-associative hatch. Deleting the
> original boundary will also **no longer erase the fill** (fixing symptom #1b).

---

## Q2 — Blast radius. **The RSM format changes, but migration is automatic and lossless.**

**`cad_kernel`** — `Hatch` gains owned loops (e.g. `loops: Vec<Vec<Vec2>>`); real
`bbox()`; real `distance_to_point()` (point-in-polygon); the four transforms
transform the loops. **Type change breaks every constructor — that is a FEATURE:**
the compiler enumerates every site for you. Do not add a `Default` or a
back-compat constructor that lets a site skip the loops.

**`cad_io` / RSM — verified: format change, trivial migration.** rsm.rs persists
**only** `{pattern, boundary_handles}` (write 415-435, read 853-870; format doc
line 359 calls it "MVP — boundary handles + pattern code"). Adding loops is a new
field. **But old files carry the handles, and we already have
`cad_kernel::resolve_hatch_loops(hatch, doc)` (added in D2) — so an old hatch
RE-BAKES on load, reproducing exactly what that file rendered.** No data loss, no
manual migration, no user action.
- **Implementation detail that matters:** the re-bake must be a **post-load pass**,
  after ALL dobjects are read — a hatch at index 3 can reference a boundary at
  index 7. Do not try to re-bake inline per-entity.
- Reader gets a version branch (old → re-bake; new → read loops). That is
  **legitimate** back-compat for a shipped format under AGENTS Rule 4 — the rule
  bans *writer* version branching; the writer stays single-format. (Same ruling I
  gave on farzad's Rule-4 note.)

**`cad_io` / DXF — gets simpler, and unblocks a deferred item.** The writer stops
resolving app-side (the geom carries the loops). **More importantly: D2's deferred
HATCH *reader* becomes possible.** I deferred it because of a representation
mismatch — DXF has inline loops, our model had handle refs. **That mismatch
disappears**: a DXF HATCH's boundary paths map directly onto the baked loops. Flag
it as a follow-up win, don't build it in this change.

**`cad_app`** — `draw_dobject` gains a real `Hatch` arm → **ghost previews work
everywhere** (symptom #3, one fix). Hit-testing becomes real → **closes the H2
pickability issue** (agreed: fold it in, don't patch it separately). The hatch
cache and its B24 invalidation likely **simplify or become unnecessary** (no
per-frame resolution) — but treat that as a follow-up, not a prerequisite.
`duplicate_dobjects`' hatch remap becomes unnecessary (a copied hatch is
self-contained). And the widening helper is deleted.

**Accepted trade-offs (call them out, don't re-litigate):** each hatch now stores
its loops (more memory than a handle list — bounded, and it's what DXF does), and
the loops are tessellated at bake resolution. Neither is a regression:
`resolve_hatch_loops` already tessellates at fixed resolution today, so zoom
fidelity is unchanged.

---

## Q3 — Bake source, staleness, and handles: **RETAIN them, as provenance ONLY.**

- **Bake source:** at creation, from `resolve_hatch_loops(hatch, doc)` — the same
  resolver the renderer and D2 already use, so the baked fill is identical to
  what's on screen today.
- **Staleness: stale-by-design, and that is correct.** Editing the original
  boundary (stretch a vertex) does **nothing** to the fill. AutoCAD
  non-associative. Explicit, intended, documented.
- **Retain `boundary_handles`: YES.** They cost almost nothing and buy three
  things: provenance, the **hook for future associativity** (so adding it later is
  additive), and **DXF `330`** associativity refs. A dangling handle is now
  harmless — the fill is baked and survives (that IS the fix for #1b).
- **HARD INVARIANT — write it into the doc-comment:** after this change,
  `boundary_handles` are **provenance only**. The renderer, hit-test, transforms,
  bbox and DXF path-writing MUST read the **baked loops** and must **never
  re-resolve the handles**. Re-resolving would silently reintroduce the exact
  coupling we're removing. This is the one way this change can rot — a future
  contributor "helpfully" re-resolving for freshness. Consider a field name that
  makes the intent unmissable (e.g. `source_handles`).

---

## Q4 — Sequencing: **CONFIRMED. Revert first, on its own commit.**

1. **Commit 1 — revert the widening.** `d084fce` + the `eb4e36c` helper
   (`transform_targets_with_hatch_boundaries` and its four call sites). Isolates
   "remove the wrong thing" from "add the right thing" (much easier to review).
   **[UPDATED 2026-07-18: both commits were pushed to origin in the B16 backlog flush
   — the original "local, unpushed, free to drop" premise no longer holds.** Commit 1
   is now a **forward `git revert eb4e36c d084fce`** on public history, NOT a
   rebase/reset/force-push — B16 and the factory port sit on top of these commits.
   Nothing to un-leak; the widening is interim behaviour superseded forward. The
   revert commit may push normally.]**
2. **Commit 2 — the architecture change.** Note it **cannot be sliced across
   commits**: the type change breaks compilation until every consumer is updated,
   so kernel + cad_io + cad_app land together in one compile-coherent commit.
   Keep it to the *minimum* to compile + pass + preserve behaviour.
3. **Follow-ups (separate commits, do NOT bundle):** DXF HATCH *reader* (now
   unblocked), hatch-cache simplification, hatch-as-cutter (B19b — also unblocked,
   since a baked hatch can finally be intersected), associativity (if ever wanted).

**H2 (pickability):** keep it open and close it *with* this change, as recommended.

---

## Bottom line

Approved as specified. This is the rare change that pays down four symptoms, an
open issue, two superseded commits, and a format impedance mismatch at once — and
it moves us *toward* DXF rather than away. Revert first, then land it as one
coherent commit, retain the handles as provenance-only behind a hard invariant,
and let the compiler find every site.
