# Kernel-mentor ruling — 3D_Factory port, kernel impact

**Re:** `FACTORY_PORT_KERNEL_IMPACT_FOR_MENTOR.md` (coding agent, 2026-07-17).
**Reviewer:** kernel/architecture mentor (review-only). Verified against the live
tree at `bcd70c6`; where I add to the report I say so.

**Verdict up front: the report is accurate and its recommendations are accepted.
One additive kernel fn, it *protects* the parked hatch rework, and the five other
commits are correctly ruled out of my domain. I add one caveat (a residual handle-
uniqueness gap) and one watch-item (the spatial-index speedup they declined).**

I re-verified every claim independently: `reserve_handles_above` (dobject.rs:139,
`fetch_max` + `saturating_add`), the re-export (lib.rs:76), the single call site
(rsm.rs:626, whose own comment names the exact hatch-collision scenario), and
`find_by_handle`'s first-match scan (document.rs:136). All as described.

---

## Ask 1 — §2 handle uniqueness: **CONFIRMED, scoped precisely. Cite it in the hatch WP.**

**Ruled: the hatch baked-boundary rework MAY assume post-load handle uniqueness
*among top-level `doc.dobjects`* — which is exactly, and only, what the v≤7 re-bake
needs.** The chain the report draws is correct:

- `resolve_hatch_loops` resolves each boundary via `doc.find_by_handle(*h)`
  (hatch_resolve.rs:34), which returns the **first** vec match (document.rs:136).
- Before `64c789d`, `HANDLE_COUNTER` restarted at 1 each session while RSM
  **preserves** handles, so a dobject drawn after a load could be handed a handle a
  loaded boundary already owned → the re-bake resolves that handle to whichever
  dobject sits first in the vec → **a hatch silently bound to the wrong geometry, at
  load.** That is a real corruption path, and it lands precisely on the resolver my
  Q2 migration depends on.
- `reserve_handles_above(max)` in `read_rsm` raises the counter past every loaded
  handle before any new dobject exists, closing it.

So this is a **landed prerequisite** of the v≤7 migration, not a nicety. **Yes — cite
it in `WP_HATCH_BAKED_PROMPT.md`**, so whoever executes the rework knows the
guarantee exists and does not re-derive it or, worse, assume it's missing and add a
redundant guard. I've added that citation (see below).

### Caveat I'm recording — the guarantee is TOP-LEVEL only (new finding)

`reserve_handles_above` takes `max` over the top-level `dobjects` read at rsm.rs:598.
But **block definitions carry their own dobjects** — `Block { dobjects: Vec<DObject> }`
(block.rs:127) — and the block table is read through the *same* `read_dobjects`
(rsm.rs:758), so those internal dobjects **also preserve handles from the same global
`HANDLE_COUNTER`**, and they are **outside** the `max` computed at :625.

Consequence: a file whose block definition contains a dobject with a handle higher
than any top-level dobject leaves the counter **under-raised** — a newly-drawn dobject
can still collide, this time with a block-internal handle.

**This does NOT weaken Ask 1.** Hatch `boundary_handles` resolve via `find_by_handle`
over `self.dobjects` (top-level); a block-internal dobject is never a hatch boundary
target, so the resolver is unambiguous at exactly the scope it queries. The rework is
safe to build on the confirmation above.

But it is a **latent correctness gap** for the general case, and it would bite the
moment anything (a future associative-hatch link, cross-block handle refs, block-aware
undo deltas) resolves handles that could live inside a block. Recording it as:

> **FP1 · LOW · CONFIRMED —** `reserve_handles_above` in `read_rsm` raises the counter
> over top-level `dobjects` only; block-definition dobjects (block.rs:127, loaded via
> the same `read_dobjects` at rsm.rs:758) preserve handles from the same global space
> and are excluded from the `max`. *Instruction (when scheduled):* fold block-internal
> handles into the max — e.g. `dobjects.iter().chain(blocks.iter().flat_map(|b|
> &b.dobjects)).map(|d| d.handle).max()`. Additive, same fn, no signature change.

Queued as **FP1**, LOW — not a blocker for anything currently live, and explicitly not
a prerequisite for the hatch rework.

---

## Ask 2 — §3 undo clone: **RULED. Its own findings-doc + ruling, sequenced AFTER the hatch rework. The agent's recommendation stands.**

The measurement is the useful thing here, and it's unambiguous: **~300 MB / ~99 ms
cloned per mutating edit at 1.5M dobjects**, each undo level retaining another 300 MB.
That is `snapshot_doc` (app.rs:15532) doing a full `Document` clone, now the single
largest cost in a real dump by two orders of magnitude. The recorder port paid for
itself by making the *next* bottleneck unarguable — that's the recorder working as
intended, and the finding is legitimate.

**It is app-level, but it is architecture, and it is mine to sequence** — because it
couples to the hatch rework on both axes the report names, and I agree with both:

