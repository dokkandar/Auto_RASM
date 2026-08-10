# Coding-agent launch prompt — dokkandar 3-change merge

Paste the block below to the RUST-AutoRASM coding agent. It is self-contained and
points at the spec docs in the repo. (Authored by the kernel mentor, review-only —
you execute; I don't edit code or run git.)

---

> You are the coding agent for **RUST-AutoRASM** (`D:\HSI_cad_Rust-AutoRASM`).
> Task: **merge three changes from `dokkandar/Auto_RASM` into our repo** and fix a
> related kernel bug. This is app-layer + one kernel edit; no design/UI decisions
> are open — they're settled in the specs below.
>
> **Read first (in order):**
> 1. `kernel mentor MD/DOKKANDAR_MERGE_SPEC.md` — the authoritative plan (safe
>    merge procedure, §5 decision, per-change reconciliation with our tree).
> 2. `MERGE_HANDOFF_FOR_ORIGIN.md` (from the dokkandar agent — in
>    `C:\Users\hsili\Downloads\Telegram Desktop\`, or copy it into `coding agent
>    md/`) — §4 is the detailed wiring guide (the `duplicate_dobjects` fn body, the
>    per-path xform table, the extension-tracking code, the §4.4 commit fix).
> 3. `kernel mentor MD/CODING_INSTRUCTION_PATH.md` Phase 6 — how these sequence
>    (WP6.1 → WP6.2; WP6.3/WP6.4 independent).
>
> **Anchor by function/type name, not line number** — both the handoff's `app.rs`
> lines and our tree drift.
>
> **Execution plan:**
>
> **0. Preflight.** `git status` must be clean — commit or stash any local work
> before merging (do NOT merge onto a dirty tree). Add the remote if absent
> (`git remote add dokkandar https://github.com/dokkandar/Auto_RASM.git`),
> `git fetch dokkandar`. **The `dokkandar` remote is FETCH-ONLY — never
> `git push dokkandar` (or push to `auto_rasm`) anything.** We only pull their
> changes in. Confirm the three changes are absent in our tip
> (`grep -c duplicate_dobjects cad_app/src/app.rs` → 0) and the merge base is
> `0d07081`.
>
> **1. WP6.1 — §5 kernel fix FIRST (Fix A, decided).** In
> `cad_kernel/src/document.rs::push`: remove BOTH the current-* stamp
> (color/linetype/lineweight) AND the active-layer inheritance — make `push` a pure
> append. Move that stamp + active-layer assignment to the **app-layer fresh-draw
> commit** (the interactive new-object path, `add_dobject`), where "brand-new draw"
> intent is known. **Audit every `Document::push` / `add_dobject` call site**;
> classify each as fresh-draw (stamps) vs derived/loaded (no stamp); default
> anything ambiguous to no-stamp. This must land before step 3.
> *(Log in `KERNEL_EDITS.md`: kernel + command-line adjacent.)*
>
> **2. Merge (SAFE procedure — do NOT skip).** Prefer `git merge dokkandar/main`
> (dokkandar trial-ran it: 0 conflicts, clean release build). **Never resolve
> `app.rs` (or any file) wholesale with `--theirs`/`--ours`** — the last merge
> silently deleted the hatch-copy fix that way. Resolve per hunk: keep ALL our
> rails / command-bar / live-prompt / hatch / specs-rail work AND take their three
> additions. Use `git diff d6e410d...dokkandar/main` as the source of truth, not
> `git log`.
>
> **3. WP6.2 — `duplicate_dobjects` hatch handle remap.** Add the free fn (handoff
> §4.1) and wire ALL SIX copy paths with the per-path xform closure: `apply_copy`,
> `apply_rotate_or_copy`, `apply_scale_or_copy`, `apply_mirror` (keep-original
> branch), `commit_paste`, `generate_array`. **In the `apply_mirror` path, also fix
> the mirror-winding bugs** the mentor flagged (WP1.6 `geom.rs` polyline mirror:
> negate segment bulges — `bulge: -v.bulge`, matching the `Wall` arm; and WP2.3
> ellipse-arc mirror handedness). Do NOT touch the `btr` block-editor explode.
> *(Log in `KERNEL_EDITS.md`.)*
>
> **4. WP6.3 — array memory guard.** Add the two consts + the pre-fill-loop guard
> in `generate_array` (handoff §4.2); surface the "array DROPPED" refusal through
> the status/history channel. *(Log in `KERNEL_EDITS.md`.)*
>
> **5. WP6.4 — extension tracking (EXT/OTRACK) + commit fix.** Add `TrackAnchor` +
> `track_anchor` field + acquire/consume/render (handoff §4.3), AND the §4.4 fix so
> the **committed** point uses the tracked ray. **Two things that bite in our tree:**
> keep the `from_line_end` `1e-6` phantom-index guard (we have more phantom snap
> sources than they do), and apply the `None`-branch tracking to BOTH shadowed
> `click_world` bindings — ideally collapse them into one shared point resolver so
> preview and commit can't diverge. Priority: `osnap > extension-track > CARD > grid
> > raw`. *(Log in `KERNEL_EDITS.md`.)*
>
> **6. Build + verify.**
> ```
> cargo build --release                                   # 0 errors
> grep -c "duplicate_dobjects(&" cad_app/src/app.rs       # MUST be 6
> ```
> Then run the checklist in `DOKKANDAR_MERGE_SPEC.md` §6:
> - Hatch copy (copy / rotate-copy / scale-copy / mirror-keep / Ctrl+V / ARRAY) →
>   fill lands on the copy, original unchanged; hatch copied alone still references
>   the original boundary.
> - §5: current color = red (nothing selected) → copy a default line → copy is NOT
>   re-colored.
> - Mirror a polyline with a bulged segment → arc curves the mirror-image way.
> - Extension tracking: draw A→B, new LINE, hover B, move outward → dashed guide +
>   square → click lands on the ray, not the raw cursor.
> - Absurd array grid → `! array DROPPED …`, doc untouched, no crash.
>
> **7. Do NOT push anywhere.** Commit locally only. **Never push to `dokkandar`/
> `auto_rasm` (fetch-only).** Pushing to our own `origin` is the owner's call per
> the project push cadence — not yours. Update `KERNEL_EDITS.md` with one entry per
> [LOG] step above and refresh `PROJECT_REVIEW.md`. Report back: the merge method
> used, the grep-count, build result, checklist outcomes, and the WP6.1 call-site
> audit summary.
>
> If anything about the safe-merge procedure, the §5 relocation, or a copy path is
> unclear, ask the kernel mentor before resolving it — do not resolve `app.rs`
> wholesale under any circumstance.

---

*Note: this merges the dokkandar changes INTO our repo only. The dokkandar agent
separately handles merging our work into `auto_rasm` and pushing there — that is
their side and does not involve this repo.*
