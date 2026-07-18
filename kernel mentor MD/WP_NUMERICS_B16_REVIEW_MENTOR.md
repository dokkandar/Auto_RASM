# Kernel-mentor review — B16 numerics (`bdd2319`)

**Re:** coding agent's B16 delivery (`bdd2319`, local, unpushed). **Reviewer:**
kernel/architecture mentor (review-only). I read the committed diff at every fix
site — not the test summary. Verdict below is per-fix.

**Bottom line: FIX 1, 2, 3, 5 are APPROVED as landed. FIX 4a and FIX 4b must be
corrected before this is pushed — as written they REGRESS small-scale geometry, and
the regression is user-reachable. Do NOT push `bdd2319` until FIX 4 is redone.** The
agent's own finding 3 ("no fails-before test for FIX 4a") was the thread that led
here — pulling it unravels a real defect, not just a missing test.

First, the process deserves saying plainly: the revert-per-fix non-vacuity pass, the
empirical residual probing, catching your own script hitting the wrong `for k in 0..4`
and confirming it against the pristine baseline, and the honest "leave the tangency
check and report" call — that is exactly the rigor this batch needed. The FIX 4
problem is not a rigor failure. It's a wrong target, and **I handed you the wrong
target** — see the mea culpa at the end.

---

## APPROVED as landed

