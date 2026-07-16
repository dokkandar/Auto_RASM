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
| ⏸ **B4** | DXF BlockRef INSERT-preserve | WP1.8-4 (farzad §1 blockref explode) | **in progress — owner deferred runtime verify; resume after** |
| ✅ **B14** | Kill the two panics | P2 (snap OOB) + G3 (arc-split clamp) | done `d93de48` |
| ✅ **B23→GP4** | GPU crash fallback | GP4 (fallible init + CPU auto-revert; GLES shader variant deferred) | done `fe9f6d9` |
| ⏳ B5 | DXF HATCH round-trip | WP1.8-3 (farzad §1 hatch) — large; resume after B4 verified | to write |
| ⏳ B6 | DXF DIMENSION entity | WP1.8-5 (farzad §1 dim geometry) | to write |
| ⏳ B7 | DXF props + RSM hardening | WP4.4 (farzad §1: truecolor 420 / lineweight 370 / ltscale 48; visible-vs-frozen; RSM checksum; xref bounds) | to write |
| ⏳ B8 | RSM field persistence | WP2.9 (farzad §1: insulation / block params / cut_edges) | to write |
| ⏳ B9 | Error channel | WP0.4 (farzad §4/§7 `status_msg` missing) — foundation | to write |
| ⏳ B10 | Never silently swallow | WP2.7 (P6 hatch parser defaults + A3 worker-panic message + surface failures) | to write |
| ✅ **B11** | Drawing-tool undo | WP1.9 (farzad §2) — per-command undo; LINE+WALL chain-start; hatch/insert/circle-flow left plain (mentor-verified, no double-snapshot) | local `685badb` |
| ✅ **B12** | Undo coverage | WP2.2 (farzad §2): layer-op undo + parametric redo-clear (FIX C conditional snapshot, mentor-verified) done; offset internal-undo was ALREADY correct on live path (`committed_active`→`do_undo`) — farzad's 4864 site is shadowed/polyline-only | local `3934f92` |
| ✅ **B13** | Undo robustness | farzad §2: `rollback_doc()` helper on 15/15 sites + `do_undo`/`do_redo` `underlay_sig` sentinel (Arc-ptr ABA fix, mentor-verified) | local `ad6732d` |
| ⏳ B13b | Hatch-preview snapshot interleave | farzad §2 (LOW): `hatch_preview_snap` vs a mid-preview `snapshot_doc` ordering — split out of B13 (needs hatch-lifecycle care) | to write |
| ⏳ B14 | Kill the panics | WP1.4 (P2 snap OOB) + WP1.5 (G3 arc-split clamp) | to write |
| ⏳ B15 | Kernel tolerance foundation + sweep | WP0.2 + WP2.1 (G1 Newton, G2 circle-circle, G4 fillet, G8 predicates) | to write |
| ⏳ B16 | Geometry edge cases | WP4.1 (G5 arc-chord, G6 arc-join wrap, G7 newton dedup, G9 ellipse nearest_param) | to write |
| ⏳ B17 | Scale/mirror winding remainder | WP2.4 (P5 scale zero/negative guard) — P1/P4 already done | to write |
| ⏳ B18 | Chamfer parity/degeneracy | WP2.5 (farzad §4: walls, d1=d2=0 bridge, collinear check, first-click validate) | to write |
| ⏳ B19 | Trim/extend gaps | WP2.6 (farzad §3: EllipseArc/Circle/Ellipse extend, arc wrong-end, polyline interior, spline/hatch cutters, extend logging) | to write |
| ⏳ B20 | Selection outline-only | WP2.8 (farzad §5 fill-interior select) | to write |
| ⏳ B21 | Polar array construction | P3 (OPEN_ISSUES polar-array stub) | to write |
| ⏳ B22 | Async epoch + lifecycle | WP0.3 (A1/A2/A3 epoch guard) + WP4.2 (A4 join, A5 ordering, A6 shared-cancel, A7 reset, A8 recorder unbounded, A9 recorder desync) | to write |
| ⏳ B23 | GPU crash fallback | WP1.7 (GP4 no-CPU-fallback panic) | to write |
| ⏳ B24 | Perf: dirty-tracking foundation | WP3.1 (GP1 selection thrash, GP9 stale-hatch, Perf #1/#2) — **gate for all caching** | to write |
| ⏳ B25 | Perf: instance caching | WP3.2 (Perf #1 no-cache, #10 per-layer) | to write |
| ⏳ B26 | Perf: hot-path O(N) | WP3.3 (Perf #3 corner-fills, #6 pick scan, #8 bbox recheck) | to write |
| ⏳ B27 | Perf: snap cache | WP3.4 (Perf #4 snap cache; 🔎 #5 already fixed — verify & close) | to write |
| ⏳ B28 | Perf: color/idle | WP3.5 (Perf #7 color resolve, #9 pulse repaint, #11 view-indep entities) | to write |
| ⏳ B29 | GPU parity | WP3.6 (GP2 lineweight, GP3 corner fills, GP5 hole overdraw, GP6 z-order, GP7 wall dash, GP8 full-circle sliver) | to write |
| ⏳ B30 | Parser/misc | WP4.3 (P7 text quotes, C3 partial_cmp NaN) + WP4.5 (transient hatch boundaries) | to write |
| ⏳ B31 | Docs reconciliation | WP5.1 (rewrite AGENTS.md; Rule 10/4/2) + WP5.2 (SOURCE_MANIFEST) + WP5.3 (KERNEL_EDITS) | to write |

---

## Completeness matrix — every source item is accounted for

**farzad Bugs Report:**
- §1 Save/Load: DXF text ✅B1 · DXF spline ⏳B3 · DXF hatch ⏳B4 · DXF dim geometry ⏳B6 · BlockRef explode ⏳B5 · RSM insulation/params/cut_edges ⏳B8 · RSM checksum ⏳B7 · DXF truecolor/lw/ltscale ⏳B7 · DXF visible/frozen conflate ⏳B7 · RSM xref bounds ⏳B7
- §2 Undo/Redo: drawing undo ⏳B11 · layer-op undo ⏳B12 · parametric redo-clear ⏳B12 · offset internal-undo ⏳B12 · error-rollback cleanup (17) ⏳B13 · hatch snapshot interleave ⏳B13 · do_undo derived-state ⏳B13
- §3 Trim/Extend: spline/hatch cutters ⏳B19 · ellipsearc/circle/ellipse extend ⏳B19 · arc wrong-end ⏳B19 · polyline interior ⏳B19 · extend logging ⏳B19
- §4 Fillet/Chamfer: chamfer walls ⏳B18 · d1=d2=0 bridge ⏳B18 · chamfer collinear ⏳B18 · first-click validate ⏳B18 · status_msg missing ⏳B9
- §5 Selection: fill-interior select ⏳B20
- §6 Partially-implemented table: all rows map to the §1–§5 items above (no new work)
- §7 Architecture: Rule 10 status_msg ⏳B9/B31 · Rule 4 clarify ⏳B31

**farzad Performance Report:**
- #1 no instance cache ⏳B24/B25 · #2 uncond repaint ⏳B24 · #3 CPU O(N) ⏳B26 · #4 snap cache ⏳B27 · #5 PER/TAN 20× 🔎B27 (already per-kind — verify&close) · #6 pick O(N) ⏳B26 · #7 color-in-loop ⏳B28 · #8 bbox recheck ⏳B26 · #9 pulse repaint ⏳B28 · #10 per-layer cache ⏳B25 · #11 view-indep entities ⏳B28

**Kernel-mentor findings (KERNEL_REVIEW_FINDINGS):**
- C1 ⏳B2 · C2 ⏳B2 · C3 ⏳B30
- G1 ⏳B15 · G2 ⏳B15 · G3 ⏳B14 · G4 ⏳B15 · G5 ⏳B16 · G6 ⏳B16 · G7 ⏳B16 · G8 ⏳B15 · G9 ⏳B16
- A1 ⏳B22 · A2 ⏳B22 · A3 ⏳B10/B22 · A4 ⏳B22 · A5 ⏳B22 · A6 ⏳B22 · A7 ⏳B22 · A8 ⏳B22 · A9 ⏳B22
- GP1 ⏳B24 · GP2 ⏳B29 · GP3 ⏳B29 · GP4 ⏳B23 · GP5 ⏳B29 · GP6 ⏳B29 · GP7 ⏳B29 · GP8 ⏳B29 · GP9 ⏳B24
- P1 ✅B0 · P2 ⏳B14 · P3 ⏳B21 · P4 ✅B0 · P5 ⏳B17 · P6 ⏳B10 · P7 ⏳B30 · P8 INFO (no action)
- KERNEL_EDITS audit: menu-bypass ⏳B2 · transient hatch boundaries ⏳B30 · thin test coverage → addressed by per-batch tests

**Nothing dropped.** Items marked INFO or 🔎 need no code change (documented why).
As batches land, their row flips to ✅ with the commit.
