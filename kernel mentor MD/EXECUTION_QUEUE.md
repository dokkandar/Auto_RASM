# EXECUTION QUEUE — farzad reports + kernel-mentor findings

**Owner of this file:** the kernel mentor. Updated every round. This is the
**completeness guarantee** — every item in `farzad/RUST-AutoRASM_Bugs_Report.md`,
`farzad/RUST-AutoRASM_Performance_Report.md`, and `KERNEL_REVIEW_FINDINGS.md` is
mapped to a batch below with a status. Detail for each WP lives in
`CODING_INSTRUCTION_PATH.md`; this file is the ordered runlist + coverage matrix.

Status keys: ✅ done · ▶ next · ⏳ queued · 🔎 verify-and-close (already fine).
Batches run one at a time: hand off → build/test → owner runtime check → mentor
review → next. Prompts are written **just-in-time** (re-anchored to current code
+ informed by the prior review), except where a file already exists.

---

## ⏳ Pending decisions (owner input needed)

These are OPEN and awaiting your call — tracked here so nothing stalls silently.
Resolved ones move to a struck line with the outcome.

- ~~**D1 — Next batch.**~~ **RESOLVED → (a) drawing-tool undo.** B11 handed off
  (`WP_DRAW_UNDO_PROMPT.md`), awaiting the coding agent. Async-epoch (b) + resume-DXF
  (c) remain queued for after.
- ~~**D2 — Push the milestone?**~~ **RESOLVED → pushed** to `origin` through
  `2151808` (incl. the `kernel mentor MD/` review trail + PROJECT_REVIEW). dokkandar
  untouched (`dd9e74e`). B11 (`685badb`) is a NEW unpushed commit on top.
- **D3 — DXF cluster resume timing.** B4 (BlockRef) is scoped + inverse-verified,
  prompt ready, `dxf.rs` clean — implement whenever; its INSERT **runtime**
  verification was deferred ("check later"). B5 (HATCH) follows.