**FIX 1 (snap char²).** Correct. `char = a.max(from.dist(el.center))`,
`residual_tol = 1e-6 * (char*char).max(1.0)` — matches G1's shape at intersect.rs:381,
and bounding both factors of the length² product (|E'|≈a AND |E(t)−from|≈anchor
distance) is the right derivation. I verified the classification independently: PER's
dot and TAN's cross are both products of two length vectors → length². The `dedup_tol
= scaled_tol(a)/a` is guarded by the `semi_major() < EPS` early-return. Good.

**FIX 2 (G7 dedup + seeds).** Correct and the doc-comment is excellent — the
world↔param conversion reasoning is exactly right, and it correctly states that
`dedup_tol` is independent of `residual_tol` even when the residual is a fixed `1e-6`
(the ellipse∩ellipse case). Seed phase-shift to `(i+0.5)/n` off the symmetric grid is
the right cheap move. `intersect.rs:409` confirmed: fixed `1e-6` residual retained,
real param-space dedup added. This is the batch's centerpiece and it's sound.

**FIX 3 (G5).** Correct. `f(lo) <= 0.0` closes the exact-`ratio==1` boundary, and the
`theta < 1e-6` floor for the `1−1e-15` near-miss is the right belt-and-braces — an
absolute floor is correct here because θ is a scale-free angle (same convention as the
`1e-13` bisection stop). Good judgment on the floor being absolute.

**FIX 5 (G9).** Correct. Four seeds a quarter-turn off the closed-form `t0`, keep the
global-min foot by `len_sq`. Removes the wrong-local-root class. Proven non-vacuous.

**Findings 1 & 2 — accepted, keep as-is.** FIX 1 binding only for large ellipses (big
residual derivative) is correct physics, honestly reported — it's narrower in reach
than circle∩ellipse but not wrong. `char = a.max(dist)` never diverging observably
from `a` alone is fine: it's cheap, theoretically bounds the distant-anchor case, and
"belt-and-braces that never fires in tested configs" is the right side to err on for a
tolerance. Keep it.

---

## FIX 4a + FIX 4b — CORRECTION REQUIRED (blocks push)

**The defect:** both use `scaled_tol(length_product)` as the degeneracy threshold.
`scaled_tol(m) = 1e-6 * m.max(1.0)`. That `.max(1.0)` **floor** is correct for a G1
residual (where `m` is a radius/coordinate, ≥ O(1) in normal use) but **wrong for a
degeneracy test whose operand — a length product — can legitimately be ≪ 1** (short
segments, small triangles). When the product drops below 1, the floor turns the
threshold into a *fixed absolute* `1e-6` on `denom`/`d` — which is looser than the old
`1e-9` EPS it replaced. So the "scale-relative" fix becomes *more* scale-dependent, in
the wrong direction, exactly in the small-scale regime it was meant to protect.

**Proof (exact arithmetic, two perpendicular equal-length-`L` segments that clearly
cross — `denom = L·L`):**

| L | denom=L² | OLD `<1e-9`→∥ | scaled_tol | NEW→∥ | verdict |
|---|---|---|---|---|---|
| 1e-2 | 1e-4 | no | 1e-6 | no | both correct |
| 1e-3 | 1e-6 | no | 1e-6 | **yes** | **NEW REGRESSION** |
| 3.16e-4 | 1e-7 | no | 1e-6 | **yes** | **NEW REGRESSION** |
| 1e-4 | 1e-8 | no | 1e-6 | **yes** | **NEW REGRESSION** |
| 3.16e-5 | 1e-9 | yes | 1e-6 | yes | both wrong (real G8) |
| 1e-5 | 1e-10 | yes | 1e-6 | yes | both wrong (real G8) |

Two readings from this:

1. **`bdd2319` regresses** every perpendicular segment pair with `L ∈ (3.16e-5, 1e-3]`
   — a clean right-angle crossing now returns *no intersection*. `intersect_line_line`
   is the general Line∩Line dispatch (intersect.rs:12), reached by trim/extend/snap on
   any two segments; `arc_three_points` is called live from the 3-point-arc command
   with user cursor picks (app.rs:17226/17411). Sub-millimetre segments and small
   3-point arcs are ordinary CAD inputs. **Reachable.**
2. **The real G8 line-line failure is `L < 3.16e-5`** (short segments, clean angle —
   `denom` underflows the absolute EPS), and **scaled_tol doesn't fix it either** — it
   fails identically. This is why finding 3 found "no fails-before test": the test was
   aimed at *long lines at shallow angles* (large `denom`, where old code is already
   fine), not *short segments* (small `denom`, the actual bug). Different axis entirely
   — `denom` scales with segment **length**, not coordinate magnitude, so "large
   coordinates" never triggers it.

**The correct form — a bare relative threshold with NO floor** (i.e. test the
dimensionless sine directly):

```rust
// FIX 4a — intersect_line_line
if denom.abs() <= 1e-9 * d1.len() * d2.len() { return vec![]; }
//                 ^ no scaled_tol, no .max(1.0) floor — |denom|/(|d1||d2|) = |sinθ|,
//                   scale-free in BOTH directions (tiny AND huge segments).
```
```rust
// FIX 4b — arc_three_points
if d.abs() <= 1e-9 * e1.len() * e2.len() { return None; }
```

Corrected-form arithmetic (same perpendicular case): threshold `1e-9·L²`, so
`L²  ≤ 1e-9·L²` ⇔ `1 ≤ 1e-9` → never parallel for any `L`. Correct at every scale.
The constant `1e-9` is a dimensionless |sinθ| tolerance chosen to match the prior
EPS's behaviour at unit scale (θ ≈ 1e-9 rad ≈ 2e-4 arcsec — treating that as parallel
is right; a genuine crossing has sinθ = O(1), nowhere near). A named constant
(`PARALLEL_SIN_EPS`) would read better than a bare literal.

**Why this is a correction, not a rewrite:** the delta is deleting `scaled_tol(` and
its floor and writing the length product inline with a bare `1e-9`. `d` in 4b stays
untouched as the circumcenter denominator, exactly as now. FIX 4b's **large-coordinate
collinear test survives** (at coord 1e12 the corrected threshold `1e-9·(1e12)²=1e15` ≫
the cancellation noise `|d|≈0.25`, still → `None` — the G8 fix you proved holds). What
changes is it *also* stops regressing small triangles.

**Tests to add (both now have clean fails-before discriminators — the thing finding 3
said didn't exist):**

- **FIX 4a — the real G8 case:** two perpendicular segments, `L = 1e-5`, crossing
  within both → assert **one** intersection returned. Fails-before against the ORIGINAL
  absolute EPS (`denom=1e-10 < 1e-9` → empty) AND against `bdd2319`'s scaled_tol
  (`1e-10 ≤ 1e-6` → empty). Corrected → returns the crossing.
- **FIX 4a — the regression guard:** two perpendicular segments, `L = 1e-4` → assert
  one intersection. This is the one that fails specifically against `bdd2319`
  (`1e-8 ≤ 1e-6` → empty) and passes both old and corrected — it pins the regression
  so it can't come back.
- **FIX 4b — small clean triangle:** three points forming a right angle with legs
  `1e-4` → assert an arc is built (not `None`). Fails against `bdd2319`.
- **FIX 4b — keep** the large-coordinate collinear test (base 1e12) exactly as-is.

**On finding 3 as you posed it** ("keep FIX 4a as defensive-only, or drop it?") — the
answer is neither: **fix it.** There is a known failing case (short segments), you were
looking one axis away from it, and the current code is a regression rather than a
no-op. Corrected, FIX 4a earns a real fails-before test and stops being defensive-only.

---

## Mea culpa

The WP prompt's FIX 4 test line said *"two long lines at a shallow angle at large
coordinates → intersection found"* and *"three slightly-non-collinear points at large
coordinates."* That framing is **wrong for these two sites** — `denom` and `d` are
built from coordinate *differences* (`a.b − a.a`), so translating geometry far from the
origin doesn't change them; only segment/edge **length** (and, for `arc_three_points`,
cancellation noise) moves them. I pointed you at long-lines/large-coords, which is
where the old code is already fine and where scaled_tol looks correct — so the batch
came back with scaled_tol and no discriminator. The blind spot started in my prompt.
Fixed target above.

---

## Status

- **`bdd2319`:** FIX 1/2/3/5 good; FIX 4a/4b need the no-floor correction + 3 new
  tests. **Local, do NOT push** until that lands (owner runtime check after).
- Workspace was green in debug + release — but green here means "no test exercised the
  regression band," which is the point.
- No dokkandar interaction. Kernel-only, as scoped.

---
---

# ADDENDUM — B16b (G6 arc-join wrap-around), `c4c6372`

**The core is right and well-tested:** `circular_union` moved to `math.rs` as
`pub(crate)` (mentor rec), the `total >= τ` shortcut dropped, both join helpers routed
through it, trim's two call sites updated, trim green. The three fails-before reverts
(wrap-chain, overlap-not-full, non-wrap regression) are all non-vacuous. Good work, and
the wrap-chain bug is genuinely fixed.

**But one correction is required before push — and it's exactly the thing STOP-condition
#3 asked about.** The agent flagged the right suspicious spot ("the gap-finder uses each
interval's own end rather than a running maximum") but tested **one** benign single-nested
config and concluded "safe — nothing to escalate." The instinct was correct; the
verification wasn't. A single hand-picked nested case is not a proof — and the minimal
trigger needs **three** arcs, which a two-arc test structurally cannot reach.

## The bug — `circular_union`'s gap-finder assumes disjoint inputs (proven)

`math.rs::circular_union` finds the origin with **per-interval** end:
`end_i = a[i].0 + a[i].1; if next_start - end_i > eps { gap }`. That is only valid when
intervals are disjoint (trim's split pieces). For **overlapping/nested** intervals —
which join's concentric arcs can be — `end_i` is not the running coverage maximum, so
the finder can report a **false gap inside a covered region**, place the rotation origin
there, and the linear sweep-merge then leaves a **spurious extra interval** (an inner arc
that sorts *before* the wrapped outer interval, which the left-to-right sweep can't reach
back to absorb).

**Verified counterexample** (degrees; I reproduced the shipped algorithm exactly):
outer arc `(0°, 300°)` with **two** inner arcs `(10°, 5°)` and `(20°, 5°)` — all
concentric, true union a single contiguous `[0°, 300°]`:

```
gap found at i=1: end_i=15  next=20  -> origin=17.5  (INSIDE the 0–300 cover: false gap)
merged (rotated): (2.5,5) (342.5,300)   -> merged.len()=2 -> arcs_form_a_chain = FALSE
*** true union is one arc [0,300], but reported as 2 intervals -> JOIN wrongly refuses ***
```

**Why the agent's test passed and this doesn't:** with a *single* inner arc, the finder's
only candidate gaps are outer→inner (negative) and inner→wrap (the real trailing gap), so
it lands on a true gap. A false intermediate gap needs a gap *between two inner arcs* —
i.e. **≥3 arcs**. Two-arc nested tests can't trigger it.

**Reachability:** JOIN of ≥3 concentric arcs (same centre+radius) with 2 nested inside a
third's span — constructible by a user selecting a big arc and two small ones on the same
circle. **Severity: refuse-to-merge, not wrong geometry** — JOIN silently declines a
valid merge. Real, but not corrupting. It is a **pre-existing latent bug in trim's
`circular_union`** (harmless there — disjoint inputs), which this WP's promotion to serve
join's overlapping inputs made live. Not a regression the agent introduced — an exposure
the #3 analysis was meant to catch.

## The fix — running-maximum coverage end (proven)

Track a running `cover_end = max(cover_end, a[i].0 + a[i].1)` and test the next start
against **that**, not per-interval `end_i`. Verified on the same case:

```
gap at i=2: cover_end=300  next=360  origin=330 (uncovered: REAL gap)
merged.len()=1 ; start=0 sweep=300 -> chain = TRUE (correct)
```

**Trim stays green by construction:** for disjoint inputs `cover_end == end_i` at every
step, so the answer is identical — but **re-run trim's suite to confirm**, same guard as
before. If any trim test moves, STOP (it would mean trim feeds an overlapping input I
didn't expect).

## Test to add

- **Nested triple:** outer `(0°, 300°)` + inner `(10°, 5°)` + inner `(20°, 5°)` →
  `arcs_form_a_chain` **true**, `merge_concentric_arcs` → `(0°, 300°)`. Fails-before
  against the shipped per-interval finder (returns 2 intervals → false). This is the
  discriminator the single-nested test couldn't be.
- Keep every existing B16b test.

## Status

- **`c4c6372`:** core good; `circular_union` gap-finder needs the running-max correction
  + the nested-triple test. **Local, do NOT push** until it lands.
- The agent's other reports (homing in math.rs, dropped shortcut, chain-bool mapping,
  no merged-start-angle caller dependency) are all confirmed correct.
