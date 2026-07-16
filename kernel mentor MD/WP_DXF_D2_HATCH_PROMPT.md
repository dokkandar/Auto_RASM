# Coding-agent prompt — D2: write DXF HATCH entities (SOLID v1)

`cad_kernel` (small resolver) + `cad_io/src/dxf.rs` (writer). Approved by the
kernel mentor (`DXF_INTEROP_RULING_MENTOR.md`, v1 = boundary loops + SOLID).
(Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: the DXF writer drops all hatches (`Geom::Hatch(_) => {}`, dxf.rs:792) — so
> hatches vanish on save. Write real DXF `HATCH` entities so they appear when the
> file is opened elsewhere (AutoCAD/LibreCAD). Farzad §1 / interop #2B. **Scope:
> WRITE-side, SOLID fill v1.** Named patterns (ANSI31…) and a HATCH *reader* are
> deferred (see "out of scope").
>
> **Read first:** `kernel mentor MD/DXF_INTEROP_RULING_MENTOR.md`.
>
> **The core problem — loop resolution.** The kernel `Hatch` (geom.rs:328) stores
> only `boundary_handles: Vec<Handle>` + `pattern` — NOT vertices. To write a HATCH
> you need the resolved boundary **loops** (closed polygons). `cad_app` already does
> this in `resolve_hatch_loops` (it resolves each handle → the boundary dobject →
> tessellates closed Polyline/Circle/Ellipse/closed-Spline into a `Vec<Vec2>`).
> `cad_io` has no such thing.
>
> **Architecture decision (mentor-ruled): put the resolver in the KERNEL, shared —
> do NOT duplicate cad_app's logic into cad_io.**
> - Add a kernel function, e.g. `pub fn resolve_hatch_loops(hatch: &Hatch, doc:
>   &Document) -> Vec<Vec<Vec2>>` (in `cad_kernel`, near `Hatch` or on `Document`),
>   **mirroring cad_app's `resolve_hatch_loops` exactly** (same handle→dobject
>   lookup, same tessellation of closed Polyline/Circle/Ellipse/closed-Spline, same
>   skip-unresolvable-handle behavior). Reuse the kernel's existing sampling
>   (`Spline::tessellate`, circle/arc/ellipse sampling, polyline explode).
> - **Then migrate cad_app to call the kernel version** (delete its duplicate) so
>   the two can't diverge — the render path and the DXF path MUST resolve loops
>   identically. If that migration balloons (cad_app's version has app-only
>   concerns), at MINIMUM add the kernel helper + a `TODO: consolidate cad_app`
>   comment and tell the mentor — but prefer the migration.
> - This is `cad_kernel` geometry (NOT the parser/tool-state), so **no
>   `KERNEL_EDITS.md` entry** is needed.
>
> **Writer — replace `Geom::Hatch(_) => {}`** (dxf.rs:792) with a real `HATCH`.
> Because D1 now threads a per-entity handle + `330` owner + `100` markers through
> `write_entity`, the HATCH arm MUST follow that same pattern (use the same
> `common(...)`/handle/owner machinery the other arms now use). Emit an AcDb HATCH
> with **polyline boundary paths + SOLID fill**:
> - `common(...)` (handle `5`, `330` owner, layer `8`), then `100 AcDbHatch`.
> - `10/20/30` elevation point `0,0,0`; `210/220/230` extrusion `0,0,1`.
> - `2` pattern name = `SOLID`; `70` solid-fill flag = `1`; `71` associativity = `0`.
> - `91` = number of boundary loops. For EACH loop from `resolve_hatch_loops`:
>   - `92` boundary-path-type flag = `2` (polyline bit) `| 1` if it's the external
>     loop (first loop) — a plain closed polyline path.
>   - `72` has-bulge = `0`; `73` is-closed = `1`.
>   - `93` = number of vertices; then `10/20` per vertex (drop the duplicate closing
>     vertex if `resolve_hatch_loops` repeats the first).
>   - `97` = 0 (source boundary object count — fine at 0 for a standalone path).
> - `75` hatch style = `1` (odd-parity/normal — matches our even-odd hole model);
>   `76` pattern type = `1` (predefined); `98` seed-point count = `0`.
> - Skip a hatch whose `resolve_hatch_loops` returns empty (write nothing, as today).
>
> **Works inside blocks too:** because this is in `write_entity`, a hatch inside a
> block def is written via the same path — good. Resolution uses the whole `doc`
> (boundary handles may reference dobjects outside the block; that's the existing
> model — don't change it).
>
> **Tests (`cad_io`):** build a doc with a closed boundary (e.g. a rectangle
> polyline) + a `Hatch` referencing it; assert `write_dxf` output now contains a
> `HATCH` entity with `2\nSOLID`, `91` loop count, and the boundary `10/20` vertices.
> Add a 2-loop case (outer + hole) asserting `91 = 2`. **`cargo test -p cad_io` must
> stay green** (the reader still has no HATCH arm — a written HATCH is simply not
> read back; that's expected for this write-only slice). If you migrated cad_app,
> run `cargo test -p cad_app` too.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_io         # new HATCH-write tests pass; suite green
> cargo test -p cad_kernel     # if you added the resolver there
> ```
> Owner runtime: draw a closed boundary, hatch it (SOLID), save DXF, open in
> AutoCAD/LibreCAD → the fill appears.
>
> **Out of scope (do NOT do here):**
> - **Named/line patterns** (ANSI31 etc.) — SOLID only for v1; pattern-def emission
>   (`75/76` pattern data lines) is a follow-up.
> - **A HATCH *reader*** — reading a DXF HATCH back into our handle-based `Hatch`
>   model is a representation mismatch (DXF has inline loops; our model references
>   boundary dobjects by handle) and needs its own design. Note it; don't build it.
> - `Geom::Dimension` (D3), any other arm.
>
> **Housekeeping:** commit locally only — **do NOT push** unless the owner says so;
> `dokkandar` is **fetch-only, never push**. No `KERNEL_EDITS.md` entry (cad_kernel
> geometry + cad_io). Report back: where the resolver landed (kernel) + whether you
> migrated cad_app, the HATCH group-code layout, that both suites stayed green, and
> the SOLID-v1 / write-only / no-pattern scope. If cad_app migration or the DXF
> HATCH structure is unclear, STOP and ask the kernel mentor.
>
> **Note for the owner's actual symptom:** a hatch missing from a *saved block* also
> needs **A1** (the hatch was hidden and never selected INTO the block at define
> time) — D2 alone (write-side) won't put a hatch into a block that never contained
> it. A1 is a separate cad_app item.

---

*Mentor note: verified — kernel `Hatch` (geom.rs:328) is handle-only (`bbox`/
`distance_to_point` = ZERO/INFINITY by design), so loop resolution must come from
the Document; it currently lives ONLY in cad_app. Ruling: extract to the kernel,
share it (render + DXF must agree), migrate cad_app. D1's handle/`100`/`330` scheme
means the HATCH arm plugs into `write_entity`'s per-entity machinery. Write-only,
SOLID v1; reader + patterns deferred.*
