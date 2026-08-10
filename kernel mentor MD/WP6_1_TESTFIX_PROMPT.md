# Coding-agent prompt — WP6.1 follow-up: stale test fixtures from the pure-append push

Small correctness/hygiene fix. The failing `cad_io` test is NOT a DXF bug — it is
fallout from WP6.1 (which made `Document::push` a pure append), and the WP6.1
test-update pass missed it. (Authored by the kernel mentor, review-only — you
execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: fix the test(s) left red by WP6.1 (the §5 fix that made `Document::push` a
> **pure append** — no active-layer / current-specs inheritance). One is already
> known; sweep for any others.
>
> **Do NOT change `Document::push`** — the pure-append behaviour is correct and
> owner-decided (copies must not be re-stamped). **Do NOT change the DXF
> layer-table read/write logic** — it is fine; only a test FIXTURE is stale.
>
> **1. Fix `layer_round_trip_preserves_name_and_color`** (`cad_io/src/dxf.rs`
> ~:1075). Root cause: the fixture does
> ```rust
> doc.layers.active = walls;
> doc.push(Circle { center: Vec2::ZERO, radius: 5.0 }.into());
> ```
> and relied on `push` putting the circle on the active WALLS layer. Post-WP6.1
> `push` no longer inherits the active layer, so the circle stays on layer 0, WALLS
> is unreferenced (not written to the DXF layer table), and the test fails. Fix the
> FIXTURE to place the dobject on WALLS explicitly (same pattern WP6.1 used for the
> three cad_kernel tests it updated), e.g.:
> ```rust
> let mut circ: DObject = Circle { center: Vec2::ZERO, radius: 5.0 }.into();
> circ.style.layer = walls;
> doc.push(circ);
> ```
> Then the circle references WALLS → WALLS round-trips → both assertions hold.
> **If it still fails after the fixture fix, the DXF layer round-trip has a REAL
> bug — stop and report it (do not paper over it).**
>
> **2. Sweep the WHOLE workspace for the same stale assumption.** WP6.1 updated the
> cad_kernel tests but missed this cad_io one, so `cargo test` has not been green
> workspace-wide since WP6.1. Run the full suite (all crates), not just one:
> ```
> cargo test --workspace
> ```
> For EVERY failure caused by the pure-append push (a test that sets
> `layers.active` and/or `current_color/current_linetype/current_lineweight` then
> `push`es a default-styled dobject and asserts the layer/colour/linetype was
> inherited), fix the FIXTURE the same way — set the dobject's `style` fields
> explicitly before `push`. Do NOT weaken any assertion; make the fixture express
> the intent directly. List each test you touched.
>
> **3. Confirm green.**
> ```
> cargo build --release        # 0 errors
> cargo test --workspace       # ALL green (report the pass count per crate)
> ```
> If any remaining failure is NOT a push-inheritance fixture issue (i.e. a genuine
> logic bug), do NOT fix it in this batch — report it separately so the kernel
> mentor can scope it.
>
> **Housekeeping:** commit locally only — **do NOT push** to `origin` unless the
> owner says so; `dokkandar` is **fetch-only, never push**. No `KERNEL_EDITS.md`
> entry (test fixtures, not parser/tool-state). Report back: which tests you fixed,
> the workspace test result (per-crate pass counts), and whether the DXF layer
> round-trip passed on fixture alone (confirming no real DXF bug).
>
> **Context:** this closes the gap the kernel mentor flagged — the WP6.1 call-site
> audit covered production `push` callers but the TEST fixtures that relied on the
> old inheritance were only partly updated. This makes the suite honest again so it
> can catch future regressions.

---

*Mentor note: verified — `Document::push` is a pure append (document.rs); the
dxf test fixture (dxf.rs:1075) relies on the removed active-layer inheritance, so
it's a stale fixture, not a DXF bug. The workspace-wide `cargo test` is the
definitive sweep for any others.*
