# 3D_Factory port — kernel impact check, for the mentor

**From:** coding agent · **Date:** 2026-07-17 · **Re:** the recorder + perf work
ported by hand from `3D_Factory` (`dokkandar/simLUX` @ `3d-factory`), commits
`5e80114..50dce48`, branch `windows-ui-session-2026-06-20`.
**Purpose:** you asked to check whether this affects your (kernel/architecture)
work. **Short answer: one additive kernel function, and it *protects* your parked
hatch rework rather than threatening it — plus the work surfaced ONE
architectural finding (the undo clone) that couples to that rework and needs your
call.** Everything else is `cad_app`-only. All local, nothing pushed.

---

## 1. The ONLY kernel/io change in the whole port

Verified with `git diff --stat 5e80114~1 HEAD -- cad_kernel cad_io`: the entire
6-commit port touches kernel/io in exactly **one** commit, `64c789d`:

```
cad_io/src/rsm.rs         | 51 +   (a call + tests)
cad_kernel/src/dobject.rs | 28 +   (one new fn + a corrected comment)
cad_kernel/src/lib.rs     |  2     (re-export)
```

The other five commits (`sel_mask`, the five modifier states, per-command timing,
snapshot cap, counts-only) are **100% `cad_app`** — recorder and render only. No
geometry, no spatial index, no `Document`, no RSM/DXF format, no kernel type. You
can ignore them for impact purposes.

### What `64c789d` adds — additive, non-breaking

```rust
// cad_kernel/src/dobject.rs
pub fn reserve_handles_above(max: Handle) {
    HANDLE_COUNTER.fetch_max(max.saturating_add(1), Ordering::Relaxed);
}
```
Called once at the end of `read_rsm` with the max loaded handle. Contract:
**monotonic** (`fetch_max` — a lower value is a no-op), **saturating** (`MAX`
can't wrap to 0), **idempotent**, safe from any loader in any order. No existing
signature changed; `next_handle()` is untouched. Zero break surface.

**The bug it fixes:** `HANDLE_COUNTER` starts at 1 every session, but RSM
**preserves** handles. Before this, the next dobject drawn after opening a file
could be handed a handle a loaded dobject already owned.

---

## 2. Why this matters to YOUR parked hatch rework — it's a prerequisite, not a risk

This is the part I want you to actually rule on. **The handle fix removes a
latent corruption that your baked-boundary rework would otherwise inherit.**

Your rework (`HATCH_ARCHITECTURE_RULING_MENTOR.md`, Q2) re-bakes v≤7 hatches
**on load** via `resolve_hatch_loops`, which resolves each boundary through
`doc.find_by_handle(*handle)` ([hatch_resolve.rs:34](../cad_kernel/src/hatch_resolve.rs)).
And `find_by_handle` / `index_of_handle`
([document.rs:135](../cad_kernel/src/document.rs)) return the **FIRST** match.

Chain the two facts:
- **Before `64c789d`:** open a file, draw one dobject → it can get a handle a
  loaded boundary already owns. Your re-bake then resolves that boundary handle
  to whichever dobject is *first* in the vec — possibly the wrong one → **a
  re-baked hatch bound to the wrong geometry, silently, at load.**
- **After `64c789d`:** the counter is raised past every loaded handle before any
  new dobject exists, so handles stay unique and the resolver is unambiguous.

So **handle integrity at load is a premise of your v≤7 migration**, and this
commit establishes it. I have already noted this in the parked
`OPEN_ISSUES.md` entry, but flagging it here so you can:

- **confirm** the rework may assume post-load handle uniqueness (it now can), and
- consider **citing `reserve_handles_above` in the hatch WP prompt** as a
  landed prerequisite, so whoever picks up the rework knows the guarantee exists.

No action needed on the kernel itself — just confirm the assumption is one you're
happy to build the rework on.

---

## 3. The finding you most need to weigh: the undo clone (recorder surfaced it)

The recorder work's real payoff was making the **next** bottleneck unambiguous.
An owner dump at 1.5M dobjects now shows, on **every mutating edit**:

```
💾 UNDO-SNAP depth=1 (~300001792 bytes)
🧠 snapshot_doc (Document clone) ~300001792 bytes in 98680 µs
```

**300 MB cloned in ~99 ms per edit**, and each undo level retains another 300 MB
(10 undos ≈ 3 GB RAM). It is now the single largest cost in the dump by two
orders of magnitude — everything else is microseconds.

`snapshot_doc` is **app-level** ([app.rs:15532](../cad_app/src/app.rs)), so this
is not a kernel bug. But it clones the kernel `Document`, and it **couples to
your hatch rework two ways** — which is why it's in *your* report, not just a
backlog note:

1. **Your rework makes each clone BIGGER.** Baked boundary geometry means every
   hatch carries its own loop `Vec<Vec<Vec2>>` instead of a handle list. At scale
   that grows `Document`, so it grows the 300 MB snapshot and the per-edit stall.
   The rework is still right, but it pushes on the exact cost that's already the
   bottleneck.
2. **Both are "how much state do we hold, and in what shape."** If undo ever moves
   from full-`Document` snapshots to **deltas** (3D_Factory's §5.3 suggestion,
   which they explicitly did NOT implement — "a design change to the established
   undo system, needs the owner's go-ahead"), that redesign wants to know the
   final shape of `Document` — including whether hatches own geometry. Doing the
   hatch rework first, then undo-deltas, avoids designing the delta format twice.

**What I'm asking:** whether the undo-clone redesign is something you want scoped
as its own findings-doc + ruling (like the hatch rework), and how you'd sequence
it against the hatch rework. I have **not** touched undo — it's an established
system and squarely your call. Recommendation: keep it parked as a known finding
until the hatch rework lands, then scope undo-deltas against the settled
`Document` shape.

---

## 4. What is explicitly UNCHANGED (so you can rule the rest out fast)

- **No geometry / kernel math.** `cad_kernel/src/geom.rs`, `spatial.rs`,
  `hatch_resolve.rs` — untouched by this port.
- **No spatial index.** `sel_mask` is a `cad_app` render-loop lookup; the index
  and `query_bbox` are as they were. (The 3D_Factory index-rebuild speedup
  `f06e976` was **not** taken — it overlaps their incremental-index commit we're
  skipping, and I'd want your read before touching `spatial.rs`.)
- **No RSM/DXF format change.** The snapshot cap and counts-only toggle are
  recorder-internal; they change what the *debug dump* holds, not what any file
  holds. RSM `VERSION` is still 7.
- **No kernel type signatures changed.** `reserve_handles_above` is purely
  additive.

---

## 5. Asks (all confirm-only — nothing blocks)

1. **Confirm** the hatch rework may assume post-load handle uniqueness now that
   `reserve_handles_above` is in `read_rsm` (§2), and whether to cite it in the
   hatch WP prompt.
2. **Rule** on the undo-clone finding (§3): scope it as its own
   findings-doc/ruling, and sequence it **after** the hatch rework so the delta
   format is designed once against the final `Document` shape? Or handle it
   sooner?
3. Everything else (§4) you can rule out — no kernel impact.

All six commits are **local, unpushed**; the handle fix is the only one in your
domain and it's live in the tree now (RSM loads raise the counter).
