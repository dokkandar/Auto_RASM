# IMPLEMENTATION PATH — RUST-AutoRASM (mentor roadmap)

**Owner of this file:** kernel mentor. **Written:** 2026-07-18.
**Purpose:** ONE forward-looking, ordered path for the work we actually intend to
implement — distilled from the three status reports in `reports/` and the full
coverage matrix in `EXECUTION_QUEUE.md`. This is the *route*; `EXECUTION_QUEUE.md`
is the *inventory*. Visual companion: `reports/IMPLEMENTATION_PATH.html`.

> **How to read this:** each phase is a stop on the road. Phases are gated — a
> gate (◆) must be cleared before the phase behind it starts. Every step names the
> WP prompt that drives it (ready = file exists; *to write* = mentor writes it
> just-in-time, re-anchored to current code). Nothing here is implemented by the
> mentor; each step is handed to the coding-agent session.

---

## ◆ GATE 0 — Branch baseline (decide before anything downstream)

**Real git state (verified 2026-07-18), NOT what `BACKLOG_MAP.html` says:**
branch `windows-ui-session-2026-06-20` is **5 commits ahead of `origin`**, unpushed:

| commit | what | owner status |
|---|---|---|
| `1c100b3` | nearest_param best-of-4 + one Newton (perf-regression fix) | "works" |
| `311d822` | squared-form parallel/collinear test (FIX 4) | ships with 1c100b3 |
| `b914ceb` | recorder logs mouse-wheel ZOOM steps | verified in dump |
| `1c6f328` | adaptive fit-to-drawing zoom floor | "seems it is solved" |
| `048ca43` | session handoff doc | n/a |

origin tip = `cbad96a` (B16b arc-join). dokkandar = untouched (fetch-only).

