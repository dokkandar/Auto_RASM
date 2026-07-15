# Coding-agent prompt — B4 / WP1.8-4: DXF BlockRef INSERT-preserve

`cad_io/src/dxf.rs` only. Writer-only change (the reader already imports BLOCKS +
INSERT). (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: stop the DXF writer from **exploding** block instances. Today
> `Geom::BlockRef(br)` (~dxf.rs:866) writes each contained dobject transformed into
> world space, so block identity / nesting / scale / rotation are lost on export.
> Preserve them: write a **BLOCKS section** (the block definitions) + emit each
> BlockRef as an **INSERT** entity. Farzad Bugs §1, MEDIUM.
>
> **The reader is already done — do NOT touch it.** `read_blocks` (dxf.rs:232)
> parses `BLOCK … ENDBLK` into `doc.blocks` (two-pass, so nested/forward refs
> resolve; it skips pseudo-blocks like `*Model_Space` via `is_real_block`), and the
> `"INSERT"` arm (dxf.rs:534-558) resolves the block name to an id. Your job is to
> make the WRITER produce output that this reader decodes back to the same doc.
>
> **Scope:** BlockRef + BLOCKS-section writing only. Do NOT touch Hatch/Dimension
> (later batches).
>
> **Part A — emit a BLOCKS section in `write_dxf`.** BLOCKS must come **before**
> the ENTITIES section (the reader relies on that order). Read `write_dxf`
> (~dxf.rs:590) and mirror the existing SECTION emission style (the TABLES/layers
> writer is a good template). For each block in `doc.blocks` (these are already
> only real blocks — the reader filtered pseudo-blocks on import):
> ```
> 0/SECTION  2/BLOCKS
>   for blk in doc.blocks:
>     0/BLOCK   2/<blk.name>   10/blk.base.x 20/blk.base.y 30/0   70/0
>       <write_entity(...) for each dobject in blk.dobjects>
>     0/ENDBLK
> 0/ENDSEC
> ```
> Reuse the existing `write_entity` for block contents — a nested BlockRef inside a
> block will then emit as an INSERT recursively (fine, all blocks are in this
> section).
>
> **Part B — rewrite the `Geom::BlockRef(br)` writer arm to emit INSERT** (the
> EXACT inverse of the reader decode at dxf.rs:534-558). The reader does:
> ```
> mirror_x = (sx<0) != (sy<0);   extra = if sy<0 { PI } else { 0 };
> BlockRef { scale: |sx|, scale_y: |sy|, rotation: deg(50).to_radians() + extra, mirror_x }
> ```
> So the writer inverse is:
> ```
> name = doc.blocks.get(br.block).name         // 2
> insert = br.insert                           // 10/20
> sx = br.scale;                               // always ≥ 0
> if br.mirror_x { sy = -br.scale_y; rot = br.rotation - PI; }
> else           { sy =  br.scale_y; rot = br.rotation;      }
> emit: common("INSERT"); 2/name; 10/insert.x; 20/insert.y;
>       41/sx; 42/sy; 50/ rot.to_degrees();
> ```
> Emit 41/42/50 unconditionally (the reader defaults them to 1.0/1.0/0.0, so this
> is safe and keeps the inverse exact). If `doc.blocks.get(br.block)` is None
> (dangling id), skip the entity (don't panic). **Verify against the reader line by
> line — the reader is the source of truth; the formula above is derived from it.**
>
> **Tests (this is where the mirror math is proven):** extend `#[cfg(test)] mod
> tests`. Build a doc that adds a block "CHAIR" (base + a couple of entities) and:
> 1. a plain INSERT of it with a rotation (e.g. 30°) and uniform scale (e.g. 2.0);
> 2. a **mirrored** instance (`mirror_x = true`) with its own rotation.
> Round-trip (`write_dxf` → `read_dxf`) and assert: `doc.blocks` count + the block
> name survive; each imported BlockRef's `block` resolves to CHAIR, and its
> `insert`, `scale`, `scale_y`, `rotation` (within a small epsilon), and `mirror_x`
> match the originals. The mirrored case is the one that catches a wrong inverse.
>
> **Regression:** run the FULL `cargo test -p cad_io`. If any EXISTING test asserted
> the old explode-on-write behaviour (e.g. expecting a BlockRef to come back as
> loose lines), that test encoded the bug — update it to expect a preserved
> BlockRef, and say which you touched. Do NOT weaken block READ tests.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_io         # new INSERT round-trip tests pass; suite green
> ```
>
> **Housekeeping:** commit locally only — **do NOT push** unless owner says so;
> `dokkandar` is **fetch-only**. No `KERNEL_EDITS.md` entry (cad_io). Report back:
> the BLOCKS-section layout, the INSERT inverse (esp. the mirror/rotation handling),
> which existing tests (if any) you updated, and the test results. If the `BlockRef`
> fields differ from the reader decode above, re-anchor and ask the kernel mentor.
>
> **Note (out of scope, do not fix here):** block `param_values` are not carried in
> DXF INSERT (RSM keeps them) — that's the RSM-persistence batch (B8), not this one.

---

*Mentor note: verified — reader BLOCKS + INSERT import is complete and tested
(read_blocks dxf.rs:232, INSERT arm 534-558); only the writer explodes. The
INSERT inverse (mirror_x ↔ negative sy + π rotation) is the correctness crux — the
mirrored round-trip test is the proof. Emitting 41/42/50 unconditionally keeps the
inverse exact against the reader's defaults.*