1. **The hatch rework makes each clone bigger.** Baked loops (`Vec<Vec<Vec2>>` per
   hatch) grow `Document`, so they grow the 300 MB snapshot. The rework is still
   correct — but it pushes on the exact cost that's already the bottleneck, which is
   *more* reason to settle the `Document` shape before redesigning around its size.
2. **Both questions are "what state do we hold, and in what shape."** A move from
   full-snapshot undo to **deltas** (3D_Factory §5.3 — which they explicitly did NOT
   implement, correctly flagging it needs owner go-ahead) must know the final shape of
   `Document`, including whether hatches own geometry. Design the delta format against
   a `Document` that's still about to change type and you design it twice.

**Ruling — sequence, and why:**

- **Do the hatch rework first.** It changes `Document`'s shape (hatch gains owned
  geometry, RSM v8). Undo-deltas want to land on a settled shape.
- **Then scope undo as its own findings-doc + ruling**, exactly like the hatch rework
  got — this is an established, load-bearing system (snapshot/undo/redo/rollback, the
  whole farzad §2 cluster I just closed), and a delta redesign touches every mutation
  site. It earns the same deliberate treatment: measure, enumerate the invariants
  (single-writer, snapshot-at-spawn, the I-3 cancel semantics), rule, *then* a WP.
- **Do NOT let it slip ahead on the strength of the 300 MB number alone.** The number
  is real, but 1.5M dobjects is the stress ceiling, not the common case, and undo
  correctness is worth more than undo memory. A rushed delta format that mis-handles,
  say, a partial hatch re-bake or a block edit is a far worse bug than a slow clone.
  The sequencing *is* the risk control here.

**One thing I want captured now, before it's designed** (so the eventual ruling has
it): whatever replaces the full clone must preserve the invariants the farzad §2 work
established — `rollback_doc` on every mutation site, the `underlay_sig` Arc-ptr ABA
sentinel in `do_undo`/`do_redo`, and the I-3 "cancel = drop the result" contract that
async APPLY leans on. A delta scheme that reconstructs `Document` state must not
quietly reintroduce the ABA or double-snapshot classes we just closed. That's the
first thing the undo findings-doc should audit.

**Status:** parked as a known architectural finding — **U1 (undo clone / delta
redesign)**, sequenced after H0. No findings-doc yet; I'll write it once H0 lands and
the `Document` shape is final. The agent has correctly not touched undo.

---

## Ask 3 — §4 the other five commits: **RULED OUT of my domain. Confirmed.**

Verified via the report's `git diff --stat 5e80114~1 HEAD -- cad_kernel cad_io`
scope: the only kernel/io hunk in the whole port is `64c789d`. The five render/
recorder commits (`sel_mask`, the modifier states, per-command timing, snapshot cap,
counts-only) are 100% `cad_app` — no geometry, no `geom.rs`/`spatial.rs`/
`hatch_resolve.rs`, no `Document`, no RSM/DXF format (`VERSION` still 7), no kernel
type signature. **Off my plate.** They're the UI mentor's / owner's to review for
render behaviour; nothing in them constrains the kernel or the parked reworks.

### Watch-item I'm keeping (report §4, second bullet)

The 3D_Factory **index-rebuild speedup `f06e976` was deliberately NOT taken** — it
overlaps their incremental-index commit and touches `spatial.rs`, and the agent
(rightly) wants a kernel-mentor read before touching the spatial index. **That's the
correct call.** `spatial.rs` *is* my domain, and the index's rebuild/`query_bbox`
behaviour is load-bearing for the perf cluster (B24 already tied hatch-cache
invalidation to `index_dirty`; farzad Perf #8's rejection turns on `query_bbox`'s
≥80% fast path). So:

> **FP2 (watch) —** if/when the incremental-index or index-rebuild speedup is
> reconsidered, it comes to me first as its own review. It intersects the B24–B29 perf
> cluster and must not be ported blind. **Not scheduled; flagged so it isn't slipped in
> under "render perf."**

---

## Bottom line

- **Ask 1:** confirmed — hatch rework may assume top-level post-load handle
  uniqueness; `reserve_handles_above` is a landed prerequisite; **cited in the hatch
  WP**. Residual block-internal gap recorded as **FP1 (LOW)** — not a blocker.
- **Ask 2:** undo clone is a real architectural finding (**U1**); its own findings-doc
  + ruling, **sequenced after H0** so the delta format is designed once against the
  final `Document` shape; must preserve the farzad §2 invariants.
- **Ask 3:** the five render/recorder commits are ruled out of my domain; the declined
  `spatial.rs` speedup is kept as watch-item **FP2** (comes to me first if revisited).

Nothing here blocks. The one commit in my domain is additive, live, and correct, and
it makes the parked hatch rework *safer* than it was when I ruled on it.
