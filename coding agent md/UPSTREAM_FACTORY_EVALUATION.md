# Evaluation — `FOR_UPSTREAM_AGENT.md` (3D_Factory recorder + perf work)

**Reviewer:** coding agent · **Date:** 2026-07-17 · **Branch:** `windows-ui-session-2026-06-20` @ `d221017`
**Source:** `FOR_UPSTREAM_AGENT.md` from `3D_Factory` (fork of the simLUX workspace), 2026-07-16.

**Verdict: ACCEPT the substance. Do NOT follow its §7 procedure as written.**

---

## 1. Verification — I checked their claims against OUR tree, not their fork

I did not take the report on trust. **Every claim I could check was true here — 5/5.**

| Their claim | Status in **our** tree | Evidence |
|---|---|---|
| §1 `selection.contains(&i)` in the draw loop, **4 sites** | ✅ **TRUE** | `app.rs` 30735, 30815, 30872, 31040 — exactly four, all in the CPU draw loop |
| §1 "it appears elsewhere too — grep for the rest" | ✅ **TRUE — 5 more** | 5281, 5344, 7798, 7878, 8016 |
| §2 `ensure_index` sweeps `bbox()` 3× | ✅ **TRUE** | `app.rs:20211-20212` — `auto_cell_size(...)` then `build(...)`, the exact pair |
| §3.1 five modifier states never watched | ✅ **TRUE** | `WatchedState` (`dbg_recorder.rs:594`) has `trim/extend/fillet/chamfer/offset/dist/text_draft/matchprops/align/stretch/break/lengthen/block_def/insert/queued_op` — and **no** `move_state`, `copy_state`, `rotate_state`, `scale_state`, `mirror_state` |
| §3.3 `DbgSnapshot.doc` is a full clone nobody reads | ✅ **TRUE** | `doc: Document` (`dbg_recorder.rs:249`), written by `doc.clone()` at 413, **zero readers** of `.doc` in the module |
| §5.1 `HANDLE_COUNTER` collision | ✅ **TRUE** | `dobject.rs:115` `AtomicU64::new(1)`, `next_handle()` at 117, **no** raise-after-load anywhere; RSM writes `d.handle` (`rsm.rs:344`) and has a `handles_are_preserved` test (1199) |

