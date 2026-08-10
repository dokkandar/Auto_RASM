# Coding-agent prompt — B3 / WP1.8-2: DXF SPLINE round-trip

`cad_io/src/dxf.rs` only — collision-free with app.rs batches. (Kernel mentor,
review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: implement DXF **SPLINE** round-trip. Currently the writer arm is an empty
> `Geom::Spline(_) => {}` (silent data loss) and the reader has no `"SPLINE"` arm,
> so splines vanish on DXF export/import. Farzad Bugs §1, HIGH.
>
> **Read first:** `kernel mentor MD/EXECUTION_QUEUE.md` (B3), `CODING_INSTRUCTION_PATH.md`
> WP1.8. Anchor by symbol. Scope: SPLINE only — do NOT touch Hatch/BlockRef/Dimension
> arms (later batches).
>
> **Kernel type (read it to confirm):** `cad_kernel` `Spline { degree: usize,
> control_points: Vec<Vec2>, weights: Vec<f64> }` (geom.rs ~:371). The **knot vector
> is IMPLICIT** — clamped/open-uniform, built by `NurbsCurve::new_clamped`.
> Constructors: `Spline::new(degree, control_points, weights)` (asserts
> `weights.len() == control_points.len()` AND `control_points.len() > degree`) and
> `Spline::new_bspline(degree, control_points)` (all weights 1.0). There is no
> `closed` flag (closure = a wrapped control point).
>
> **Because knots are implicit, round-trip only needs degree + control points +
> weights.** The reader reconstructs the clamped-uniform knots itself; it does NOT
> need to preserve arbitrary incoming knot values. (Documented interop behaviour:
> a spline authored elsewhere with a non-uniform knot vector re-fits to
> clamped-uniform on import — acceptable v1, note it in a comment.)
>
> **Writer — implement the `Geom::Spline(s)` arm** (mirror the other writer arms;
> use `common(s, "SPLINE")`, `pair_i`, `pair_f`):
> - `70` flags: `8` (planar) always, `| 4` (rational) if any weight ≠ 1.0.
> - `71` degree = `s.degree`.
> - `73` number of control points = `s.control_points.len()`; `74` = 0 (no fit pts).
> - `72` number of knots = `control_points.len() + degree + 1`; emit that many `40`
>   knot values as a **clamped/open-uniform** vector normalized to [0,1]
>   (`degree+1` leading 0.0s, `degree+1` trailing 1.0s, interior values evenly
>   spaced). This is for external-CAD correctness; our reader ignores them.
> - `41` weight per control point (emit for all control points when rational; for a
>   non-rational spline you may omit 41 entirely).
> - `10`/`20`/`30` per control point, in order.
>
> **Reader — add a `"SPLINE"` arm** in the `let geom = match kind { … }` (the arm
> list currently ends at INSERT after your TEXT addition). DXF interleaves group
> codes, so walk `fields` in order (like the LWPOLYLINE arm does) collecting:
> - `71` → degree (`get_i(71)`).
> - `10`/`20` → control points, paired in order into a `Vec<Vec2>` (a `10` starts a
>   new point, the following `20` completes it — same pairing pattern as LWPOLYLINE).
> - `41` → weights, pushed in order into a `Vec<f64>`.
> - IGNORE `40` (knots) — the kernel derives clamped-uniform knots.
> Then build the Spline defensively (the kernel constructors PANIC on bad input —
> never feed them unchecked file data):
> - if `control_points.len() <= degree` (or degree missing / control_points empty)
>   → `return None` (skip the malformed entity; don't panic).
> - if `weights.len() != control_points.len()` → fall back to
>   `Spline::new_bspline(degree, control_points)` (drop partial/absent weights);
>   otherwise `Spline::new(degree, control_points, weights)`.
> Wrap as `Geom::Spline(...)`. Common style props are attached by the existing
> post-match code.
>
> **Test:** extend `#[cfg(test)] mod tests`. Add a round-trip test for a degree-3
> spline with ≥5 control points AND at least one weight ≠ 1.0 (exercise the
> rational path). Assert `degree`, `control_points` (positions), and `weights`
> survive `write_dxf` → `read_dxf`. Add a second case: a non-rational spline
> (`new_bspline`) round-trips with all weights 1.0.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_io         # new spline round-trip tests pass; suite stays green
> ```
>
> **Housekeeping:** commit locally only — **do NOT push** unless the owner says so;
> `dokkandar` is **fetch-only**. No `KERNEL_EDITS.md` entry (cad_io). Report back:
> the writer group-code layout, the reader's defensive guards, and the test results.
> If the `Spline` fields/constructors differ from the above, re-anchor and ask the
> kernel mentor before guessing (the panic-on-bad-input constructors make the
> defensive guards mandatory).

---

*Mentor note: statically verified — `Spline` uses implicit clamped-uniform knots
(geom.rs:356/371), constructors assert `ctrl.len() > degree` and matching weights,
so the reader MUST guard against malformed DXF or it panics. Round-trip is exact
for our own splines (degree+ctrl+weights); foreign non-uniform knots re-fit to
clamped-uniform (documented v1 interop debt).*
