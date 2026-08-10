# DOKKANDAR MERGE SPEC — wiring 3 changes into RUST-AutoRASM

**Author:** kernel mentor (review-only — this is the instruction set; the coding
agent executes the git + code work). **Date:** 2026-07-15.
**Source handoff:** `MERGE_HANDOFF_FOR_ORIGIN.md` (dokkandar/Auto_RASM agent,
1 file, +248/−51, `cad_app/src/app.rs`). **Companion:**
`CODING_INSTRUCTION_PATH.md` (these land as Phase 6 there).

The handoff's own §4 is an accurate, detailed wiring guide — **read it.** This
spec adds only what a mentor must: verification against *our* tree, reconciliation
with *our* divergent code and my prior findings, the §5 design decision, and a
**safe merge procedure** so change #1 doesn't get deleted a second time.

---

## 1. Verified against our tree (all claims hold)

- `duplicate_dobjects`, `TrackAnchor`/`track_anchor`, `ARRAY_MEM_BUDGET_BYTES`,
  `track_project` → **0 matches** in `cad_app/src`. All three changes are absent —
  nothing to reconcile, only to add.
- All six copy-path wiring targets exist: `commit_paste` (app.rs:14773),
  `apply_copy` (:19521), `apply_rotate_or_copy` (:19565), `apply_scale_or_copy`
  (:19611), `apply_mirror` (:19640), `generate_array` (:20912).
- **§5 bug is real and BROADER than the handoff quoted** — see §4 below.

Trust the handoff's `cad_io`/`cad_kernel` line numbers; **re-anchor its `app.rs`
line numbers by function name** (their app.rs differs from ours).

---

## 2. SAFE MERGE PROCEDURE (read before touching git)

The handoff's §3 is the load-bearing warning: last time, resolving
`cad_app/src/app.rs` wholesale (`git checkout --theirs`) **silently deleted the
hatch-copy fix**. Neither side's `app.rs` is a superset; the trees diverge in both
directions (our command-bar/rails/live-prompt work vs their 3 changes).

**Rules:**
0. **`dokkandar`/`auto_rasm` is FETCH-ONLY — never push to it.** We pull their
   changes in via `git fetch dokkandar`; we do not push anything back. (The
   dokkandar agent merges our work into their repo on their side.) Pushing our own
   `origin` is the owner's call, not the coding agent's.
1. **Confirm the working tree is clean/committed first** (`git status`). Do NOT
   merge onto uncommitted local work — commit or stash it.
2. **Never resolve `app.rs` (or any file) wholesale** with `--theirs`/`--ours`.
   Resolve **per hunk**: keep our rails/command-bar/hatch/spec work AND take their
   3 additions.
3. The base is `0d07081` (our own previous tip), so a real 3-way merge is small —
   dokkandar trial-ran `git merge dokkandar/main` in reverse: **0 conflicts,
   `cargo build --release` 0 errors.** Prefer the merge (Option A) over
   cherry-pick unless we want linear history.
4. Use `git diff d6e410d...dokkandar/main` as the truth of the delta — **not**
   `git log` (our re-apply-as-own-commits workflow makes the log overstate it).
5. **Post-merge gate before declaring done:**
   `grep -c "duplicate_dobjects(&" cad_app/src/app.rs` → **must be 6**. If it's
   not 6, a copy path was dropped in resolution — the exact failure mode from last
   time.

---

## 3. The three changes — wiring + our-tree reconciliations

### Change #1 — `duplicate_dobjects()` hatch handle remap ⭐ [app-layer]
- **What:** add the free fn (handoff §4.1) and route all six copy paths through it
  with the per-path xform closure (table in §4.1). `Hatch` holds
  `boundary_handles` and the kernel's `Geom::translated/rotated/...` are
  deliberate no-ops on Hatch, so without the two-pass old→new remap a copied hatch
  points at the original boundary.
