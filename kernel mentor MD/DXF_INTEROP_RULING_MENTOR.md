# Kernel-mentor ruling — DXF interop findings

**Re:** `DXF_INTEROP_FINDINGS_FOR_MENTOR.md` (coding agent, post-`ec5a260`).
**Reviewer:** kernel/architecture mentor (review-only). **Date:** 2026-07-16.
I verified every claim against the live `cad_io/src/dxf.rs` — findings below are the
source of truth; where the report diverges I say so.

---

## 1. Verification of root causes

**#1 — AutoCAD "Error in APPID Table … drawing discarded" → CONFIRMED, pre-existing.**
- `write_header` (dxf.rs:612) emits **only** `$ACADVER AC1015` — no `$HANDSEED`. ✓
- `write_tables` (619-671) emits **only** `LTYPE` + `LAYER` — no `APPID`, `VPORT`,
  `BLOCK_RECORD`, `STYLE`, `DIMSTYLE`, `VIEW`, `UCS`. ✓
- Grep for handle/APPID/etc. writes across dxf.rs = **only** the `$ACADVER` line —
  so **no entity handles (`5`), no ownership (`330`), no `100` subclass markers**
  anywhere. ✓
- `write_dxf` order (590-599) is HEADER → TABLES → BLOCKS → ENTITIES. AutoCAD fails
  in **TABLES**, parsed *before* the BLOCKS section `ec5a260` added. **Agreed: not a
  regression from `ec5a260`; a pre-existing minimal-DXF gap.** The `write_dxf`
  doc-comment's "reads correctly in … AutoCAD" is aspirational — only LibreCAD
  (lenient) was ever satisfied.

**#2A — hidden hatch skipped at block-define → CONFIRMED mechanism, pre-existing (cad_app).**
`add_window_selection` skips `!style.visible` dobjects (`"#N: hidden → skip"`,
verified earlier this session; KERNEL_EDITS #022 render/pick parity). A hidden hatch
is therefore not window-selected into a block. ✓ **But flag:** *why was a user's
hatch hidden?* A normal hatch fill is `visible = true`. Before ruling on A1,
someone should establish whether this was a genuine user hatch that got hidden (a
separate latent bug) or a synthetic boundary polyline.

**#2B — writer drops all hatches → CONFIRMED.** `Geom::Hatch(_) => {}` (dxf.rs:792)
is literally empty; a hatch writes nothing, top-level or in a block. ✓ Pre-existing,
out of `ec5a260` scope.

**#2b — dimensions lossy → CONFIRMED, with a CORRECTION to the report.** The report
says dimensions write "exploded LINE + TEXT." **Not true.** `Geom::Dimension`
(dxf.rs:870) emits **only** a `TEXT` entity (the label: `common(s,"TEXT")` + position
+ `formatted_text`, 877-887) — the comment claims "polyline + text" but **no line/
extension/arrow geometry is emitted at all**. So dimensions are **lossier** than the
report states: only the text label survives; all dimension geometry is gone. Note for
D3.

**#3 — nested-block insert "does nothing" → AGREED INCONCLUSIVE.** The trace showing
a single (insertion-point) click, no rotation-angle click, and no `PUSH` event reads
as an **incomplete gesture**, not a proven defect. **Do not open a WP on an
unconfirmed bug.** Needs a controlled repro (place a known-good nested block, complete
point + angle, confirm a `PUSH`) first.

---

## 2. Design-question rulings (§1)

**(a) `$ACADVER` — STAY at `AC1015` (AutoCAD 2000).** Bumping to a newer version
*adds* mandatory structure (richer OBJECTS section, class table, more table records)
— more work, zero openability benefit. AC1015 has the *smallest* mandatory-structure
footprint that AutoCAD accepts. Revisit only if a specific newer-version feature is
ever required.

**(b) Handles — SYNTHESIZE at write time.** Our reader ignores handles entirely
(verified: no `5`/`330` reads), so handles are write-only for us and need not be
stable across round-trips. Use a **write-time monotonic hex counter**, seed
`$HANDSEED = max+1`. Persisting handles on the `Document` would be over-engineering
(we'd carry state we never read). **Requirement:** the allocator must wire `330`
ownership *coherently within the file* (entities → `*Model_Space` BLOCK_RECORD; table
records → their table; block defs → their BLOCK_RECORD) — that coherence is the real
work, not the counter.

**(c) Scope D1 to "AutoCAD opens it" — YES.** D1 = required tables + handles +
ownership + `100` subclass markers, targeting *openability*. Real `HATCH` (D2) and
real `DIMENSION`/`DIMSTYLE` fidelity (D3) are separate slices. Correct scoping.

---

## 3. Work-package rulings

| WP | Ruling | Priority | Notes |
|----|--------|----------|-------|
| **D1** tables + handles | **APPROVE** (scoped to openability) | **1st** | Prompt below. AC1015; synthesized handles; **also add `100` subclass markers** (AC1015 requires them — the current writer emits none; this is a big part of the gap the report under-states). **Inherently iterative** vs the owner's AutoCAD. |
| **D2** write `HATCH` | **APPROVE, scope v1** | **2nd** | Real DXF `HATCH` with **boundary-path loops + `SOLID` fill first**; named pattern defs (ANSI31…) as a follow-up. Independent of D1 for LibreCAD/AutoRASM value. |
| **D3** real `DIMENSION`+`DIMSTYLE` | **APPROVE, defer** | later | Not owner-reported. Pairs with D1's `DIMSTYLE`. Fix the TEXT-only loss (correct the report's "exploded LINE+TEXT"). |
| **A1** hidden-in-block | **RESHAPE** | product | Don't just "include hidden dobjects." First **investigate why the hatch was hidden** (§1 #2A). Default ruling: keep the consistency rule (hidden = not selected, per #022); if the hatch shouldn't have been hidden, that's the real bug, not block-define. |
| **A2** nested-insert | **HOLD** | — | Controlled repro before any WP (agreed). |

**Priority gate on D1 (raise to owner):** D1 is an **M–L, iterative** effort against
AutoCAD's picky DXFIN — worth it **only if AutoCAD interop is a real requirement**.
The owner's own test (AutoCAD won't open the file) implies yes, so I approve it — but
scope tightly to openability and expect **2–3 owner-AutoCAD round-trips** before it
lands. If AutoCAD interop turns out to be "nice-to-have," D2 (hatch — the owner's
actual pain, for AutoRASM/LibreCAD) is the better first spend.