- **D4 — GP4 owner confirm.** Switch to GPU mode (the badge) on your GL-3.3 machine
  and confirm it still renders (the fallible-init refactor's happy path). Separately:
  schedule the deferred **GLES shader variant** (makes GPU actually run on GLES/
  GL<3.3) or leave GLES users on the working CPU fallback? *Mentor rec: leave for now.*
- **D5 — `FlyAct::Method` supersede.** Low-priority verify: does a menu **method
  flyout** (e.g. Circle ▸ 3P) while a tool is active need the same supersede fix as
  B2's `FlyAct::Run`/`Insert`? Flagged during B2 review; not yet checked.

---

## Completed

| Batch | Covers | Commit |
|---|---|---|
| ✅ B0 dokkandar merge | 3 dokkandar changes + §5/WP6.1 kernel fix + WP6.2 mirror (P1,P4) + WP6.5 hatch highlight | pushed `4be6ed8` |
| ✅ B0b cleanup | panic hook removed, `kernel mentor MD/` tracked, .gitignore | pushed `728fca2` |
| ✅ B1 DXF TEXT reader | WP1.8 slice-1 (farzad §1 text round-trip) | local `8a66c15` |
| ✅ B1b WP6.1 test fix | stale cad_io fixture + workspace sweep (green) | local `66e5bee` |
| ✅ B2 command-hijack | WP0.1 anti-drift test + C1 + C2 + menu-bypass #010 (mentor-verified) | local `7b041fe` |

---

## Runlist (in order)

| # | Batch | WPs / findings covered | Prompt |
|---|---|---|---|
| ✅ **B2** | Command-hijack | WP0.1 + C1 + C2 + menu-bypass #010 | done `7b041fe` |
| ✅ **B3** | DXF SPLINE round-trip | WP1.8-2 (farzad §1 spline) | done `93edc2b` |
| ✅ **B4** | DXF BlockRef INSERT-preserve | WP1.8-4 — BLOCKS section + BlockRef→INSERT (inverse mentor-verified); owner-confirmed AutoRASM⇄AutoRASM block identity | `ec5a260` |
| — | **DXF interop findings** (owner AutoCAD testing) | 3 issues root-caused + mentor-ruled | `DXF_INTEROP_RULING_MENTOR.md` |
| ✅ **D1** | AutoCAD-openable DXF | interop #1 — **owner-confirmed: files OPEN in AutoCAD** (3 passes: tables/handles/`100`/`330` → OBJECTS+`390` plot-style → synthesize layer "0"). Finding: app default layer is "LAYER B" not "0". | local `ff956da`→`b83f124`→`a145bea` — **unpushed** |
| ⏳ D3(dim) | Real `DIMENSION`+`DIMSTYLE` | interop #2b — current arm is TEXT-only (all geom lost, report's "LINE+TEXT" corrected) | approved; deferred |
| ⏳ A1 | Block-define + hidden dobjects | interop #2A (cad_app) — RESHAPED: first find WHY the hatch was hidden | product ruling pending |
| ⏳ A2 | Nested-insert repro | interop #3 (cad_app) — INCONCLUSIVE; repro before any WP | on hold |
| ✅ **B14** | Kill the two panics | P2 (snap OOB) + G3 (arc-split clamp) | done `d93de48` |
| ✅ **B23→GP4** | GPU crash fallback | GP4 (fallible init + CPU auto-revert; GLES shader variant deferred) | done `fe9f6d9` |
| ✅ **D2(hatch)** | Write DXF `HATCH` (was B5) | interop #2B / farzad §1 — SOLID + polyline loops; **kernel resolver shared** (cad_app delegates → render/DXF unified, mentor-verified); write-only; owner-confirmed in AutoCAD | local `5839654` — **unpushed** |
| ⏳ D2b | Consolidate hatch loop-helpers | `TODO(consolidate)` (app.rs:6268) — app still duplicates `tessellate_circle/ellipse_loop`, `closed_dobject_polygon`, `*_is_effectively_closed`, `append_arc_world_samples` (~37 sites) vs kernel; fold onto kernel versions. DRY cleanup, not a correctness risk (verbatim lifts). | tracked; low priority |
| ⏳ B6 | DXF DIMENSION entity | WP1.8-5 (farzad §1 dim geometry) | to write |
| ⏳ B7 | DXF props + RSM hardening | WP4.4 (farzad §1: truecolor 420 / lineweight 370 / ltscale 48; visible-vs-frozen; RSM checksum; xref bounds) | to write |
| ⏳ B8 | RSM field persistence | WP2.9 (farzad §1: insulation / block params / cut_edges) | to write |
| ⏳ B9 | Error channel | WP0.4 (farzad §4/§7 `status_msg` missing) — foundation | to write |
| ⏳ B10 | Never silently swallow | WP2.7 (P6 hatch parser defaults + A3 worker-panic message + surface failures) | to write |
| ✅ **B11** | Drawing-tool undo | WP1.9 (farzad §2) — per-command undo; LINE+WALL chain-start; hatch/insert/circle-flow left plain (mentor-verified, no double-snapshot) | local `685badb` |
| ✅ **B12** | Undo coverage | WP2.2 (farzad §2): layer-op undo + parametric redo-clear (FIX C conditional snapshot, mentor-verified) done; offset internal-undo was ALREADY correct on live path (`committed_active`→`do_undo`) — farzad's 4864 site is shadowed/polyline-only | local `3934f92` |
| ✅ **B13** | Undo robustness | farzad §2: `rollback_doc()` helper on 15/15 sites + `do_undo`/`do_redo` `underlay_sig` sentinel (Arc-ptr ABA fix, mentor-verified) | local `ad6732d` |
| ⏳ B13b | Hatch-preview snapshot interleave | farzad §2 (LOW): `hatch_preview_snap` vs a mid-preview `snapshot_doc` ordering — split out of B13 (needs hatch-lifecycle care) | to write |
| ⏸ **H0** | **Hatch owns its boundary (baked, non-associative)** | **PARKED (owner deferred 2026-07-18 — purely hatch/fill, do later). Approved + heads-up given; prompt ready (`WP_HATCH_BAKED_PROMPT.md`, anchors refreshed). Commit 1 = forward `git revert eb4e36c d084fce` (on origin, NOT a local drop); commit 2 = kernel+cad_io+cad_app one commit + RSM v8.** Root cause of all 4 owner symptoms + H2 pickability + the DXF impedance mismatch. Ruled in `HATCH_ARCHITECTURE_RULING_MENTOR.md` (Q1–Q4 + 2026-07-17 addendum: edge-vs-fill precedence is **structural**, not a distance compare; housekeeping fence). Commit 1 = revert `d084fce`+`eb4e36c` helper; commit 2 = kernel+cad_io+cad_app together (unsliceable) + RSM **v8**. **Fences off B7/B8/B13b/B19b/B25/B30/D2b while parked.** | **`WP_HATCH_BAKED_PROMPT.md`** — ready |
| ⏸ H1/H2 | Hatch transform widening / pickability | H1 (`d084fce`) **superseded → reverted by H0 commit 1**. H2 (pickability) **folded into H0**. | closed by H0 |
| ✅ **B15** | Kernel tolerance sweep | WP0.2 `scaled_tol` + G1 (Newton residual char²-parameterized) + G2 circle-circle + G4 fillet. Mentor-verified: ellipse∩ellipse correctly LEFT at fixed 1e-6 (dimensionless implicit — char² would admit false roots; sharp agent call). 199 tests green. | pushed `8e3120a` |
| ✅ **B16** | Kernel numerical robustness | WP4.1 minus G6. FIX 1 snap char² + FIX 2 G7 dedup/seeds + FIX 3 G5 arc-chord + FIX 5 G9 multi-seed approved on `bdd2319`; **FIX 4a/4b G8 corrected on `7d95e00`** — `scaled_tol`'s `.max(1.0)` floor regressed short segs/small triangles; replaced with bare `PARALLEL_SIN_EPS(1e-9)·len·len` (no floor, tests \|sinθ\|). Mentor-verified: both revert passes (vs orig EPS + vs bdd2319) confirm discriminators; spanning-collinear \|d\|=6.7e7 non-vacuous. Review doc `WP_NUMERICS_B16_REVIEW_MENTOR.md`. 217 kernel green, workspace green debug+release. **Cleared to push.** | local `bdd2319`+`7d95e00` — **unpushed** |
| ✅ **B16b** | Concentric arc-join wrap-around | G6. `c4c6372` (circular_union→math.rs pub(crate), `total>=τ` shortcut dropped, helpers rerouted) + **gap-finder correction `cbad96a`** (running `cover_end`, not per-interval end — nested-arc false-gap fix; mentor-caught, agent's STOP-#3 "safe" was wrong, needed a 3-arc case). Mentor-verified: fix + nested-triple test non-vacuous, trim green. **Pushed to origin.** | `c4c6372`+`cbad96a` — **on origin** |
| ⏳ B17 | Scale/mirror winding remainder | WP2.4 (P5 scale zero/negative guard) — P1/P4 already done | to write |
| ✅ **B18** | Chamfer degeneracy + first-click | WP2.5 (farzad §4): d1=d2=0 bridge → `ChamferOut.bridge: Option` (None guard) + first-click `geom_is_filletable` validation (shared fillet/chamfer). Wall+collinear confirmed already-handled (stale). Mentor-verified. | local `5cac57a` — **unpushed** |
| ✅ **B19a** | Extend gaps (tractable) | farzad §3: EllipseArc extend (parameter-space, NO new intersection needed — agent verified upfront) + Circle/Ellipse explicit errors + extend logging parity. FIX 3 (arc wrong-end) left with sound rationale → tracked below. Mentor-verified + owner-tested. | local `3798783` |
| ⏳ B19c | Arc/polyline extend wrong-end heuristic (soft) | farzad §3 FIX3 — mid-pick can extend wrong end; polyline-only tangent fix is a safe isolated follow-up (arc curved-tangent fiddly). LOW. | tracked; optional |
| ⏳ B19b | Spline/Hatch cutters + polyline-interior extend | farzad §3 — needs NEW intersections (Spline↔X numerical; Hatch boundary→polygon; intersect.rs:55/61 empty stubs) + polyline interior-segment (design change, low value) | deferred; to write |
| ⏸ B20 | Selection outline-only | WP2.8 (farzad §5) | **DEFERRED (owner, 2026-07-16) — NOT a quick fix.** `Geom::distance_to_point` (geom.rs:1124) is shared by SELECTION (app.rs:20631/20688 — wants outline-only), SNAP activation (snap.rs:284 — wants interior-inclusive so hover-inside-circle activates CEN snap), and TRIM/EXTEND pick (app.rs:30898). Making it outline-only regresses center-snap-from-interior + shifts trim-pick. Correct fix = a SELECTION-SPECIFIC `outline_distance_to_point` used only in `nearest_entity_under`, leaving the kernel fn interior-inclusive — a careful cross-subsystem change, not a one-liner. Revisit if worth it. |
| ⏳ B21 | Polar array construction | P3 (OPEN_ISSUES polar-array stub) | to write |
| ✅ **B22** | Async hatch-worker cancel correctness | A1/A2/A3 — shared `cancel_hatch_worker()` (drops receiver, I-3) on Esc + supersede + spawn-replace; A2 correctly placed BEFORE the `active` guard (agent caught mentor's wrong placement); A3 catch_unwind→Failure→cheap-path. Mentor-verified. | local `6b6b165` |
| ⏳ B22b | Async lifecycle hygiene | A4 JoinHandle, A5 Ordering, A6 shared-cancel orphan, A8/A9 recorder unbounded/desync — deferred from B22 (hygiene, not data-integrity) | to write |
| ✅ **B24** | Perf: dirty-tracking foundation | WP3.1 GP1+GP9 — **Option B**: hatch_cache invalidation moved into `ensure_index` rebuild path (tied to `index_dirty`=geometry, not `gpu_dirty`=selection). 2 edits, no 56-site sweep. Mentor-verified both failure modes. Foundation for B25. Perf #1/#2 → B25. | local `0e8a809` |
| ⏳ B25 | Perf: instance caching | WP3.2 (Perf #1 no-cache, #10 per-layer) | to write |
| ✅ **B26** | Perf: hot-path O(N) | WP3.3 — Perf #3 corner-fills + #6 pick scan (routed through `nearest_entity_under` → also fixed a #022-class render/pick visibility parity bug). **Perf #8 verified & REJECTED** (`query_bbox`'s ≥80% fast path returns everything → the bbox recheck is the only viewport filter). | local `92a5cdf` — **unpushed, owner runtime-verify pending** |
| ⏳ B27 | Perf: snap cache | WP3.4 (Perf #4 snap cache; 🔎 #5 already fixed — verify & close) | to write |
| ⏳ B28 | Perf: color/idle | WP3.5 (Perf #7 color resolve, #9 pulse repaint, #11 view-indep entities) | to write |
| ⏳ B29 | GPU parity | WP3.6 (GP2 lineweight, GP3 corner fills, GP5 hole overdraw, GP6 z-order, GP7 wall dash, GP8 full-circle sliver) | to write |
| ⏳ B30 | Parser/misc | WP4.3 (P7 text quotes, C3 partial_cmp NaN) + WP4.5 (transient hatch boundaries) | to write |
| ⏳ B31 | Docs reconciliation | WP5.1 (rewrite AGENTS.md; Rule 10/4/2) + WP5.2 (SOURCE_MANIFEST) + WP5.3 (KERNEL_EDITS) | to write |

---

## Completeness matrix — every source item is accounted for

*(status refreshed 2026-07-16 to match the runlist)*

**farzad Bugs Report:**
- §1 Save/Load: DXF text ✅ · DXF spline ✅ · BlockRef ✅ · **AutoCAD-openable ✅D1** · DXF hatch ⏳D2 · DXF dim geometry ⏳D3 · RSM insulation/params/cut_edges ⏳B8 · RSM checksum ⏳B7 · DXF truecolor/lw/ltscale ⏳B7 · DXF visible/frozen conflate ⏳B7 · RSM xref bounds ⏳B7
- §2 Undo/Redo: **ALL ✅** — drawing undo ✅B11 · layer-op undo ✅B12 · parametric redo-clear ✅B12 · offset internal-undo ✅B12(already-correct) · error-rollback cleanup ✅B13 · do_undo derived-state ✅B13 · hatch snapshot interleave ⏳B13b (LOW, split out)
- §3 Trim/Extend: ⏳B19 (all)
- §4 Fillet/Chamfer: ⏳B18 (all) · status_msg missing ⏳B9
- §5 Selection: fill-interior select ⏸B20 (DEFERRED — distance_to_point coupling)
- §7 Architecture: Rule 10 status_msg ⏳B9/B31 · Rule 4 clarify ⏳B31

**farzad Performance Report:** ALL ⏳ (perf cluster B24–B29 not started) — #1 ⏳B24/B25 · #2 ⏳B24 · #3 ⏳B26 · #4 ⏳B27 · #5 🔎B27 (already fixed) · #6 ⏳B26 · #7 ⏳B28 · #8 ⏳B26 · #9 ⏳B28 · #10 ⏳B25 · #11 ⏳B28

**Kernel-mentor findings (KERNEL_REVIEW_FINDINGS):**
- C1 ✅B2 · C2 ✅B2 · C3 ⏳B30
- G1 ⏳B15 · G2 ⏳B15 · **G3 ✅B14** · G4 ⏳B15 · G5 ⏳B16 · G6 ⏳B16 · G7 ⏳B16 · G8 ⏳B15 · G9 ⏳B16
- A1–A9 ⏳B22 (async epoch+lifecycle, not started)
- **GP4 ✅** · GP1 ⏳B24 · GP9 ⏳B24 · GP2/3/5/6/7/8 ⏳B29
- P1 ✅B0 · **P2 ✅B14** · P3 ⏳B21 · P4 ✅B0 · P5 ⏳B17 · P6 ⏳B10 · P7 ⏳B30 · P8 INFO
- KERNEL_EDITS audit: menu-bypass ✅B2 · transient hatch boundaries ⏳B30

**DONE tally:** farzad §2 (undo) fully closed; §1 save-side (text/spline/blockref/AutoCAD-open) done; all 3 crashes (P2/G3/GP4) + hijack (C1/C2) + mirror (P1/P4) done. **Remaining:** §1 fidelity (hatch/dim/props/RSM), §3/§4 modify gaps, kernel tolerances (G-series), async (A-series), the whole perf cluster, docs.

**3D_Factory port findings (FACTORY_PORT_KERNEL_IMPACT_RULING_MENTOR, 2026-07-17):**
- **U1 — undo clone / delta redesign** ⏸ parked · `snapshot_doc` full-`Document` clone = ~300 MB / ~99 ms per edit at 1.5M dobjects (recorder-measured), now the top cost by 2 orders. App-level but architecture; couples to H0 (baked loops grow the clone; delta format wants final `Document` shape). **Sequenced AFTER H0**; own findings-doc + ruling then; must preserve farzad §2 invariants (`rollback_doc`/`underlay_sig` ABA/I-3). Agent has not touched undo.
- **FP1 · LOW · CONFIRMED** ⏳ — `reserve_handles_above` (rsm.rs:626) raises `HANDLE_COUNTER` over top-level `dobjects` only; block-definition dobjects (block.rs:127, loaded via same `read_dobjects` at rsm.rs:758) preserve handles from the same global space, excluded from the `max` → residual collision surface. Fix = chain block-internal handles into the max (additive, same fn). NOT a blocker; NOT a prerequisite for H0 (hatch boundaries are never block-internal).
- **FP2 · watch (not scheduled)** — 3D_Factory index-rebuild speedup `f06e976` deliberately NOT taken (touches `spatial.rs`, overlaps skipped incremental-index commit). Intersects perf cluster B24–B29; **comes to the kernel mentor first as its own review if revisited** — do not port under "render perf".
- `64c789d` (`reserve_handles_above`) — the ONLY kernel/io hunk in the 6-commit port; additive, live, correct; **cited in `WP_HATCH_BAKED_PROMPT.md` as a landed prerequisite** for the v≤7 re-bake. Other 5 commits = `cad_app` render/recorder, ruled out of kernel domain.

**Nothing dropped.** Items marked INFO or 🔎 need no code change (documented why).
As batches land, their row flips to ✅ with the commit.
