# Coding-agent prompt — B15: scale-aware tolerance sweep (WP0.2 + G1/G2/G4)

`cad_kernel` (`math.rs`, `intersect.rs`, `fillet.rs`). Fixes silent geometry
failures at large coordinates. (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: several kernel routines compare residuals/denominators against **absolute**
> epsilons that don't scale with coordinate or radius, so at large scale they
> silently drop REAL intersections/fillets (or misclassify a tangent). Propagate the
> scale-relative pattern that `intersect_line_circle` already uses. Anchor by symbol.
>
> **The exemplar to follow (already in the codebase):** `intersect_line_circle`
> (intersect.rs, ~:202) computes `let tol = 1e-6 * r.max(1.0);` and its comment
> (~:187-190) explains this exact bug (an absolute EPS "float error dwarfs EPS" at a
> line lengthened to 1e6). Mirror that.
>
> **WP0.2 — add a shared helper** in `math.rs`:
> ```rust
> /// Scale-relative tolerance: absolute near the origin, proportional at scale.
> /// Use for distance/position comparisons whose rounding grows with `magnitude`.
> #[inline] pub fn scaled_tol(magnitude: f64) -> f64 { 1e-6 * magnitude.max(1.0) }
> ```
> Use it at the sites below (and migrate `intersect_line_circle` to it too, for
> consistency — same value).
>
> **G2 — `intersect_circle_circle`** (intersect.rs:236/239/249). Replace the absolute
> `EPS` in the far / inside / tangent gates with a radius-relative tolerance:
> `let tol = scaled_tol(c1.radius.max(c2.radius));` then `d > r1+r2+tol`,
> `d < (r1-r2).abs()-tol`, `h < tol`. (A TTR-constructed tangency carries rounding
> ~ r·1e-13; the current `h < EPS`=1e-9 misclassifies it as two points at scale.)
>
> **G4 — `solve_fillet` / `piece_intersect`** (fillet.rs):
> - The tangent-point accept tests (~:218-219, `((tp1-center).len()-r).abs() > 1e-6`)
>   → compare against `scaled_tol(r)` instead of the fixed `1e-6`.
> - The loci line/circle-intersection cutoffs (~:145 `denom.abs() < 1e-12`, ~:154/156
>   `1e-9`, ~:163/164/168) are absolute and, for `line_line`, **scale with the
>   segment lengths because un-normalized direction vectors are passed in**.
>   Normalize the direction vectors before the `line_line` denom test so the cutoff
>   is scale-independent (short segments currently read as "no corner").
>
> **G1 — `newton_roots_periodic`** (math.rs:61, the residual gate at ~:84
> `f(t).abs() > 1e-6`) — THE SUBTLE ONE. For the callers (`intersect_circle_ellipse`
> ~:359, `intersect_ellipse_ellipse` ~:384), `f` is a **squared** residual
> (`|P−c|²−r²` / ellipse-implicit), so its magnitude scales with coordinate², and a
> fixed `1e-6` rejects every real root at large scale. Fix by **parameterizing the
> residual tolerance**:
> - Add a `residual_tol: f64` parameter to `newton_roots_periodic`; use it in place
>   of the hardcoded `1e-6` at ~:84. Leave the *step*-convergence test
>   (`step.abs() < 1e-12`, parameter-space) unchanged — it's already scale-free.
> - Each caller passes a scale-relative value. Because `f` is squared-distance-like,
>   the residual tolerance scales with the characteristic length **squared** — pass
>   e.g. `1e-6 * char.powi(2).max(1.0)` where `char` is the operand's characteristic
>   size (circle radius / ellipse semi-major, whichever is larger for the pair).
>   Derive `char` from the actual operands at each call site.
> - Also review the dedup radius (`~:86-90`, merges roots within `1e-4` param
>   distance) — if it drops genuinely-distinct close roots, tighten it; but keep
>   that change minimal unless a test demands it (it's finding G7, mostly B16).
>
> **Out of scope (defer to B16):** G5 arc_chord_length, G6 arc-join wrap, G7 newton
> dedup (beyond the note above), G9 ellipse nearest_param, and the G8 predicates
> (`intersect_line_line` approx_zero, `arc_three_points`) UNLESS a site you're
> already editing is trivially the same fix. Keep B15 to the helper + G1/G2/G4.
>
> **Tests (`cad_kernel`) — the scale tests ARE the spec:** for EACH of circle∩circle
> tangency, circle∩ellipse, and a large-radius fillet, assert the correct result at
> **1×, 1e3×, and 1e6×** coordinate/radius scale:
> - circle∩circle: two r=60 circles at centre-distance ≈ r1+r2 (tangent) → exactly
>   ONE point, at 1× and 1e6× coordinates (today: 1× ok, 1e6× returns 2 or 0).
> - circle∩ellipse: a circle crossing an ellipse near the origin vs at ~1e5 units →
>   the SAME (non-zero) hit count at both scales (today: large scale returns []).
> - fillet: two lines filleted at r=5 near origin AND at 1e6-scale coordinates →
>   both produce a valid fillet arc.
> - **All EXISTING kernel tests must still pass** — the normal-scale behavior must
>   not regress (that's the risk of loosening tolerances).
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_kernel     # new scale tests pass; the full suite stays green
> ```
>
> **Housekeeping:** commit locally only — **do NOT push** unless the owner says so;
> `dokkandar` is **fetch-only**. **No `KERNEL_EDITS.md` entry** (this is `cad_kernel`
> geometry, not the parser/tool-state). Report back: the `scaled_tol` helper, the
> G1 `residual_tol` parameterization + what each caller passes, the G2/G4 sites, and
> the scale-test results (the 1e6× cases are the proof). If the G1 residual-scale
> reasoning (squared → char²) doesn't hold for a caller, STOP and ask the kernel
> mentor — over-loosening the Newton residual would admit false roots.
>
> *(Mentor note: `intersect_line_circle` (intersect.rs:202) already does the right
> thing — this WP generalizes it. G1 is the one to get right: the residual is
> squared-distance, so its tolerance scales with char², not char. The scale tests at
> 1e6× are what prove real roots/fillets are no longer dropped.)*