**Report quality: high, and unusually honest.** It documents its own failures —
a CSR rewrite that was a **34% regression**, a benchmark that read 163 ms when
reality was 397 ms, and an "incremental index" that is **453× on paper and ~0 in
practice**. It parks its own bbox-cache win for a *correctness* reason (a stale
index would yield a wrong bbox, widening a missed `index_dirty` into "geometry
silently disappears") — that is exactly the B24-class reasoning, and it's the
right call. It keeps a known-bug as an `#[ignore]`d failing test rather than
claiming a fix. Treat this author's numbers as credible.

**Epistemic boundary — what I did NOT verify:** that *their fixes* are correct,
clean, or conflict-free. **I have not seen a single line of their diffs** (see
§4). I verified that the **problems** they describe exist here. Those are
different claims.

---

## 2. Calibration — their urgency ranking is NOT ours

Their headline is "#1 is a 900× win, take it first." **Every number in that
report is measured at 1.5M dobjects.** Our owner's session dumps this week show
**3–8 dobjects**, and the 21-second freeze needs ~50k *selected*. At our scale
§1 is invisible. It's still worth taking — it's pure, ~20 lines, and it's a
landmine for any real drawing — but **do not expect to feel it**, and don't let
"900×" set the order.

**The item that matters most for US is their §5.1**, which they rank as a
footnote:

> **§5.1 is a live data-corruption bug at ANY drawing size, and it lands directly
> on the hatch work we just parked.**

`HANDLE_COUNTER` starts at **1 every session**; RSM **preserves** handles. Open a
drawing, draw one object, and it can be handed a handle a loaded object already
owns. Their own note: *"`Hatch.boundary_handles` resolves its boundary BY HANDLE,
so a collision can bind a hatch to the wrong geometry."*

Two consequences we must not miss:

1. **It may be a partial cause of our open "hatch unpickable" issue.** That
   issue's candidate cause (2) is literally *"the hatch doesn't resolve at all —
   plausible after copies"*. A handle collision after a **load** produces exactly
   that signature. **Hypothesis to test, not a claim** — our dumps show small
   unloaded docs, so it can't be the whole story. Worth one deliberate test:
   load an RSM, draw, then hatch.
2. **The parked hatch rework re-bakes v≤7 files on load, resolving handles at
   load time.** Handle integrity at load is a *premise* of that migration. **Fix
   §5.1 before the hatch rework, not after.**

Fix is ~5 lines, additive, no format change:
```rust
pub fn reserve_handles_above(max: Handle) {
    HANDLE_COUNTER.fetch_max(max.saturating_add(1), Ordering::Relaxed);
}
```
called at the end of `read_rsm` with the max loaded handle.

---

## 3. My addition — the worst `contains()` is one they didn't name

They said "grep for the rest." I did. The worst offender is not in the draw loop:

```rust
// app.rs:7876 — `all` sub-command
fn add_all_to_selection(&mut self) -> usize {
    for i in 0..self.doc.dobjects.len() {
        if !self.selection.contains(&i) {   // <-- linear scan, inside a loop over ALL dobjects
```

This is **O(n²) in the document size** with no selection needed to trigger it —
`select all` on 1.5M dobjects is ~1.1×10¹² comparisons (~an hour at their
measured 3 ns). The draw-loop version at least needs a big selection first. It's
a one-shot hang rather than a per-frame one, which is probably why their
frame-time instrumentation never surfaced it. Same fix shape (mask or
`HashSet`), or simply: if the selection is empty, `extend(0..len)` directly.

`add_window_selection` (8016) is the other per-dobject site worth folding in.

---

## 4. ⛔ Their §7 procedure does not run here — blocker

```bash
git remote add factory <this repo>   # <- literally unfilled in the doc
git cherry-pick bf50412
```

- **We have no `factory` remote.** Only `origin` (HSI-Lighting/RUST-AutoRASM) and
  `dokkandar`.
- **All eight commits are unreachable** — `bf50412 f06e976 0bb22a6 5aaa09e
  64cdbc4 27d0ba5 72aca9a 1c5dec5` all return ABSENT from `git cat-file`.
- **The doc never gives the repo URL/path.** ← *ask the owner for this first.*

**And cherry-picking is likely to conflict even once we can fetch:**

- **`bf50412` (§1) collides with today's `92a5cdf`.** My Perf #3/#6 work changed
  the CPU draw loop and the candidate threading in **exactly** the 30735–31040
  region where all four `contains()` sites live, plus the hover-pick block.
- **`f06e976` (§2) overlaps `1c5dec5`** in `spatial.rs` — *they warn about this
  themselves*, and we want `f06e976` but explicitly **not** `1c5dec5`.
- Their fork is "a full copy of the simLUX workspace", not a branch of us — its
  `app.rs` has diverged independently from our ~36k-line file all week.

**Ruling: fetch and READ the diffs, then decide per-commit — cherry-pick only
where the file region is untouched; otherwise reimplement their design by hand.**
Their *designs* are the deliverable; their *commits* may not be portable. A
silently mis-applied `sel_mask` or a differing grid breaks picking **quietly**,
which is the worst failure mode we have.

---

## 5. Recommended structure — 4 phases, reordered from theirs

**Their order is by win size. Mine is by risk, and by instruments-before-claims.**
They say §3.5 (`🐢 SLOW FRAME`) is *"what found §1"*. Taking the perf fixes first
means accepting a 900× claim on faith **with no way to measure it on our own
machine**. Take the measuring tools first — they're zero-risk and they're how we
verify everything after.

| Phase | Content | Why here | Risk |
|---|---|---|---|
| **P0** | **§5.1 handle collision** (~5 lines + un-`#[ignore]` their test) | Data corruption at any size; **blocks the parked hatch rework**; independent of everything else | none — additive |
| **P1** | **Recorder**: §3.1 five modifier states · §3.3 snapshot clone + `selection` field removal · §3.4 counts-only toggle · §3.5 SLOW FRAME · §3.6 INDEX REBUILD | Zero-risk, additive, and **the instruments for P2/P3**. §3.1 alone would have saved most of this week's hatch debugging | none |
| **P2** | **Measure our own baseline** on a real HSI drawing | Establishes whether §1/§2 matter at *our* scale before we touch hot code | none |
| **P3** | **Perf**: §1 `sel_mask` (4 draw sites) + **§3 `add_all_to_selection`** · then §2 `build_auto` | Highest-risk (silent picking breakage); reimplement, don't cherry-pick | low–med |

**Skip entirely** (their own recommendation, and I agree): `1c5dec5` incremental
index (~0 in practice, +24 MB), the bbox cache (correctly parked on a
correctness argument), and the CSR rewrite (a measured 34% regression — *do not
re-try*).

**Owner's call, not ours** — §5.2 (zoom-extents renders a blank screen: every
dobject sub-pixel ⇒ all culled ⇒ `drawn=0`) and §5.4 (`SelDmTm` demotes fast
drags to clicks — "working as specified", but the recorder itself prints "intent
LOST"). Both are **behaviour** changes. §5.3 (undo clones 300 MB/edit) is real
but is a redesign (deltas, not snapshots) — out of scope, log it.

---

## 6. Procedure — per phase

**Prerequisite (blocking):** get the 3D_Factory repo URL/path from the owner;
`git remote add factory <url>`; `git fetch factory`. Nothing below runs without it.

**Per phase, in order:**
1. `git log -p factory/<branch> -1 <sha>` — **read the diff before applying it.**
2. Cherry-pick **only** if the touched region is untouched by us; otherwise
   reimplement the design by hand in our tree.
3. Take **their tests with the code** — non-negotiable for two:
   - `build_auto_matches_auto_cell_size_plus_build` (196 probes; a differing
     index breaks picking **silently**),
   - `known_bug_next_handle_collides_with_a_loaded_handle` (flip from
     `#[ignore]` to passing as P0's proof).
4. Gate: `cargo test --workspace` green · `cargo build --release` 0 errors.
5. **KERNEL_EDITS.md** entry where the command/tool-state path is touched — §3.2
   (per-command timing patches `run_command`, which is re-entrant — their
   by-event-index fix is the subtle part) and §1 (draw/pick path).
6. **One commit per phase**, message crediting `3D_Factory` + the original SHA.
   **Commit locally only — do NOT push.** dokkandar remains **fetch-only**;
   `factory` is **fetch-only** too.
7. Keep their `#[ignore]`d benchmarks (`cargo test -p cad_app -- --ignored
   --nocapture`). They are the only reason two of that author's three
   optimisation guesses got caught instead of shipped.

**STOP and ask if:** a cherry-pick conflicts in the draw loop (P3 vs `92a5cdf`),
or `build_auto` changes any query result (that test must be exact, not
approximate).

---

## 7. Mentor touchpoints

Mostly mechanical, but three items are architecture, not chores:
- **P3 §1** overlaps `92a5cdf` in the draw loop — worth a mentor read of the
  merged result, since silent picking breakage is the failure mode.
- **The bbox cache** — their parking rationale is a `index_dirty`-audit question
  (~58 sites), i.e. the same invalidation surface as B24. Mentor call if we ever
  want the 16.0 → 1.45 ms/frame win.
- **§5.3 undo deltas** — a redesign of an established system. Mentor scope.

---

## 8. Bottom line

Their analysis is **sound and independently confirmed here (5/5)**. Take the
substance. But **invert their order** (instruments → measure → optimise), **fix
§5.1 first** because it corrupts data at any size and blocks the parked hatch
rework, **add `add_all_to_selection`** to their §1 list, and **do not run their
§7** — we can't reach their commits, and the two we most want land on code we
changed today.
