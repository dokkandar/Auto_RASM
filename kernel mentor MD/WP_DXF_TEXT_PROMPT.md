# Coding-agent prompt — WP1.8 slice 1: DXF reader TEXT handler

First farzad-report slice. `cad_io/src/dxf.rs` only — collision-free with any
app.rs batch. (Authored by the kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: stop DXF **TEXT** data loss — the writer emits `TEXT` entities but the
> reader has no `TEXT` handler, so every text entity (and every dimension, which
> the writer downgrades to a `TEXT` entity) is silently dropped on import,
> including files this app wrote itself. Farzad Bugs §1, HIGH.
>
> **Read first:** `kernel mentor MD/CODING_INSTRUCTION_PATH.md` → **WP1.8**, and
> `farzad/RUST-AutoRASM_Bugs_Report.md` §1. Work in `cad_io/src/dxf.rs`.
>
> **Scope (this slice ONLY):** add the reader `TEXT` arm. Do NOT touch
> Spline/Hatch writer arms, BlockRef explode, or the DIMENSION entity — those are
> larger, separate follow-on batches (see "Not in scope" below).
>
> **Where:** the reader's `let geom = match kind { … }` (~dxf.rs:374) has arms for
> LINE/CIRCLE/ARC/ELLIPSE/POINT/LWPOLYLINE/INSERT — **no `"TEXT"`**. Add one.
>
> **Mirror the writer exactly** (the `Geom::Text(t)` writer at ~dxf.rs:728-744 is
> the source of truth for the group codes):
> - `10`/`20` → insertion point (`position`). Use `get_f(10)?` / `get_f(20)?`
>   (required; `?` skips the entity if missing, matching the other arms).
> - `40` → text height (`get_f(40)?`, required).
> - `1`  → the text STRING. `get_f`/`get_i` are numeric-only — read code `1` as a
>   String: find the `(1, v)` field and clone `v` (empty string if absent).
> - `50` → rotation in DEGREES → convert `.to_radians()` for the kernel `angle`
>   (default `0.0` if absent; the writer only emits 50 when non-zero).
> - `72` → HAlign: `0`→Left, `1`→Center, `2`→Right (default Left if absent),
>   mapping to `cad_kernel::TextHAlign`.
> Build `Geom::Text(Text { … })`. **Read the `Text` struct in `cad_kernel`** for
> the exact field names/defaults (position, height, text, angle, h_align, and any
> others — default the rest sanely). The surrounding code already attaches the
> common style props (layer/color/linetype/visible parsed at ~358-372), so the arm
> only produces the `Geom`.
>
> **Dimension note (intended, not a bug to fix here):** the writer downgrades
> `Geom::Dimension` to a `TEXT` entity (~dxf.rs:752), so with this handler an
> imported dimension comes back as a **Text** dobject carrying its label — that is
> the correct v1 behaviour (documented interop debt). Do NOT try to reconstruct a
> `Dimension` from TEXT here.
>
> **Test:** extend the existing round-trip tests (`#[cfg(test)] mod tests`,
> `fn round_trip` ~dxf.rs:796). Add a test that builds a doc with a `Text` dobject
> (non-zero angle + a non-Left h_align to exercise 50/72), round-trips it
> (`write_dxf` → `read_dxf`), and asserts the text string, height, position, angle,
> and h_align survive. This is the regression lock farzad's report is missing.
>
> **Not in scope (separate later batches — do NOT start here):** DXF SPLINE
> writer+reader; DXF HATCH writer+reader (the DXF HATCH entity is complex);
> BlockRef INSERT-preserve (stop exploding); the full AutoCAD DIMENSION entity;
> the DXF property gaps (truecolor 420 / lineweight 370 / ltscale 48) and RSM
> hardening. Keep this PR to the TEXT reader arm + its test.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_io         # new TEXT round-trip test passes
> ```
> Runtime (owner may eyeball): draw text (and a dimension), export DXF, re-import
> → the text survives; the dimension returns as a text label (not lost).
>
> **Housekeeping:** commit locally only — **do NOT push** to `origin` unless the
> owner says so; `dokkandar` is **fetch-only, never push**. No `KERNEL_EDITS.md`
> entry (this is `cad_io`, not the parser or tool-state). Report back: the arm
> added, the group-code mapping, and the build/test results. If the `Text` struct
> fields differ from the above, re-anchor and ask the kernel mentor.

---

*Mentor note: statically verified — reader `match kind` (dxf.rs:374) has no TEXT
arm; writer `Geom::Text` (728-744) and the dimension-as-TEXT downgrade (752) are
the group-code source of truth; a `round_trip` test helper already exists (796).
This slice is deliberately small and collision-free (cad_io only) so it can run
alongside the app.rs command-hijack batch.*
