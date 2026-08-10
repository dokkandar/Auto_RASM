# Coding-agent prompt — H0: hatch owns its boundary (baked, non-associative)

`cad_kernel` + `cad_io` + `cad_app`. **The architecture change**, per
`HATCH_ARCHITECTURE_RULING_MENTOR.md` (incl. the 2026-07-17 addendum). Kernel type
change + RSM v8 + pick path → **[LOG]**. (Kernel mentor, review-only — you execute.)

**Status: PARKED (owner deferred again 2026-07-18 — "if it's only hatch/fill, later").
Approved, behaviour-change heads-up given, ready to start on the owner's word. It is
purely hatch/fill-scoped, so nothing else in the queue waits on it.**

**⚠️ app.rs line anchors below were refreshed 2026-07-18 to the current tree (the
factory-port/recorder work shifted app.rs ~+65 lines since the ruling). Kernel anchors
(geom.rs:328/342/349, rsm.rs:75) are unchanged. Still: anchor by SYMBOL, not line.**

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: your own findings doc (`HATCH_ARCHITECTURE_FINDINGS_FOR_MENTOR.md`) is
> **accepted in full** — `Geom::Hatch` has no geometry of its own, and that one fact
> is the root cause of all four owner symptoms. Fix the cause. **Read the ruling doc
> first, including the addendum** — it answers Q1–Q4 and two later questions, and it
> contains one trap that will silently make picking *worse* if you miss it (§A1).
> Anchor by symbol.
>
> **The semantic, stated once so it isn't assumed:** a hatch **bakes** its boundary
> geometry at creation and owns it forever. The original boundary polyline stays an
> **independent dobject**. Moving or editing the original **will not move the fill**;
> deleting it **will not erase the fill**. That is AutoCAD non-associative HATCH, it
> is the opposite of today's behaviour, and it is what the owner ruled.
>
> ---
>
> ## COMMIT 1 — revert the widening. On its own commit, first.
>
> Undo `d084fce` and the `eb4e36c` helper `transform_targets_with_hatch_boundaries`
> **and its four call sites** (`apply_move`, `apply_rotate`, `apply_scale`,
> `apply_mirror`'s in-place branch) back to iterating `self.selection` directly.
>
> **⚠️ Both commits are now on `origin` (pushed 2026-07-18 as part of the B16 backlog
> flush — the ruling's original "local and unpushed, free to drop" premise no longer
> holds).** So this is a **forward revert on public history — NOT a history rewrite.**
> Use `git revert eb4e36c d084fce` (or hand-undo the same lines) to produce a new
> inverse commit on top of HEAD. **Do NOT rebase, reset, drop, or force-push** the
> shared branch — other work (B16, the factory port) sits on top of these commits.
> Nothing needs "un-leaking"; the widening is just interim behaviour that this commit
> supersedes forward, cleanly.
>
> **Leave alone:** the copy branches (`duplicate_dobjects` and its hatch handle-remap
> — the remap dies in commit 2, not here), and `92a5cdf` (B26 perf, unrelated).
>
> Why separate: the tree stops carrying a semantic the owner rejected, and "remove the
> wrong thing" stays reviewable apart from "add the right thing." `KERNEL_EDITS.md`
> entry explaining **why** it's reverted (superseded by the architecture ruling), not
> just that it was — the next reader must not re-derive the widening as a good idea.
> **This commit-1 revert may push** (it's a normal forward commit); commit 2 follows the
> usual local-first / owner-runtime-check gate.
>
> ---
>
> ## COMMIT 2 — the architecture change. Kernel + cad_io + cad_app, together.
>
> **This one cannot be sliced.** The type change breaks compilation until every
> consumer is updated, so all three crates land in **one compile-coherent commit**.
> Keep it to the *minimum* that compiles, passes, and preserves behaviour. **Do not
> add a `Default` impl or a back-compat constructor** that lets a site skip the loops —
> the compiler enumerating every constructor **is the feature here**, don't disarm it.
>
> ### 1. `cad_kernel` — `Hatch` gains owned geometry
>
> `pub struct Hatch` (geom.rs:328) gains the baked loops (e.g.
> `loops: Vec<Vec<Vec2>>`), world-space, outer loop first then holes, same convention
> `resolve_hatch_loops` already produces.
>
> - **`bbox()` (geom.rs:342)** — currently returns `(Vec2::ZERO, Vec2::ZERO)`. Make it
>   real (union of the loop vertices). Kill the doc-comment telling callers to resolve
>   via the Document.
> - **`distance_to_point()` (geom.rs:349)** — currently `INFINITY`. **Return the
>   distance to the nearest baked loop EDGE. It must NOT return `0.0` for interior
>   points.** This is the trap — read §A1 of the ruling before you write it. Same
>   semantic as every other `Geom` (they're all curves; distance is to the stroke).
>   Interior-fill picking is the app's tier-2 job, not this primitive's.
> - **The four transforms** (`translated`/`rotated`/`scaled`/`mirrored`, the documented
>   no-ops at geom.rs:625-630 and :1100) — transform the loops. The no-ops disappear.
> - **`boundary_handles` → rename to `source_handles`.** They are retained as
>   **provenance ONLY**. Write the **HARD INVARIANT** into the struct doc-comment:
>
>   > *Provenance only. Render, hit-test, transform, bbox and DXF path-writing MUST
>   > read the baked loops and MUST NEVER re-resolve these handles. Re-resolving
>   > reintroduces the boundary coupling this type exists to remove.*
>
>   This is the one way the change can rot — a future contributor re-resolving "for
>   freshness." The rename makes the intent unmissable at every use site.
>
> **Reuse `cad_kernel::resolve_hatch_loops` (hatch_resolve.rs:31) as the bake path — do
> NOT write a new one.** It is tested, and it is already shared by the D2 DXF exporter
> and the renderer, so a baked fill is **pixel-identical to what's on screen today**.
> That equivalence is the entire safety argument for this change; a second bake path
> would forfeit it. It keeps taking `(&Hatch, &Document)` — it reads `source_handles`
> at **bake** time, which is exactly when resolving is legitimate.
>
> ### 2. `cad_io` / RSM — v8, with a post-load re-bake
>
> `rsm.rs`: bump `VERSION` (:75) 7 → **8**, add the loops to the geom-7 record
> (write :415-435, read :853-870), and follow the **v7 precedent** — v7 added
> count-prefixed polyline widths gated on `ver >= 7`. Do the same. Add the `// v8:`
> comment to the version log at :63-74. The **writer stays single-format** (AGENTS
> Rule 4 bans writer version branching; a *reader* branch for a shipped format is
> exactly what Rule 4 permits). Update the format doc — line 359 still calls Hatch
> "MVP — boundary handles + pattern code".
>
> **The v≤7 migration — this is the part with a real trap.** Old files carry only
> `{pattern, boundary_handles}`. They **re-bake on load** via `resolve_hatch_loops`,
> reproducing exactly what that file rendered. No data loss, no user action.
>
> > **The re-bake MUST be a post-load pass, after ALL dobjects are read.** A hatch at
> > index 3 can reference a boundary at index 7. **Do not re-bake inline per-entity** —
> > it will appear to work on every fixture you'd naturally write and silently drop
> > loops on real files.
>
> **Landed prerequisite — you can rely on post-load handle uniqueness; do NOT add a
> guard for it.** The re-bake resolves boundaries via `find_by_handle` (first-match),
> so a stale-counter collision could otherwise bind a re-baked hatch to the wrong
> geometry. That hole is **already closed**: `reserve_handles_above` (dobject.rs:139),
> called at the end of `read_rsm` (rsm.rs:626), raises `HANDLE_COUNTER` past every
> loaded top-level handle before any new dobject exists. So handles among
> `doc.dobjects` are unique after load — which is exactly the scope the resolver
> queries. (Mentor-verified, ruling in `FACTORY_PORT_KERNEL_IMPACT_RULING_MENTOR.md`.
> Known LOW gap **FP1**: the counter-raise excludes *block-internal* dobjects — but a
> hatch boundary is never inside a block, so it does not affect this migration. Don't
> work around FP1 here.)
>
> ### 3. `cad_app` — real geometry everywhere
>
> - **`draw_dobject`** — gains a real `Hatch` arm (it currently has none; it *couldn't*
>   have one). **Ghost previews work everywhere in one fix** — symptom #3, across
>   move/rotate/mirror/copy.
> - **`nearest_entity_under` (:20854)** — **keep the two-tier structure; it is already
>   correct.** Tier 1 = indexed min-distance loop, early-returns on any hit (:20874).
>   Tier 2 = the hatch fill fallback (:20875), reached only if tier 1 whiffed. Its own
>   comment already states the rule: *"Boundary-edge clicks already won above."*
>   Changes: **skip `Geom::Hatch` in tier 1** (else a real `distance_to_point` lets the
>   hatch shadow everything drawn on top of it — §A1); tier 2 reads **baked loops**
>   instead of calling `self.resolve_hatch_loops(h)` (:20887) — that call leaves the
>   pick hot path; and tier 2 now accepts **inside the loops OR within `tol_world` of a
>   baked edge**, so a hatch whose original boundary was deleted is still pickable along
>   its own edge. Keep the smallest-bbox-area tiebreak as-is.
> - **`apply_hatch` (:7159)** — bake at construction. It **already resolves the loops**
>   to validate (`loop_count`), so the bake is right there. Keep `stamp_fresh_style`.
> - **The live hatch preview (:7151)** — `let temp = cad_kernel::Hatch { .. }` builds a
>   throwaway hatch and hands it to `render_hatch_fill`. It must bake too. Easy to miss
>   because it's a preview; the compiler will catch it — this note is so you don't
>   "fix" it with a stub.
> - **`duplicate_dobjects`** — the hatch handle-remap becomes **unnecessary**; a copied
>   hatch is self-contained. Delete the remap. (Its documented copy-alone semantic —
>   *"a hatch copied alone still references the original boundary"* — is what this whole
>   change makes obsolete.)
>
> ---
>
> ## SCOPE FENCE — all OUT of this WP. Do not bundle.
>
> Every one of these is genuinely unblocked by the change, and that is exactly why the
> fence matters — this commit is already three crates wide.
>
> - **Associativity.** Out. Baked geometry is the prerequisite for *both* semantics —
>   AutoCAD always stores path data inline; associativity is an *additional* `330` link
>   + re-bake-on-edit. This is the foundation either needs, so building it is **not a
>   fork and creates no rework**. If the owner later wants the fill to follow, it's
>   additive.
> - **Hatch cache redesign / B24 invalidation.** Out. It likely simplifies or becomes
>   unnecessary (no per-frame resolution) — **follow-up, not prerequisite**.
> - **DXF HATCH reader.** Out. Now *possible* (I deferred it in D2 purely because DXF
>   has inline loops and our model had handle refs — that mismatch disappears). Note it
>   as a follow-up win; don't build it.
> - **Hatch-as-cutter (B19b).** Out. Also unblocked (a baked hatch can finally be
>   intersected). Separate WP.
> - **Edge-type baking** (preserving arcs/splines as arcs/splines rather than the
>   tessellation `resolve_hatch_loops` produces). Out. Today's renderer already
>   tessellates at fixed resolution, so baking it changes **nothing** about zoom
>   fidelity — it is not a regression, and DXF stores path data inline the same way.
>
> **Accepted trade-offs — don't re-litigate them in the commit:** each hatch now stores
> its loops (more memory than a handle list — bounded, and it's what DXF does), and the
> loops are baked at tessellation resolution (unchanged from today, per above).
>
> ---
>
> ## Tests
>
> **`cad_kernel`:** real `bbox()` over baked loops; `distance_to_point()` — assert it is
> `> 0` strictly inside the fill and `≈ 0` on an edge (**this is the §A1 guard — it is
> the test that stops the regression**); each of the four transforms actually moves the
> loops (they were no-ops).
>
> **`cad_io` — the two that matter:**
> - **v≤7 → v8 load-bake.** Fixture must place the **hatch at a LOWER index than its
>   boundary** — deliberately. That is the forward reference; a boundary-first fixture
>   passes for the wrong reason and lets an inline re-bake through.
> - **v8 → v8 round-trip: loops read back VERBATIM, not re-baked.** Highest-value test
>   in the WP. A v8 reader that re-bakes silently violates the provenance-only
>   invariant at every file load, and the v≤7 test **cannot** catch it (there, re-baking
>   is the *correct* answer). Make it fail if anyone re-resolves.
>
> **`cad_app`:** a click strictly inside a fill picks the **hatch**; a click on the
> boundary edge picks the **boundary polyline**, not the hatch (the §A1 rule, end to
> end); a hatch whose boundary was deleted still renders **and** is still pickable;
> ghost preview includes the hatch on at least one transform path.
>
> ## Build + verify
>
> ```
> cargo build --release            # 0 errors
> cargo test --workspace           # NOT just the 3 crates — kernel type change;
> cargo test --workspace --release # WP6.1's fixture fallout is the precedent
> ```
>
> Runtime (owner): move the original boundary → **the fill stays put** (the new,
> intended behaviour); erase the boundary → **the fill survives**; rotate/scale/mirror a
> hatch → the fill transforms, and appears in the ghost; click inside a fill → hatch
> selects; click its edge → the polyline selects; open a pre-v8 `.rsm` → renders
> identically to before.
>
> ## Housekeeping
>
> `KERNEL_EDITS.md` entry (kernel type + pick path) for commit 2, plus the commit-1
> revert entry. **Commit locally only — do NOT push** unless the owner says so;
> `dokkandar` is **fetch-only**. This one wants owner runtime-verification before it
> goes near origin.
>
> **Report back:** the field name you landed on; that `distance_to_point` is
> edge-distance and `Geom::Hatch` is skipped in tier 1; that the re-bake is a post-load
> pass and your v≤7 fixture is hatch-before-boundary; the v8-verbatim test; what
> `duplicate_dobjects` and the hatch cache looked like after; and the full test results.
>
> ## STOP and ask the kernel mentor if:
>
> - **You reach for a `Default` impl, a stub, or a back-compat constructor** to make a
>   site compile. That's the compiler telling you about a site that needs a real bake —
>   it's the mechanism working, not an obstacle.
> - **You're tempted to re-resolve `source_handles` anywhere outside the bake** — for
>   freshness, for a cache key, for "just this one path." That is the invariant, and the
>   one failure mode this design has.
> - **The two-tier pick structure fights you**, or you find yourself encoding
>   edge-beats-fill as a distance bias / epsilon / sort key rather than as structure.
>   Read §A1 again first; if it still fights, stop.
> - **The v8 record can't carry the loops without a writer version branch** (Rule 4).
> - **The revert in commit 1 doesn't come out clean** — e.g. `92a5cdf` or later work
>   touched those call sites.
> - **Any consumer needs the Document at render/hit/transform time after this change.**
>   That means the bake is incomplete somewhere; don't paper over it by threading the
>   Document through.
>
> *(Mentor note: verified against the live tree — `Hatch` is handle-only (geom.rs:328),
> `bbox()`→`(0,0)` (342), `distance_to_point()`→`INFINITY` (349); `resolve_hatch_loops`
> (hatch_resolve.rs:31) is tested and already shared by the D2 exporter + renderer; the
> DXF reader has **no** HATCH arm (write-only by design, dxf.rs:1549) → **zero read
> migration**; RSM `VERSION = 7` (rsm.rs:75), reader accepts `<= VERSION` (588), and v7
> itself added a count-prefixed field gated on `ver >= 7` — the precedent for v8. Real
> constructor sites are only **three** — app.rs:7151 (preview temp), app.rs:7159
> (apply_hatch commit), rsm.rs:870 (reader) — the other seven are tests
> (hatch_resolve 195/215/239, dxf 1570/1594/1607, app 25125/25590). The blast radius is
> the type, not the call graph. `nearest_entity_under` (20854) **already** implements
> edge-beats-fill structurally via tier 1's early return at 20874; today it works only
> because `distance_to_point` is `INFINITY`. Making it real without skipping Hatch in
> tier 1 **inverts** that — the fill would shadow everything above it, with green
> tests. That is the single most likely way to get this change wrong.)*
