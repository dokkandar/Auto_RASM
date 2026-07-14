# Mentor Evaluation — Farzad's Bugs & Performance Reports

**Reviewer:** Kernel / command-engine / architecture mentor
**Date:** 2026-07-14
**Inputs:** `farzad/RUST-AutoRASM_Bugs_Report.md`,
`farzad/RUST-AutoRASM_Performance_Report.md` (both 2026-07-14, authored against a
separate checkout at `/home/farzad/workspace/Rust/RUST-AutoRASM`).
**Mode:** REVIEW ONLY. I spot-verified the load-bearing / surprising claims
against the live `D:\` tree rather than trusting them; results below.

---

## 0. Bottom line

Both reports are **good and largely complementary to my kernel review** — they
cover the two areas I explicitly did *not* scope (save/load + DXF, and
undo-coverage breadth) plus a render-caching performance lens. Overlap with my
findings is small, and where it overlaps it **confirms** me (increasing
confidence), except one perf claim that is **wrong against the current tree**.

**Answer to "which of my findings are solved vs remain":** both audits are
same-day snapshots of the *same* repo, so farzad's reports do not show any of my
findings as *fixed* — none of my P0 items (C1/C2 command hijack, P1 mirror bulge,
P2 snap OOB, A1/A2 async epoch, G3 clamp panic, GP4 GPU crash) appear resolved
anywhere. Where we touch the same code, farzad **independently confirms** the
problem. So: **nothing solved; everything remains** — but now several items have
two-reviewer confirmation.

**Accuracy calibration (from my spot-checks):**
- cad_io / cad_kernel claims — **accurate, line numbers match** the live tree.
- app.rs claims — **substantively accurate, but line numbers are stale** (their
  34k-line app.rs diverged from ours; re-anchor by symbol, not line).
- **One real error:** Performance #5 (snap PER/TAN 20× "inflates INT for all snap
  kinds") — **does not hold** against the current tree (see §3).

---

## 1. Verification log (what I actually checked)

| Farzad claim | Their loc | Verdict | Evidence in live tree |
|---|---|---|---|
| `self.status_msg` doesn't exist (Bugs §4/§7) | app.rs | **CONFIRMED** | 0 matches for `status_msg` in `cad_app/src`. |
| Unconditional `request_repaint()` (Perf #2) | app.rs:24866 | **CONFIRMED (wrong line)** | Real site is `app.rs:25003`, top of `update()`, comment "ensure continuous repaint, never frozen". 24866 is a colour literal. |
| Drawing tools call `add_dobject` w/o `snapshot_doc` (Bugs §2) | app.rs:20057-20259 | **CONFIRMED (pattern)** | `line_close_chain` @20062 and `spline_close` @20086 call `add_dobject(...)` with no snapshot. |
| DXF reader has no TEXT handler (Bugs §1) | dxf.rs | **CONFIRMED** | Entity match has ARC/ELLIPSE/LWPOLYLINE/INSERT arms (dxf.rs:383-474); no TEXT/SPLINE/HATCH/DIMENSION arm. |
| DXF writer drops Spline/Hatch, Dim text-only (Bugs §1) | dxf.rs:704/708/745 | **CONFIRMED (lines match)** | `Geom::Hatch(_) => {}` @704, `Geom::Spline(_) => {}` @708, Dimension writes `common(s,"TEXT")` @752. |
| Snap PER/TAN 20× used for ALL kinds → inflates INT (Perf #5) | snap.rs:231-240 | **NOT CONFIRMED / stale** | The 20× is computed *inside* the per-kind loop (`snap.rs:227-240`); only `requires_from()` kinds (PER/TAN) get it. INT (`k==Int`, @243) is not a `requires_from` kind, so it already uses 1× `world_radius`. The code already does farzad's own recommended fix. |

Takeaway: trust farzad's **cad_io/cad_kernel** items directly; treat **app.rs**
items as real-but-re-anchor; **discard Perf #5** for the current tree (and note
it means AGENTS Rule 16 is actually *satisfied* here — see §5).

---

## 2. Overlap with my kernel review (mutual confirmation)

Small but useful overlap — these are corroborated by both of us:

| Topic | My finding | Farzad | Note |
|---|---|---|---|
| `gpu_dirty` only used to clear the hatch cache | GP1 (selection nukes hatch cache) | Perf #2 ("`gpu_dirty` exists but only clears hatch cache — gate the whole loop on it") | Same flag, compatible fixes. **Careful:** farzad wants to *widen* `gpu_dirty` to gate all rendering; I want to *split* selection-dirty from hatch-geometry-dirty. Do both coherently or they fight. |
| GPU rebuilds all geometry every frame | GPU review noted it as a *correctness positive* (no stale geometry) | Perf #1 (P0 — the core perf problem) | **Same fact, opposite lens — this is the key synthesis point (see §4).** |
| AGENTS Rule 10 / error surfacing | "Rule 10 violated in spots" | "`status_msg` doesn't exist" | Farzad is **sharper** — the field literally doesn't exist. Upgrade my reconciliation. |
| AGENTS.md describes a *different* architecture | "stale, describes a defunct plugin/`wgpu_state.rs` arch" | Perf report identifies it: **`auto_rasm`** (wgpu, per-layer cache, ~8.4k-line app.rs) | Farzad **identifies** the reference arch AGENTS.md was written for. Big clarification (see §5). |
| Spatial index edge behaviour | P2 (stale-grid OOB panic at snap) | Perf #11 (view-independent entities always appended) | Same file (`spatial.rs`), different issues — adjacent, both valid. |
| Fillet/chamfer degeneracy | G-class robustness (scale/degenerate) | Bugs §4 (chamfer d1=d2=0 zero-length bridge; chamfer_lines missing collinear check) | Complementary specifics; farzad's are concrete feature bugs, mine are numerical-robustness. |

**Net:** no contradictions between our reports except Rule 16 (farzad Perf #5
wrong, my "not contradicted" correct). Everything else is confirm-or-complement.

---

## 3. What farzad covers that I did NOT (their unique value — important)

These are **genuine gaps in my review** that farzad fills. This is the main
reason the two reports are worth reading together:

1. **Save/Load + DXF (Bugs §1)** — I explicitly deferred cad_io. Farzad's is the
   authoritative coverage here and it's **accurate**: DXF text/spline/hatch/
   dimension round-trip is broken (P0 data loss); RSM drops
   `WallStyle.insulation` / `Block.params` / `Block.cut_edges`; no RSM checksum;
   DXF misses truecolor/lineweight/ltscale. **These are real and high-value.**
2. **Undo-coverage breadth (Bugs §2)** — I reviewed undo *consistency* in the
   command engine (snapshot double/none), farzad reviewed *coverage*: drawing
   tools, layer ops, and "parametric solve clears redo history" are all valid and
   more comprehensive than my pass on this axis. Confirmed the drawing-tool gap.
3. **Selection-by-fill-interior (Bugs §5)** — clicking anywhere inside a
   circle/ellipse/rect selects it (interior `distance_to_point` returns 0). I did
   not flag this; it's a real UX/correctness issue and farzad notes `auto_rasm`
   already fixed it (outline-only distance).
4. **Render-caching performance lens (Perf #1,#3,#6-#10)** — my GPU review was
   about *parity/correctness*, not the caching/perf gap. Farzad's is the perf
   audit: no instance caching, CPU `paint_line_corner_fills` iterating all N
   shapes, pick-mode O(N) scan, per-object colour resolution in the hot loop,
   redundant bbox re-check, per-layer caching. All plausible and well-scoped.
5. **Trim/extend feature gaps (Bugs §3)** — "EllipseArc/Circle/Ellipse extend not
   supported", "Spline/Hatch silently fail as cutters". These are *feature-gap*
   siblings to my *robustness* findings in the same files (trim.rs/intersect.rs).

---

## 4. What I cover that farzad did NOT (complementary the other way)

So the owner sees the full union, my review adds:
- **Command-state leaks / hijack** — C1/C2 (`supersede` drops `block_def_state` /
  `insert_state` → mid-command click hijack). Not in farzad.
- **Async epoch correctness** — A1/A2 (stale/superseded worker `Success`
  materialized after Esc/state-change) + A3/A4/A8/A9. Farzad's undo §2.6 (hatch
  preview snapshot interleaving) is adjacent but not the worker-epoch bug.
- **Kernel numerical robustness at scale** — G1 (Newton residual absolute `1e-6`
  fails ellipse ∩ at large coords), G2 (circle-circle tangent EPS), G3 (clamp
  **panic** on tiny-sweep split), G4 (fillet tolerances), G5-G9. Farzad's kernel
  items are feature-completeness; mine are precision/panic. **Different lens on
  the same modules — read both.**
- **Mirror/scale winding** — P1 (polyline bulge sign), P4 (ellipse-arc handedness),
  P5 (negative/zero scale). Not in farzad.
- **GPU parity specifics** — GP2 (lineweight on circle/arc/ellipse), GP3 (wide
  corner fills), GP4 (**no CPU fallback → crash** on GLES/GL<3.3), GP5 (hatch-hole
  over-draw). Farzad's GPU section is perf, not parity.

---

## 5. AGENTS.md — farzad sharpens my reconciliation

Farzad's perf report **identifies the architecture AGENTS.md actually describes**:
`auto_rasm` (wgpu backend, `wgpu_state.rs`, per-layer instance cache, ~8.4k-line
app.rs). RUST-AutoRASM is glow/OpenGL, single `gpu.rs`, rebuild-every-frame. So:

- My verdict "AGENTS.md rules 5/14/15/17/18/19 are stale" is right, and the
  **reason** is now clear: they are `auto_rasm`'s *implemented optimizations*, not
  RUST-AutoRASM's. Farzad's whole perf report is effectively "port these
  `auto_rasm` wins into RUST-AutoRASM."
- **Rule 10** — upgrade from "violated in spots" to **"references a field
  (`self.status_msg`) that does not exist."** Either add the field or rewrite the
  rule to point at `history`/`set_prompt`.
- **Rule 16** — farzad Perf #5 tried to flag this as violated; I verified the code
  already does per-kind 1×/20× queries, so **Rule 16 holds**. Keep my verdict.
- **Rule 4** — farzad's note matches mine: the RSM *writer* is single-format (v7);
  the *reader* has `ver >= N` branches for shipped v1–v6, which is legitimate
  back-compat, not the "version branching" the rule warns against. Rule should say
  reader-side compat for *shipped* formats is allowed.

---

## 6. Critique — issues with farzad's reports (for the coding agent)

1. **Line numbers are from a different checkout.** cad_io/cad_kernel lines match;
   **app.rs lines do not** (their app.rs is a diverged 34,657-line copy). The
   coding agent must **re-anchor every app.rs item by symbol/function name**, not
   line, before acting.
2. **Perf #5 is wrong for the current tree.** The snap engine already runs
   per-kind queries (1× for END/MID/CEN/INT, 20× only for PER/TAN) — the exact fix
   farzad prescribes. Do **not** "fix" it; verify and close it. (INT is not a
   `requires_from` kind, so it is never inflated.)
3. **The `auto_rasm` "already fixed" framing needs a caveat.** Porting
   `auto_rasm`'s per-layer instance caching (Perf #1/#10) is a real perf win **but
   caching is exactly what reintroduces stale-render bugs** — my GPU review shows
   the *one* cache that exists today (hatch) is already a correctness liability
   when its invalidation is wrong (GP1 over-invalidates; GP9 under-invalidates on
   `index_dirty`-only edits). **Any caching added for perf MUST land with rigorous
   dirty-tracking**, or it trades a perf problem for a correctness problem. This is
   the single most important cross-report warning (see §4/§7 of my
   `KERNEL_REVIEW_FINDINGS.md`, Theme 4).
4. **A few "silent data loss" items are actually explicit errors** — farzad's own
   §6 table concedes spline trim returns "knot insertion pending" (not silent).
   Minor framing; the table is honest about it.
5. **No repro steps** — farzad's items are located and explained but lack the
   concrete input→wrong-output repro I ask for. Not a defect, just a difference in
   format; the claims I checked were sound regardless.

**Advantages (credit where due):** clear severity + effort estimates; accurate
cad_io/kernel anchoring; a balanced "Already Done Right" section (matches my
"what's solid"); the `auto_rasm` cross-reference gives the coding agent concrete
reference implementations; and the two areas farzad owns (save/load, undo
coverage) are precisely my blind spots. **Together our reports approach full
coverage.**

---

## 7. Combined priority picture (my review + farzad's, deduped)

**P0 — crashes / data loss / hijack (do first):**
- Command hijack — C1/C2 (mine).
- Async applies stale result — A1/A2 (mine).
- DXF round-trip data loss (text/spline/hatch/dimension) — Bugs §1 (farzad).
- Drawing tools have no undo — Bugs §2 (farzad).
- GPU crash, no CPU fallback — GP4 (mine).
- Panics: snap OOB P2, arc-split clamp G3 (mine).
- Silent geometry corruption: polyline mirror bulge P1 (mine).

**P1 — robustness + perf:**
- Kernel relative-tolerance sweep — G1/G2/G4/G8 (mine, Theme 1).
- Instance caching + gate rendering on dirty — Perf #1/#2 (farzad) **paired with**
  correct invalidation (mine GP1/GP9). Do together.
- Layer-op undo, parametric-solve redo-clear — Bugs §2 (farzad).
- Chamfer walls / EllipseArc extend / spline-hatch cutters — Bugs §3/§4 (farzad).
- Scale zero/negative guard P5 (mine).
- Selection-by-fill-interior — Bugs §5 (farzad).

**P2 — the rest:** my GP2/3/5/7, A4-A9, G5-G9, P4/P6/P7, C3; farzad's Perf
#3/#6-#11, RSM field persistence, checksum, DXF property gaps.

**Docs to update (both reviewers agree):** rewrite AGENTS.md against the
single-binary glow tree; fix Rule 10 (`status_msg`), clarify Rule 4 (reader
back-compat allowed), reframe Rule 2 as a CPU↔GPU parity contract; correct
SOURCE_MANIFEST.md (transforms live in `geom.rs`, array is rectangular-only in
`app.rs`).

---

*Handoff note: this evaluation changed no code and staged nothing. The only
current-tree correction farzad needs is Perf #5 (already fixed) and app.rs
re-anchoring. Everything else in both reports is actionable — and the caching
caveat in §6.3 must be honored when the perf work starts.*
