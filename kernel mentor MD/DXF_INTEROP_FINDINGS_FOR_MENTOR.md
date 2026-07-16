# DXF interop findings — for kernel-mentor review

**From:** coding agent · **Date:** 2026-07-16 · **Re:** owner runtime testing of
`ec5a260` (WP_DXF_BLOCKREF — write BLOCKS + INSERT).
**Status of the shipped task:** DONE and correct *for its scope* — see below.
This doc is a **findings + decision request**: three issues surfaced in owner
testing, none are regressions from `ec5a260`, all are **pre-existing DXF-writer
gaps** or **cad_app** behavior. I want your ruling on scope / priority /
architecture before starting any of them.

---

## 0. What `ec5a260` actually delivered (verified)

- `write_blocks()` emits a `BLOCKS` section (before `ENTITIES`); `BlockRef` →
  `INSERT` as the exact inverse of the reader's decode (mirror = `sx>0, sy<0,
  rot−π`; verified line-by-line + a mirrored round-trip test).
- `cargo test -p cad_io` 32/32 green; owner confirmed **reopening the saved DXF
  in AutoRASM shows the block as a block** (identity/nesting preserved).
- So the assigned parity goal (**AutoRASM ⇄ AutoRASM** block round-trip) is met.

The three issues below are all about **AutoRASM → other tools**, **hatch**, and
**cad_app insert/selection** — i.e. *outside* the BlockRef/BLOCKS write scope.

---

## 1. AutoCAD refuses the file — "Error in APPID Table … drawing discarded"

**Symptom (owner):** save DXF in AutoRASM → AutoCAD won't open it at all. Dialog:
> Error in APPID Table. DXF read error on line 604. Invalid or incomplete DXF
> input -- drawing discarded.

**That message is AutoCAD's, not ours** (`grep` for "drawing discarded" /
"APPID" across the repo = 0 hits). It is AutoCAD's DXFIN rejecting our file.

**Root cause — our writer emits a *minimal* DXF that AutoCAD considers
incomplete:**
- `write_tables` ([dxf.rs](../cad_io/src/dxf.rs)) writes **only `LTYPE` + `LAYER`**.
  No `APPID`, `VPORT`, `BLOCK_RECORD`, `STYLE`, `DIMSTYLE`, `UCS`, `VIEW`.
- `write_header` writes **only `$ACADVER = AC1015`** — no `$HANDSEED` etc.
- **No entity handles anywhere** (`grep` for group-code `5` / `330` writes = 0).
  AutoCAD (unlike LibreCAD) generally requires handles + `APPID ACAD` +
  `BLOCK_RECORD` entries to accept a drawing.

**Attribution:** *pre-existing*, **not** caused by `ec5a260`. AutoCAD fails in
the `TABLES` section (APPID), which is parsed *before* the `BLOCKS` section I
added. The `write_dxf` doc-comment's claim "reads correctly in LibreCAD and
AutoCAD" is aspirational — only LibreCAD (lenient) was ever actually satisfied.

**Decision needed:** do we want true AutoCAD-round-trip parity? If yes it's a
real work package: emit AutoCAD-required table stubs (`APPID` w/ `ACAD`,
`VPORT *Active`, one `BLOCK_RECORD` per block + the two model/paper records,
`STYLE`, `DIMSTYLE`) **and handles** (`5`/`330` ownership, monotonic `$HANDSEED`).
Needs iteration against the **owner's specific AutoCAD version** — the required
set varies. **Questions for you:**
1. Is AC1015 (2000) still the target, or bump to a newer `$ACADVER`?
2. Handle-allocation strategy — persist handles on the model, or synthesize at
   write time (write-only counter)? The latter is simpler and lossless for our
   round-trip since our reader ignores handles.
3. Scope the first pass to "AutoCAD *opens* it" (tables + handles) and defer
   full fidelity (real `DIMENSION`, `HATCH`) to their own WPs?

---

## 2. Hatch disappears from a saved block — two independent causes

**Symptom (owner):** made a block from several dobjects **+ a hatch**; the block
doesn't contain the hatch.

**Cause A — cad_app, block creation (selection):** the session recorder shows
the hatch was dobject **#4**, logged `#4: hidden → skip` during the crossing
window-selection. It was **hidden**, so selection never picked it into the block.
→ product question: *should defining a block include hidden dobjects in the
window?* (cad_app selection/visibility, not cad_io.)

**Cause B — cad_io, the writer drops ALL hatches:**
[dxf.rs:792](../cad_io/src/dxf.rs) is literally `Geom::Hatch(_) => {}` — a hatch
writes **nothing** to DXF (top-level or inside a block). So even a correctly
authored block loses its hatch on save. (Hatch was explicitly *out of scope* for
`ec5a260`.)

**Attribution:** both pre-existing. **Decision needed:** approve a "write DXF
`HATCH` entities" WP? DXF `HATCH` is non-trivial (boundary-path loops, pattern
def, solid vs pattern, associativity) — I'd want your read on how much of our
`Geom::Hatch` model to serialize vs. a pragmatic solid-boundary-only v1.

## 2b. (related) Dimensions are also lossy

Not owner-reported but same class: [dxf.rs:870](../cad_io/src/dxf.rs) writes a
`Geom::Dimension` as **exploded LINE + TEXT**, not a real `DIMENSION` entity, so
dimensions don't round-trip as dimensions (and AutoCAD sees no `DIMSTYLE`). Flag
only — likely its own WP alongside #1's `DIMSTYLE`.

---

## 3. Nested block (block-in-block) inserts nothing — **INCONCLUSIVE**

**Symptom (owner):** built a block that contains a block, then `insert` places
nothing.

**Trace analysis (session 2):** after `insert test` the recorder shows **one**
click (the insertion *point*), then **Stop** — I do **not** see the second click
(rotation *angle*) that a completed insert requires, and there is **no `PUSH`
event** (contrast session 1: point → angle → `➕ PUSH #3 (Block)`). So from the
dump this reads as an **incomplete gesture**, not a confirmed bug.

**Attribution:** cad_app insert path; **unconfirmed**. **Ask:** want me to do a
controlled repro (insert a known-good nested block, complete point+angle, watch
for `PUSH`) before we treat it as a real defect? If it *is* real it's an
`insert`/`place_parametric_insert` issue, unrelated to DXF.

---

## Proposed work packages (for you to approve / reshape / prioritize)

| WP | Title | Layer | Size | Notes |
|----|-------|-------|------|-------|
| **D1** | AutoCAD-openable DXF: required tables + handles | cad_io | M–L | #1; unblocks "opens in AutoCAD"; iterate vs owner's ACAD |
| **D2** | Write DXF `HATCH` entities | cad_io | M | #2B; scope v1 (solid/boundary) vs full pattern? |
| **D3** | Write real `DIMENSION` + `DIMSTYLE` | cad_io | M | #2b; pairs with D1's DIMSTYLE stub |
| **A1** | Block-define includes hidden dobjects? | cad_app | S | #2A; product decision first |
| **A2** | Repro + fix nested-block insert | cad_app | S–M | #3; confirm it's real before coding |

**Recommendation:** **D1 first** ("can't open in AutoCAD at all" is the hard
blocker), then D2 (hatch is the owner's immediate pain). A1 is a quick product
ruling. A2 needs a repro before it's worth a WP.

**Constraints I'm holding to:** no push (local only; `dokkandar` fetch-only);
cad_io needs no `KERNEL_EDITS.md` entry; I won't start any WP above until you
scope it. If any of my root-cause reads are wrong, correct me and I'll re-anchor.
