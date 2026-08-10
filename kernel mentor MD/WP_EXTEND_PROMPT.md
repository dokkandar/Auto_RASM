# Coding-agent prompt — B19a: extend feature gaps (farzad §3, tractable slice)

`cad_kernel/src/trim.rs` (extend_to) + a bit of `cad_app/src/app.rs` (extend
logging). The spline/hatch-cutter parts are DEFERRED to B19b (need new
intersections). (Kernel mentor, review-only — you execute.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: fill the extend feature gaps that don't require new intersection code.
> Farzad Bugs §3. Anchor by symbol.
>
> **Current state:** `extend_to` (trim.rs:448) handles Line/Arc/Wall/Polyline; a
> catch-all (~:576, message "extend: only Line / Arc / Wall are supported in v1")
> swallows EllipseArc, Circle, Ellipse, Spline, Hatch.
>
> **FIX 1 — EllipseArc extend.** Add an `Geom::EllipseArc(ea) =>` arm to `extend_to`
> that extends the arc's sweep to reach the nearest cutter, mirroring the `Arc` arm
> (~:520-560). Mechanism: intersect the arc's underlying **ellipse** with the
> cutters (use the existing `intersect(...)` dispatch), pick the intersection that
> extends the arc on the picked end, and set the new `start_param`/`sweep_param` to
> land there. **First verify the needed intersections exist** — you'll need
> ellipse-vs-{line, arc, circle, ellipse} in the `intersect` dispatch. If
> ellipse↔line (or another common cutter) is MISSING, implement that one straight
> intersection if it's small (a line vs the ellipse implicit is a quadratic), OR if
> it balloons, STOP and report — do NOT half-implement. Reuse the arc arm's
> end-selection + reachability logic.
>
> **FIX 2 — Circle / Ellipse are correctly NOT extendable, but the message lies.**
> A closed Circle/Ellipse genuinely can't be extended (no free end), so keep them as
> errors — but replace the misleading catch-all. Add explicit arms:
> `Geom::Circle(_) => Err("extend: can't extend a closed circle")` and
> `Geom::Ellipse(_) => Err("extend: can't extend a closed ellipse")`. Update the
> remaining catch-all message to name what's now unsupported (Spline/Hatch → B19b):
> `_ => Err("extend: unsupported target type (spline/hatch extend not yet supported)")`.
>
> **FIX 3 — arc/polyline wrong-end pick (soft).** The `at_end` selection uses raw
> pick-to-endpoint distance (Arc ~:535 `pick.dist(e2) < pick.dist(e1)`; Polyline
> ~:465 `pick.dist(end_pt) <= pick.dist(start_pt)`), so a pick near the middle can
> extend the wrong end. Improve it: pick the end the click is nearest **and** on the
> outward side of (e.g. project the pick onto the curve's end tangent and prefer the
> end whose outward extension the pick lies toward). Keep it minimal — if a clean
> improvement isn't obvious, leave the heuristic and just note it; this is the
> softest item.
>
> **FIX 4 — extend debug logging.** `apply_trim_pick` (app.rs) has geometry/
> intersection debug logging; `apply_extend_pick` has little/none. Add parity
> logging (pre-extend geometry, chosen end, cutter hits) via the same `hatch_dbg`/
> `dbg_event!` style used by trim, so an extend session dumps are diagnosable. Pure
> logging — no behavior change.
>
> **Out of scope — DEFERRED to B19b (do NOT do here):**
> - **Spline as a cutter** — `intersect` returns `Vec::new()` for any Spline pair
>   (intersect.rs:61); fixing needs numerical Spline↔X intersection. Separate WP.
> - **Hatch as a cutter** — `intersect` empty for any Hatch pair (intersect.rs:55);
>   needs resolving the hatch boundary loops → polygon-edge intersection. Separate WP.
> - **Polyline interior-segment extend** — currently only first/last segment
>   (trim.rs:465-480); extending interior vertices is a design change, low value.
>
> **Tests (`cad_kernel`):**
> - EllipseArc extend: an elliptical arc whose extended sweep meets a line cutter →
>   the returned arc's sweep now reaches the cutter (endpoint on the line).
> - Circle/Ellipse: `extend_to` on a Circle and an Ellipse → the new explicit `Err`
>   (closed), not the old message.
> - If you touched FIX 3, a case where a mid-ish pick now extends the intended end.
>
> **Build + verify:**
> ```
> cargo build --release        # 0 errors
> cargo test -p cad_kernel     # new extend tests pass; suite green
> cargo test -p cad_app        # green
> ```
> Runtime (owner): extend an elliptical arc to a line → it grows to meet it;
> extend on a full circle → a clean "can't extend a closed circle" message.
>
> **Housekeeping:** the trim.rs changes are `cad_kernel` (no KERNEL_EDITS). The
> extend-logging in app.rs is pure diagnostics (no tool-state behavior change) — a
> KERNEL_EDITS entry is optional; add one only if you change any extend *behavior*
> in app.rs. Commit locally only — **do NOT push** unless the owner says so;
> `dokkandar` is **fetch-only**. Report back: whether EllipseArc extend was feasible
> with existing intersections (or what you had to add), the Circle/Ellipse error
> arms, whether FIX 3 improved the heuristic or was left, and the test results. If
> EllipseArc extend needs more than a small line-ellipse intersection, STOP and ask
> the kernel mentor before expanding scope.
>
> *(Mentor note: verified — extend_to catch-all (trim.rs:576) drops EllipseArc/
> Circle/Ellipse; Circle/Ellipse are correctly unextendable (closed), just mis-
> messaged; EllipseArc is the real feature gap and should be feasible via existing
> ellipse intersections. Spline/Hatch cutters (intersect.rs:55/61 empty stubs) are
> the intersection-heavy part → B19b.)*