**Owner's immediate hatch pain needs BOTH A1 and D2:** the hatch was (A1) never
selected into the block *and* (D2) would be dropped by the writer anyway. Neither
alone makes a saved block's hatch reappear. Sequence A1 (get it into the block) →
D2 (write it).

**D1 prompt:** `WP_DXF_D1_TABLES_PROMPT.md` (below / sibling). Constraints honored:
local-commit-only, `dokkandar` fetch-only, cad_io ⇒ no `KERNEL_EDITS.md` entry.

---

## 4. D1 OUTCOME — DONE ✅ (owner-confirmed, 2026-07-16)

**AutoRASM DXF now opens in AutoCAD.** It took **three** targeted passes, each
clearing the exact gate AutoCAD named (validating the ruling's "expect 2–3
owner-AutoCAD round-trips" call):

| Pass | Commit | AutoCAD's error | Fix |
|---|---|---|---|
| 1 | `ff956da` | "Error in APPID Table (line 604)" | Full AC1015 TABLES + handles (`5`) + `100` subclass markers + `330` ownership + `$HANDSEED` |
| 2 | `b83f124` | "Did not receive PlotStyleName" | Minimal OBJECTS section + layer `390` plot-style pointer (exactly the pass-2 the ruling predicted) |
| 3 | `a145bea` | "Missing Default entry 0 in LAYER table" | **Synthesize a layer named `"0"` on export** — AutoCAD mandates layer "0" always exist |

**Notable finding — the app's default layer is `"LAYER B"`, not `"0"`.** AutoCAD
requires a layer literally named `"0"`. D1 synthesizes it at write time (write-only,
like the handles), so no model change. *Architecture note for later:* if we ever
want cleaner AutoCAD interop, consider whether AutoRASM's default layer should be
named `"0"` to match the DXF/AutoCAD convention — but the synthesize-on-export
approach is correct and lossless for now; not urgent.

Mentor verification held: structurally sound, `330` ownership coherent, reader
stayed green (`cargo test -p cad_io` 33/33). The *acceptance* criterion (AutoCAD
opens it) was the owner's test loop, as scoped. **D1 closed.**

## 5. D2 OUTCOME — DONE ✅ (owner-confirmed, 2026-07-16, `5839654`)

SOLID hatch fill now exports and shows in AutoCAD. Implemented exactly per the
ruling's architecture decision:
- **Kernel resolver added** — `cad_kernel::resolve_hatch_loops(hatch, doc)`
  (`hatch_resolve.rs`, with tests), a verbatim lift of cad_app's logic.
- **cad_app migrated** — its `resolve_hatch_loops` (app.rs:6263) now *delegates* to
  the kernel, so on-screen render AND DXF export resolve loops through the SAME
  code (the divergence risk is eliminated).
- **cad_io HATCH arm** (dxf.rs:1078) — SOLID (`70=1`), polyline boundary paths
  (external bit on loop 0), plugged into D1's per-entity handle/`330`/`100
  AcDbHatch` scheme; drops a repeated closing vertex + skips <3-vertex loops.
- **Write-only** (no HATCH reader — representation mismatch, deferred). SOLID only
  (named patterns deferred).
- **Tracked debt: D2b** — the app still duplicates the lower-level loop helpers
  (`tessellate_circle/ellipse_loop`, `closed_dobject_polygon`, `*_is_effectively_
  closed`, `append_arc_world_samples`, ~37 sites) used by the island detector /
  pattern renderer / pick-point finder. The `TODO(consolidate)` at app.rs:6268
  flags folding these onto the kernel. **Low priority — DRY cleanup, not a
  correctness risk** (verbatim lifts; the loop resolution itself is already
  unified). Queued as D2b.

**Next: D3 (real DIMENSION+DIMSTYLE), or A1 (hidden-hatch-in-block — product call).**