**The decision (yours):**
- **PUSH** — mentor recommendation. All four code commits are correctness/perf/tooling
  wins the owner already runtime-verified; none is a regression. A pushed baseline is a
  *precondition* for Phase 3 (H0's first commit reverts already-pushed history — you
  don't want to revert on top of an unpushed pile).
- **ROLL BACK** — only if the "way slow" episode still isn't trusted. It isn't: the
  regression was fixed (`1c100b3`) and confirmed. No reason to roll back.
- **HOLD** — leave local, do a non-hatch phase first. Legal, but Phase 3 stays blocked.

**→ Until this is resolved, Phases 1–2 can proceed on the local tip; Phase 3 cannot.**

---

## PHASE 1 — Measure the real cost (cheap, highest value-per-effort)

**Why first:** `PERF_PROJECTION_1p5M.html` proves the recorder times only the 300 MB
undo clone — **~7%** of a 1.5M-dobject edit stall. The other **~85% (~1,100 ms)** is
real and *unmeasured*. You cannot optimize what you have not timed, and the entire perf
cluster (Phase 4) is a guess until this lands.

- **P1.1 · WP_PERF_INSTRUMENT** *(to write)* — add stopwatches to the post-edit path:
  index rebuild, GPU/render rebuild, apply-to-N. Emit as recorder events
  (reuse the `CmdRun elapsed_us` pattern already in `dbg_recorder.rs`). No geometry
  touched; pure instrumentation. **Deliverable:** one 1.5M dump that itemizes the
  ~1,100 ms so Phase 4 is evidence-driven, not hopeful.

**Exit:** we know where the 1.1 s goes. That single fact reprioritizes Phase 4.

---

## PHASE 2 — The one real user-visible bug (small, isolated)

- **P2.1 · B21 Polar array · WP_POLAR_ARRAY** *(to write)* — picking "Polar" currently
  runs the **rectangular** generator, so no ring is produced (P3 / OPEN_ISSUES stub).
  Self-contained construction fix; does not touch the fenced-off hatch surface.

**Exit:** array command does what its label says. Clean win, independent of everything else.

> Phases 1 and 2 are deliberately *before* the big rework: both are cheap, neither
> collides with H0's fence, and both can run on the local tip even if Gate 0 stays HOLD.

---

## ◆ GATE 1 — Commit to H0 (the hatch rework) — needs Gate 0 = PUSH

H0 is fully specified and prompt-ready (`WP_HATCH_BAKED_PROMPT.md`), ruled in
`HATCH_ARCHITECTURE_RULING_MENTOR.md`. It is the **only large piece left** and it is
**owner-gated** because it *changes hatch behaviour* (moving/deleting a boundary no
longer moves/erases the fill) and spans three crates. Clearing this gate = you accept
that behaviour change.

---

## PHASE 3 — H0: Hatch owns its boundary (baked, non-associative)  ⟵ multi-step

**This is the multi-step task. See `reports/IMPLEMENTATION_PATH.html` for the picture.**

Root cause of all four owner hatch symptoms + H2 pickability + the DXF impedance
mismatch. Unblocks a chain of currently-fenced work (B7, B8, B13b, B19b, B25, B30, D2b).

Two commits, in order — **unsliceable within each**:

- **P3.1 · Commit 1 — revert the associative stopgap.**
  Forward `git revert eb4e36c d084fce` (these are ON ORIGIN — a revert, not a local
  drop) + delete the transform helper. Returns hatch to a clean pre-baked base.
  *Prerequisite:* Gate 0 = PUSH (so origin actually contains `eb4e36c`/`d084fce` and
  the revert lands cleanly).

- **P3.2 · Commit 2 — bake the boundary (kernel + cad_io + cad_app, together).**
  `Geom::Hatch` gains its own geometry (`loops: Vec<Vec<Vec2>>`), `boundary_handles`
  → `source_handles` (provenance only, non-associative). RSM bumps to **v8**;
  v≤7 files **re-bake on load** (relies on landed prerequisite `64c789d`
  `reserve_handles_above`). **§A1 pick trap** (from the ruling): edge-vs-fill precedence
  is *structural* — compute edge distance and **skip Hatch in tier-1 pick**, never a
  fill-distance compare. One commit; kernel/io/app cannot be split.
  **Land LOCAL first** for owner runtime verification before push.

**Exit:** the four symptoms gone, hatch pickable, DXF hatch *reader* + hatch-as-cutter
unblocked. The fence around B7/B8/B13b/B19b/B25/B30/D2b lifts.

---

## PHASE 4 — Performance, driven by Phase 1 evidence

Order set by what P1.1 reveals. Mentor's expected priority (revise on the data):

- **P4.1 · U1 — undo → delta** *(findings-doc + ruling first, then WP)* — the measured
  300 MB / ~90 ms clone and the ~1.5 GB undo-stack OOM risk. **Must come after H0**
  (baked loops change the `Document` shape the delta format encodes); must preserve the
  farzad §2 invariants (`rollback_doc`, `underlay_sig` ABA/I-3). Biggest single win —
  and it's a *safety* win, not just speed.
- **P4.2 · FP2 — incremental index** *(mentor review FIRST, do NOT port under "render
  perf")* — rebuild only what an edit touched. This is the prime suspect for the
  ~1,100 ms; Phase 1 confirms or refutes before we spend effort.
- **P4.3 · B25 instance/block caching · B27 snap cache · B28 color/idle** *(to write)* —
  the written perf cluster. Highest-risk is B25 (stale-render bugs). Do **only** the
  ones Phase 1 shows actually bite.

**Guardrail:** 1.5M dobjects is an extreme stress case. At normal scale (thousands) the
clone is already sub-millisecond. This phase only earns its keep if 1M+ drawings are a
real target — otherwise stop after Phase 3.

---

## PHASE 5 — Interop completeness (on-demand, not a forced march)

Do this cluster **only if trading files with AutoCAD is a recurring workflow.**

- **P5.1 · D3 — DXF DIMENSION geometry · WP_DXF_DIM** *(to write)* — today dimensions
  export as a text label only; the geometry is lost.
- **P5.2 · B7 — DXF properties + RSM hardening** *(to write)* — truecolor, lineweight,
  ltscale; visible-vs-frozen; RSM checksum. *(Fenced behind H0.)*
- **P5.3 · B8 — RSM field persistence** *(to write)* — wall insulation, block params,
  cut-edges not yet written to file. *(Fenced behind H0.)*

---

## PHASE 6 — Polish & close-out (low severity)

- **P6.1 · B9/B10 — user-facing error channel** *(to write)* — surface failures instead
  of swallowing them (foundation, then apply).
- **P6.2 · B31 — docs reconciliation** *(to write)* — rewrite the stale AGENTS.md,
  SOURCE_MANIFEST, KERNEL_EDITS housekeeping.
- **P6.3 · D2b — hatch-helper de-duplication** *(fenced behind H0)* — fold ~37
  duplicated app-side tessellation sites onto the kernel versions. DRY, not correctness.

---

## Four honest finish lines (from `BACKLOG_MAP.html`)

Pick one; the rest becomes on-demand, not a queue we grind.

| Finish line | Stops after | Choose if |
|---|---|---|
| **Stable** *(mentor default)* | Gate 0 + Phases 1–2 | app must be trustworthy; hatch UX doesn't bother you |
| **Interop-complete** | + Phase 5 | AutoCAD round-trip is a real, recurring workflow |
| **Fast** | + Phase 4 (Phase 1 gated) | large drawings actually feel slow on your hardware |
| **Complete** | + Phase 3 (H0) and all above | this is the product's long-term home and hatch UX bugs you |

**Mentor read:** you've already crossed the stability line that matters. If the hatch
behaviour is your day-to-day irritation, **H0 (Phase 3) is the one worth doing next** —
and it unlocks the most downstream work. Otherwise, do Phases 1–2 and let real use tell
us whether "Interop" or "Fast" earns its keep.

---

## Dependency summary (what blocks what)

```
GATE 0 (push) ──┬─→ Phase 1 (measure)   ─→ informs Phase 4
                ├─→ Phase 2 (polar)      [independent]
                └─→ GATE 1 ─→ Phase 3 (H0) ─→ unblocks: B7 B8 B13b B19b B25 B30 D2b
                                              └─→ Phase 4 (U1 needs H0 first)
                                              └─→ Phase 5 (B7/B8 fenced behind H0)
```

Detail per WP: `EXECUTION_QUEUE.md` (coverage matrix) + `CODING_INSTRUCTION_PATH.md`.
Rulings: `HATCH_ARCHITECTURE_RULING_MENTOR.md`, `FACTORY_PORT_KERNEL_IMPACT_RULING_MENTOR.md`.