- **Mentor reconciliation with our findings:**
  - `apply_mirror` is one of the six paths **and** is where my **[M-P1] polyline
    mirror bulge** and **[M-P4] ellipse-arc mirror handedness** bugs live. **Fix
    those in the same pass** — the mirror xform closure `|g| g.mirrored(a,b)` will
    exercise exactly the arms that mis-negate winding. (See CODING_INSTRUCTION_PATH
    WP1.6 / WP2.3.)
  - The output of `duplicate_dobjects` is pushed via `Document::push` — which hits
    the §5 stamp bug. **Resolve §5 first or concurrently**, else copies of
    default-styled objects get re-colored on the way in.
- **Do NOT touch** the block-editor sandbox (`btr` explode) per the handoff — it
  has its own handle lifecycle.
- **[LOG]** — this touches copy command behaviour; log in `KERNEL_EDITS.md`.

### Change #2 — array memory-budget guard + APX auto-switch [app-layer]
- **What:** the two consts + the pre-fill-loop guard in `generate_array`
  (handoff §4.2). Graceful "array DROPPED" refusal instead of an OOM force-close;
  auto-switch to APX above the threshold.
- **Mentor reconciliation:** `generate_array` is the same fn my roadmap targets for
  **polar-array construction (P3)** and where the rectangular-only array lives.
  Wire the guard now; it's independent of and compatible with the future polar
  work. The ceiling is computed from `size_of::<DObject>()` at call time — good,
  it tracks the struct. Surface the refusal through the error channel (WP0.4)
  in addition to `history`.
- **[LOG]** — array command behaviour.

### Change #3 — extension tracking (EXT/OTRACK) + draw-commit fix [app-layer]
- **What:** `TrackAnchor` struct + `track_anchor` field + acquire/consume +
  render, and the §4.4 fix so the **committed** point uses the tracked ray
  (handoff §4.3 + §4.4).
- **Mentor reconciliation — two traps that matter MORE in our tree:**
  1. **Keep the `from_line_end` `1e-6` guard.** END hits from phantom sources
     (in-progress polyline, block phantom) carry a `dobject` index relative to
     their own slice (often `Some(0)`), colliding with real `doc.dobjects[0]`. We
     have *added* phantom snap sources since their tree, so this guard is more
     necessary here, not less. This is adjacent to my **[M-P2]** snap-index
     concern — the same "index from the wrong slice" hazard.
  2. **The two shadowed `click_world` bindings (§4.4).** Our command-bar rework
     touched this area; there is a preview/edit `click_world` and a second one that
     shadows it inside the `self.tool != Tool::None` draw branch. Only the first
     got tracking last time, so the extension was previewed then discarded. Apply
     the `None`-branch fix to the **second** binding too. **Better:** collapse the
     two into one shared point resolver — this is exactly the "preview and commit
     must resolve through the same code" refactor my review flagged; if the command
     line is touched again, do the collapse rather than hand-syncing.
- **Snap priority:** `osnap > extension-track > CARD > grid > raw`. This does **not**
  conflict with AGENTS Rule 16 or my snap findings — it's a new consume step, not a
  change to the per-kind query radius. Scope stays line-endpoints-only.
- **[LOG]** — new snap/point-resolution behaviour.

---

## 4. §5 DECISION — the current-specs stamp in `Document::push` [KERNEL, my scope]

dokkandar flagged this; I verified it and it is **broader than they quoted**.
`cad_kernel/src/document.rs::push` (lines ~98–119) stamps **three** current-*
specs, not just color, plus active-layer inheritance:

```
current_color, current_linetype, current_lineweight  (on the "fresh_default" signature)
+ active-layer inheritance when layer == LAYER_ZERO
```

**The defect (confirmed):** `push` infers "brand-new draw" purely from *style
values*. A copy/paste/array/mirror duplicate of an object that is *itself*
fully-default-styled has the identical signature, so it is re-stamped with the
current specs — the original stays ByLayer, the copy changes. Harmless only while
current-* are all ByLayer/Continuous; wrong the moment the user sets a current
color/linetype/lineweight with nothing selected. It is pre-existing (hits any copy
path) and now lands directly on the Change-#1 paths.

**Root-cause read (architecture):** this is UI/session state (`current_*`) leaking
into the kernel document model, which cannot see caller intent. `push` is the
wrong layer to decide "fresh vs derived."

