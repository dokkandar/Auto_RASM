# Coding-agent prompt — D1: AutoCAD-openable DXF (required tables + handles + subclass markers)

`cad_io/src/dxf.rs` writer only. Approved by the kernel mentor (see
`DXF_INTEROP_RULING_MENTOR.md`). **M–L, inherently iterative** vs the owner's
AutoCAD. (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: make our DXF **openable by AutoCAD**. Today AutoCAD rejects it ("Error in
> APPID Table … drawing discarded") because the writer emits a minimal file — no
> `APPID`/`VPORT`/`BLOCK_RECORD`/`STYLE`/`DIMSTYLE` tables, no entity **handles**,
> no `100` **subclass markers**. Add the AC1015 structure AutoCAD requires to *open*
> the file. **Scope = openability only.** Real `HATCH` (D2) and real `DIMENSION`
> (D3) are separate, deferred WPs — do NOT touch `Geom::Hatch`/`Geom::Dimension`
> fidelity here.
>
> **Read first:** `kernel mentor MD/DXF_INTEROP_RULING_MENTOR.md` (the ruling +
> design decisions). Anchor by symbol: `write_header` (~dxf.rs:612), `write_tables`
> (~619), `write_blocks` (~679), `write_entities` (~698), `write_entity` (~681), the
> `common(...)` helper, `pair`/`pair_i`/`pair_f` (~602).
>
> **Design decisions (already ruled — do NOT re-litigate):**
> - **Target `$ACADVER = AC1015`** (keep it — smallest mandatory footprint).
> - **Synthesize handles at write time** — a monotonic hex counter, NOT persisted on
>   the model (our reader ignores handles). Seed `$HANDSEED = max_used + 1`.
> - Our READER must keep round-tripping unchanged — it ignores handles / `100` / the
>   new tables, so `cargo test -p cad_io` must stay green.
>
> **Implement (model the required structure after a known-good minimal AC1015 / R2000
> template — e.g. what QCAD or ezdxf emit for an empty R2000 drawing):**
>
> 1. **Handle allocator.** Add a small write-time allocator (a `&mut u64` threaded
>    through, or a struct) that hands out monotonic hex handles as UPPERCASE hex
>    strings (start at e.g. `0x100`). Every table record, every BLOCK, and every
>    ENTITY gets a unique `5` handle. Track the max and write `$HANDSEED` in HEADER.
>
> 2. **`100` subclass markers** on everything AC1015 requires — entities
>    (`100 AcDbEntity`, then the type marker e.g. `100 AcDbLine`/`AcDbCircle`/
>    `AcDbPolyline`/`AcDbBlockReference`/`AcDbText`/…) and table records
>    (`100 AcDbSymbolTableRecord` + the specific `100 AcDbLayerTableRecord` etc.).
>    Put them in `write_entity` per-arm and in each table-record writer.
>
> 3. **Ownership (`330`).** Table records are owned by their table's handle; ENTITIES
>    are owned by the `*Model_Space` BLOCK_RECORD handle; a BLOCK def is owned by its
>    BLOCK_RECORD. Also emit the standard `102 {ACAD_REACTORS … 102 }` / `330` owner
>    pairs where AC1015 expects them (keep minimal).
>
> 4. **Required tables** in `write_tables` (each TABLE gets a `5` handle; each record
>    gets a `5` handle + `100` markers + `330` owner):
>    - `VPORT` — one `*Active` viewport (standard extents).
>    - `LTYPE` — ensure `ByBlock`, `ByLayer`, `Continuous` exist (add if missing)
>      plus the doc's linetypes. (Currently only the doc's linetypes are written.)
>    - `LAYER` — ensure layer `0` exists; keep the doc's layers.
>    - `STYLE` — a `STANDARD` text style.
>    - `VIEW`, `UCS` — may be empty tables (header + `ENDTAB`) if AutoCAD needs them
>      present; include if the owner's AutoCAD complains without them.
>    - `APPID` — an `ACAD` appid (this is the one the error names).
>    - `DIMSTYLE` — a `STANDARD` dimstyle stub.
>    - `BLOCK_RECORD` — `*Model_Space`, `*Paper_Space`, **and one per real block**
>      (`is_real_block`-gated, matching `write_blocks`). INSERT/BLOCK reference these.
>
> 5. **BLOCKS**: `*Model_Space` and `*Paper_Space` BLOCK defs must exist (even empty),
>    plus the existing per-block defs — each with a `5` handle + `330` to its
>    BLOCK_RECORD + `100 AcDbBlockBegin`/`AcDbBlockEnd`.
>
> 6. Keep the section order HEADER → TABLES → BLOCKS → ENTITIES (our reader depends
>    on BLOCKS before ENTITIES) and keep the `is_real_block` write gate.
>
> **This is iterative — do NOT expect one shot.** Get the structure in, verify our
> own round-trip still passes, then the OWNER tests in their AutoCAD and reports the
> next error (the exact required set varies by AutoCAD version). Land pass 1, then
> iterate on whatever AutoCAD complains about next. State clearly in your report what
> you implemented and what remains unverified against real AutoCAD.
>
> **Tests / verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_io         # MUST stay green — our reader ignores the new
>                              # tables/handles/100 markers; confirm round-trips
>                              # (BlockRef, TEXT, SPLINE, layers) still pass.
> ```
> Add a test asserting the written string now contains `APPID`/`ACAD`,
> `BLOCK_RECORD`, `$HANDSEED`, and at least one `5` handle + `100 AcDbEntity` (a
> structural smoke test — we can't run AutoCAD in CI). Do NOT add a test that
> asserts AutoCAD-specific acceptance (can't verify here).
>
> **Housekeeping:** commit locally only — **do NOT push** unless the owner says so;
> `dokkandar` is **fetch-only, never push**. **No `KERNEL_EDITS.md` entry** (this is
> `cad_io`, not the parser/tool-state). Report back: the handle scheme, which tables
> + `100` markers + ownership you added, that `cargo test -p cad_io` stayed green,
> and the explicit "hand to owner to test in AutoCAD, then iterate" status. If the
> structure balloons or you hit a decision (e.g. AutoCAD still rejects after pass 1),
> STOP and report to the kernel mentor rather than guessing deeper.
>
> **Out of scope (do NOT do here):** real `HATCH` entities (D2), real `DIMENSION`/
> `DIMSTYLE` geometry (D3) — leave `Geom::Hatch(_) => {}` and the TEXT-only
> `Geom::Dimension` arm exactly as they are.

---

*Mentor note: verified the gap — write_header (612) = `$ACADVER` only, write_tables
(619-671) = LTYPE+LAYER only, zero handles/`100`/`330` in the file. AC1015 requires
subclass markers + handles + the named tables; that (not BLOCKS) is why AutoCAD dies
in TABLES. Handle synthesis is write-only (reader ignores them). Expect owner-AutoCAD
iteration; scope pass 1 to structure + our-reader-still-green.*
