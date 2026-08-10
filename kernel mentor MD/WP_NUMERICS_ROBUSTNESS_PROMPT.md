# Coding-agent prompt — B16: kernel numerical robustness (G5, G7, G8, G9 + snap char²)

`cad_kernel` only. The tail of B15's tolerance sweep + the Newton-family seeding /
dedup issues. **Zero overlap with the parked H0 hatch work.** Kernel numerics →
**[LOG]**. (Kernel mentor, review-only — you execute.)

**G6 (concentric arc-join wrap-around) is deliberately NOT in this batch** — see the
fence at the bottom.

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: five kernel numerics findings, all in `cad_kernel`, all in the same family as
> **B15** (`8e3120a`, pushed, owner-verified). B15 established the convention and the
> reasoning; this finishes the job. Two of the five are marked `TODO(B16)` in the tree
> **by you** — B15 deliberately left them out of its reviewed scope. Anchor by symbol.
>
> **Re-read B15's own doc-comment before you start** — `newton_roots_periodic`
> (math.rs:78-85) already spells out the rule you're applying:
>
> > *`residual_tol` … MUST match the UNITS/SCALE of `f`: for a squared-distance
> > residual pass `1e-6 · char²`; for a DIMENSIONLESS residual pass a fixed `1e-6` —
> > scaling a dimensionless residual by char² would over-loosen it and admit false
> > roots.*
>
> **That distinction is the whole batch.** B15's sharpest call was recognising that
> `intersect.rs:409` (ellipse∩ellipse) is **correctly** left at a fixed `1e-6` because
> its residual is a dimensionless implicit. Not every `1e-6` is a bug. **Classify each
> residual before you touch it**, and if one doesn't fit either category, stop and ask.
>
> ---
>
> ## FIX 1 (snap char²) — `per_to_ellipse` + `tan_to_ellipse`. Your own TODOs.
>
> `snap.rs:895 per_to_ellipse` (residual at **:919**) and `snap.rs:948 tan_to_ellipse`
> (residual at **:971**). Both pass a fixed `1e-6` with your comment saying it's a
> length² residual with the same scale bug as G1, kept fixed to stay inside B15's
> reviewed scope. **Correct on both counts. Now fix them.** Verify the classification
> yourself rather than taking mine:
>
> - PER: `f(t) = (E(t) − from) · E'(t)` — a dot of two **length** vectors → length².
> - TAN: `f(t) = (from − E(t)) × E'(t)` — a cross of two **length** vectors → length².
>
> Both scale with coordinate², so both take `1e-6 · char²`, matching G1's shape at
> `intersect.rs:381` (`1e-6 * (char * char).max(1.0)`).
>
> **The part worth thinking about — what `char` is here.** The obvious answer
> (`semi_major`) is **wrong, or at least incomplete**: the residual is a product of
> **two** magnitudes, `|E(t) − from|` **and** `|E'(t)|`. `|E'|` scales with the ellipse
> (`~a`), but `|E(t) − from|` scales with **how far the anchor is from the ellipse** —
> and `from` is a user click, which can be arbitrarily far away. A tiny ellipse picked
> from a distant anchor under-scales `char` if you only look at `a`, and the residual
> check then rejects real feet/tangents — the exact G1 failure, just reached from the
> other direction.
>
> **So `char` must bound both factors** — e.g. `a.max(from.dist(el.center))`. Derive it
> yourself and **say in your report what you chose and why**; if your derivation
> disagrees with mine, I want the argument, not compliance.
>
> Delete both `TODO(B16)` comments when done — but keep a short note recording that
> the residual is length²-scaled **and why**, so the next reader doesn't "simplify" it
> back to a constant. (Leave `tan_to_ellipse_arc` / `per_to_ellipse_arc` alone — they
> delegate.)
>
> ## FIX 2 (G7) — `newton_roots_periodic` dedup: **the same bug in a different guise.**
>
> `math.rs:86`, dedup at **:114-119** — roots within `1e-4` **param** distance are
> merged as duplicates.
>
> **Here is the insight that makes this one click:** an absolute tolerance in
> *parameter* space **is** a scale-dependent tolerance in *world* space. On the ellipse,
> world separation ≈ `|E'(t)| · Δt ≈ a · Δt`. So at `a = 1e6`, `1e-4` rad ≈ **100 world
> units** — two genuinely distinct roots 100 units apart get silently merged into one.
> That is **G7 and G1 as the same defect**: a fixed epsilon compared against a quantity
> that scales with the drawing.
>
> **Fix: let the caller supply the dedup tolerance**, as B15 did for `residual_tol` —
> same reasoning, same shape. Add a `dedup_tol` parameter (param-space, so the function
> stays generic over `f` and needs no geometry). Each call site converts a desired
> **world** tolerance into param space by dividing by the curve's characteristic
> derivative magnitude (≈ `a`): roughly `scaled_tol(char) / char`. Update the
> doc-comment in the same voice as the `residual_tol` paragraph — that comment is why
> this batch is easy, so pay it forward.
>
> **Do NOT just tighten `1e-4` to float precision.** Two seeds legitimately converging
> on the *same* root land ~1e-9 apart, and a float-precision dedup would emit both —
> trading a merge bug for a duplicate-root bug. The tolerance must track world scale,
> not shrink.
>
> Call sites: `intersect.rs:382`, `intersect.rs:409`, `snap.rs:919`, `snap.rs:971`.
> **Note `intersect.rs:409` (ellipse∩ellipse) needs a real param-space dedup value even
> though its *residual* is correctly fixed** — the two parameters are independent, and
> conflating them is the easy mistake here.
>
> **Seeds (the second half of G7):** 8 fixed seeds can miss a **tangent (double) root**,
> where `f = f' = 0` and Newton stalls (`fd.abs() < EPS` → `break`, :99). Raising the
> seed count is nearly free per the function's own doc-comment. Raise it, and/or perturb
> the seed phase off the exact `i/n · τ` grid — symmetric geometry puts stationary points
> exactly *on* those seeds, which is the worst case. **If a proper `f = f' = 0` tangency
> check turns out to be more than a small local change, leave it and report** — the
> seed fix is the cheap 80%, and tangency deserves its own scrutiny.
>
> ## FIX 3 (G5) — `arc_chord_length` bogus giant arc. One-line guard.
>
> `construct.rs:180`, guard at **:200** — `if f(lo) < 0.0 { return None; }`. At
> `ratio == 1` (chord ≈ arc length, i.e. a straight line), `f(lo) == 0.0` **slips
> through** the strict `<`; bisection then drives `theta → 0` and `radius =
> arc_length / theta` explodes to ~1e10. A degenerate straight line silently becomes a
> vast bogus arc.
>
> **Fix: reject `f(lo) <= 0.0`.** The comment right above it (*"If chord ≈ length the
> answer is θ → 0, which is a degenerate straight line. Treat it as no arc"*) already
> states the intent — the code just misses the boundary case by one comparison. Consider
> also bounding the resulting `theta`/`radius` as a belt-and-braces guard against the
> near-miss `ratio = 1 − 1e-15`, which is the same explosion one ULP away.
>
> ## FIX 4 (G8) — relative tolerance for parallel/collinear tests.
>
> Two absolute-`EPS` sites where the compared quantity is a **product** of lengths, so
> the threshold has to scale with the operands. B15's Theme 1, last two sites:
>
> - **`intersect_line_line` (intersect.rs:164)** — `if approx_zero(denom)` (:168), where
>   `denom = d1.cross(d2)`. A cross of two direction vectors scales with
>   `|d1|·|d2|·sin θ`. Two long, genuinely-intersecting lines at a small angle produce a
>   `denom` **below absolute EPS** → declared parallel → **the intersection silently
>   vanishes**. Compare against a tolerance built from `d1.len() * d2.len()` instead.
> - **`arc_three_points` (construct.rs:84)** — `if d.abs() < EPS` (:89), where `d` is
>   **twice the signed triangle area**. Area scales with length², so three well-separated
>   points that are only *slightly* non-collinear at large coordinates are declared
>   collinear → `None` → the arc silently fails to construct. Scale against the triangle's
>   own edge lengths.
>
> Both are **sin/area ≈ 0** tests, which is the classic false-degenerate. Route them
> through the `scaled_tol` convention rather than hand-rolling a constant.
>
> ## FIX 5 (G9) — `Ellipse::nearest_param` wrong local root.
>
> `geom.rs:1365-1387`. Newton from a **single** seed on a function with up to **4**
> stationary points → can converge to a local, not global, nearest param. It's used to
> map trim/intersection hits onto parameters (`trim.rs:284,344,612`, `intersect.rs:95`),
> so a wrong root means **a trim cuts at the wrong place** — silent wrong geometry, no
> error. It's rated LOW only because the seed is usually good enough, not because the
> failure is mild.
>
> **Fix: seed from multiple candidates (at minimum `t` and `t + π`) and keep the one
> whose point is genuinely closest to the query.** Cheap and it removes the whole class.
> The finding also floats a bracketed solve for on-curve hit mapping — **out of scope
> here**; multi-seed first, and if you find a case multi-seed can't fix, report it
> rather than escalating unilaterally.
>
> **Watch for a `nearest_param` ↔ `newton_roots_periodic` interaction:** FIX 5's
> callers include `per_to_ellipse_arc` (snap.rs:931), which maps FIX 1's feet back to
> params. Both change in this batch. Land them in an order where you can tell which one
> moved a test.
>
> ---
>
> ## Tests (`cad_kernel`)
>
> **The scale tests are the point of this batch — each fix needs a case that FAILS
> before it.** B15's precedent: a test that only passes at unit scale proves nothing
> about a scale bug. Put the geometry at large coordinates / large radii.
>
> - **FIX 1:** a PER foot and a TAN point on an ellipse at large coordinates (and one
>   with a *distant anchor on a small ellipse* — the case a `semi_major`-only `char`
>   gets wrong). Both must be found; assert they're geometrically correct
>   (`(E(t) − from) · E'(t) ≈ 0` / cross ≈ 0), not merely non-empty.
> - **FIX 2:** two distinct roots on a large ellipse, separated by **more than** the
>   world tolerance but **less than** `1e-4` in param space → both survive. Plus the
>   converse: two seeds converging on **one** root still dedup to one (the
>   duplicate-root guard). Both directions, or the fix isn't pinned.
> - **FIX 3:** `arc_chord_length` with `chord == arc_length` → `None`, not a 1e10-radius
>   arc. Add the near-miss (`ratio = 1 − 1e-15`) too.
> - **FIX 4:** two long lines at a shallow angle at large coordinates → intersection
>   **found**; three slightly-non-collinear points at large coordinates → arc **built**.
>   Keep the genuinely-parallel / genuinely-collinear negatives passing.
> - **FIX 5:** a query point where the near seed converges to the wrong stationary point
>   → correct global nearest returned. If you can't construct that case, **say so in the
>   report** — don't ship a test that passes vacuously.
>
> ## Build + verify
>
> ```
> cargo build --release
> cargo test --workspace           # kernel numerics ripple; don't scope to cad_kernel
> cargo test --workspace --release
> ```
>
> Runtime (owner): PER and TAN snaps on ellipses still land correctly at normal drawing
> scale (the regression risk — these fixes must not disturb the everyday case); a
> tangent/perpendicular snap on a **large-coordinate** ellipse now works where it may
> have silently found nothing; trim against an ellipse still cuts at the picked point.
>
> ## SCOPE FENCE
>
> - **G6 (concentric arc-join wrap-around, `join.rs:265-302`) is OUT** — 350°→370° and
>   10°→30° never merge. It's a genuine bug, but it's **algorithmic, not numerical**:
>   the fix reuses `circular_union`'s gap-rotation strategy (trim.rs) for both the chain
>   test and the merge. Different kind of change, different review. Tracked as **B16b**.
> - **B20 (selection outline-only) is OUT** and stays deferred — `distance_to_point` is
>   shared by selection / snap / trim-pick and needs a selection-specific fn, not a
>   tolerance tweak.
> - **Anything in `cad_app` / `cad_io` is OUT.** This batch is `cad_kernel` only. That's
>   also what keeps it clear of the parked **H0** hatch work.
>
> ## Housekeeping
>
> `KERNEL_EDITS.md` entry (kernel numerics — snap residuals, Newton dedup/seeds,
> construct guards, ellipse nearest_param). Commit locally only — **do NOT push** unless
> the owner says so; `dokkandar` is **fetch-only**.
>
> **Report back:** the `char` you derived for FIX 1 **and the reasoning**; how you
> converted world → param tolerance for the FIX 2 dedup, and what you did about seeds
> (incl. whether you attempted the tangency check); confirmation that `intersect.rs:409`
> keeps its **fixed** `1e-6` residual while getting a real dedup value; and the test
> results with explicit before/after on the scale tests.
>
> ## STOP and ask the kernel mentor if:
>
> - **A residual doesn't cleanly classify** as length²-scaled or dimensionless. That
>   ambiguity is exactly what B15's ellipse∩ellipse call turned on, and guessing wrong
>   is silent.
> - **Tightening the FIX 2 dedup produces duplicate roots** in any existing test. That
>   means the world→param conversion is off, not that the test is wrong.
> - **An existing test starts failing.** Do NOT adjust its tolerance to make it pass —
>   that's the failure mode this entire batch exists to fix. A B15-era test failing here
>   is real information.
> - **FIX 5's multi-seed changes a trim result** anywhere. That's the wrong-root bug
>   being fixed — or a new one — and I want to see which before it lands.
>
> *(Mentor note: verified against the live tree — snap.rs:919/971 both pass a fixed
> `1e-6` and both carry YOUR `TODO(B16)` marker saying it's a length² residual; PER's
> `f` is a dot and TAN's is a cross, both of two length vectors → length², so both
> classify. `newton_roots_periodic` (math.rs:86) dedups at a hard `1e-4` param (114-119)
> across all four call sites, and its B15 doc-comment (78-85) already states the
> units/scale rule this batch applies. `construct.rs:200` is `f(lo) < 0.0` — strict, so
> `ratio == 1` → `f(lo) == 0.0` slips through → `radius = arc_length / θ→0` explodes;
> the comment above it already describes the intended behaviour. `intersect.rs:168`
> `approx_zero(denom)` on a cross of two direction vectors, and `construct.rs:89`
> `d.abs() < EPS` on twice-signed-area — both absolute EPS against
> length-product-scaled quantities, both false-degenerate at scale. `intersect.rs:409`
> stays fixed at `1e-6` per B15's ruling: dimensionless implicit residual.)*