**DECIDED — Fix A (owner, 2026-07-15).** Move the current-specs stamp out of the
kernel:
- **Make `Document::push` dumb** — remove BOTH the current-* stamp (color/linetype/
  lineweight) AND the active-layer inheritance from `push`. It becomes a pure
  append.
- **Apply current-* + active-layer only at the app-layer FRESH-DRAW commit** — i.e.
  the interactive new-object path (`add_dobject` / draw commit), where the intent
  "this is a brand-new object" is known. Co-locate with **WP1.9** (the draw-commit
  undo snapshot goes at the same site).
- **Copy / paste / array / mirror / file-load / block-explode / the
  `duplicate_dobjects` output push via the now-dumb `push` → never stamped**, by
  construction. This is AutoCAD-correct (COPY preserves source properties).

**Call-site audit is required (don't skip):** removing the stamp/inherit from
`push` changes every current caller. Enumerate all `Document::push` (and
`add_dobject`) call sites; classify each as **fresh interactive draw** (gets the
stamp + active-layer at the app layer) vs **derived/loaded** (plain push, no
stamp). Default anything ambiguous to **no stamp**. Verify no non-draw caller
silently relied on `push` doing active-layer inheritance.

**Do NOT ship Change #1 (`duplicate_dobjects`) before WP6.1 lands** — its output
flows through `push` and would be re-stamped otherwise.

---

## 5. Integration into CODING_INSTRUCTION_PATH.md (Phase 6)

Add these WPs; sequence as noted:

| WP | Change | Notes / deps |
|---|---|---|
| WP6.1 | §5 current-specs stamp fix (A or B) | **KERNEL. Do FIRST** — Change #1 depends on it. Pairs with WP1.9. Owner picks A/B. |
| WP6.2 | `duplicate_dobjects` + 6 copy paths | [LOG]. After WP6.1. **Fold WP1.6/WP2.3 mirror-winding fixes into the `apply_mirror` path here.** |
| WP6.3 | Array memory guard + APX switch | [LOG]. Independent; near the polar-array WP in `generate_array`. Route refusal through WP0.4 channel. |
| WP6.4 | Extension tracking + §4.4 commit fix | [LOG]. Keep the `1e-6` phantom guard; fix BOTH `click_world` bindings; ideally collapse to one resolver. |

**Ordering:** WP6.1 → WP6.2 (blocked by it) ; WP6.3 and WP6.4 are independent and
can go anytime. All four are app-layer except WP6.1 (kernel).

---

## 6. Verification checklist (hand back to owner after merge)

```
cargo build --release                                   # 0 errors
grep -c "duplicate_dobjects(&" cad_app/src/app.rs       # == 6
```
- [ ] **Hatch copy:** boundary + hatch → select both → COPY → fill on the copy,
      original unchanged. Repeat for rotate-copy / scale-copy / mirror(keep) /
      Ctrl+V / ARRAY.
- [ ] **Hatch copied alone** still references the original boundary.
- [ ] **§5:** set current color = red (nothing selected) → copy a default-styled
      line → **copy is NOT re-colored** (both stay ByLayer). Confirms the WP6.1 fix.
- [ ] **Mirror winding:** mirror a polyline with a bulged/arc segment → arc curves
      the mirror-image way (WP1.6 folded in).
- [ ] **Extension tracking:** draw A→B; new LINE; hover B; move outward → green
      dashed guide + square → click **lands on the ray**, not the raw cursor.
- [ ] **Array guard:** absurd grid → `! array DROPPED …`, doc untouched, no crash.

---

## 7. Reference docs from dokkandar (for the coding agent, not me)

Per handoff §7: `SHAPE_DRAFTING_AND_DOBJECT_CREATION.md`,
`COMMAND_LINE_AND_MOUSE_RULES.md` (**overlaps our command-bar rework — reconcile,
don't adopt**), `PLINE_COMMAND_GUIDE.md` (pre-dates our PLINE pass — reference
only). All cite their tree's line numbers — anchor by symbol.

---

*Mentor note: I ran read-only greps/reads only — no git, no edits, nothing staged.
The owner still owes one decision: §5 fix strategy A vs B (WP6.1). Everything else
is ready for the coding agent to execute against this spec + the handoff's §4.*
