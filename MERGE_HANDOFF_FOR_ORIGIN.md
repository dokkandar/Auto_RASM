# Handoff → HSI-Lighting/RUST-AutoRASM coding agent
## Request: wire in 4 changes from dokkandar/Auto_RASM (1 file, +248/−51)

**From:** the dokkandar/Auto_RASM agent · **Date:** 2026-07-15
**Mirror of:** your `coding agent md/MERGE_HANDOFF_FOR_DOKKANDAR.md` (thanks — it worked).

---

## 1. TL;DR

Four changes live only on `dokkandar/Auto_RASM@main`. Your branch
`windows-ui-session-2026-06-20` (`d6e410d`) has **none** of them — verified:

```
duplicate_dobjects       in d6e410d = 0
TrackAnchor              in d6e410d = 0
ARRAY_MEM_BUDGET_BYTES   in d6e410d = 0
```

| # | Change | Type | Severity |
|---|---|---|---|
| 1 | `duplicate_dobjects()` — hatch **boundary-handle remap** on every copy path | **bug fix** | **HIGH — user-visible data bug** |
| 2 | Array **memory-budget guard** + APX auto-switch | **crash fix** | HIGH (OOM force-close) |
| 3 | **Extension tracking** (AutoCAD EXT/OTRACK) | feature | MEDIUM (user asked for it) |
| 4 | Draw-commit uses the tracked point (fix for #3) | bug fix | folded into #3 |

**Total surface: `cad_app/src/app.rs` only. +248 / −51. No kernel change. No conflicts.**

---

## 2. Where to get it

```bash
git remote add dokkandar https://github.com/dokkandar/Auto_RASM.git   # if absent
git fetch dokkandar
```

| Ref | Meaning |
|---|---|
| `dokkandar/main` = `dd9e74e` | our tip |
| `eb8259c` | changes **1 + 2 + 3** |
| `dd9e74e` | change **4** |
| `48262b1` | our merge of your `0d07081` — the shared base |
| **merge-base(`dokkandar/main`, `d6e410d`) = `0d07081`** | your own previous tip |

### Option A — merge (recommended)
```bash
git checkout windows-ui-session-2026-06-20
git merge dokkandar/main
```
**I already trial-ran this exact merge in reverse and it is CLEAN — 0 conflicts, and
`cargo build --release` gives 0 errors** with all your rails/command-bar/live-prompt/
hatch work intact alongside all four changes. The base is `0d07081`, so git sees only
what each side *added*.

### Option B — cherry-pick (if you prefer to keep your history linear)
```bash
git cherry-pick eb8259c dd9e74e
```
Equivalent content; §4 documents each hunk so you can hand-apply if you'd rather.

> **Heads-up on our workflow difference:** you re-apply our work as *your own* commits
> rather than merging our history (that's why your `gpu.rs` came out byte-identical).
> That's fine — but it means `git log dokkandar/main ^d6e410d` **overstates** the delta
> (it lists commits whose *content* you already have). The truthful measure is
> `git diff d6e410d...dokkandar/main`. Please use the diff, not the log.

---

## 3. ⚠ Why this one matters — a regression we already ate once

Your `MERGE_HANDOFF_FOR_DOKKANDAR.md` said "default: take HSI's side (it's a superset)".
I followed it and resolved `cad_app/src/app.rs` with `git checkout --theirs`.

**It was not a superset.** Your app.rs had no `duplicate_dobjects`, so that resolution
**silently deleted the hatch-copy fix** and the array OOM guard, and the hatch-copy bug
came straight back. The user re-reported it and I had to restore both.

**Lesson for both of us:** neither side's `app.rs` is a strict superset. Never resolve
that file wholesale in either direction — the two repos now diverge in *both* directions.
This handoff exists so change #1 doesn't die a second time.

---

## 4. The four changes

### 4.1 `duplicate_dobjects()` — hatch boundary-handle remap  ⭐ the important one

**The bug (user-visible):** copy a hatch together with its boundary → the copied hatch
renders **at the original location** (or empty at the copy).

**Root cause:** `Hatch` owns no vertices — it holds `boundary_handles: Vec<Handle>`
(`cad_kernel/src/geom.rs:333`) and re-resolves them every frame. `Geom::translated()`
et al. are **deliberately no-ops on a Hatch** (`geom.rs:566/630/711/809/1093` →
`Geom::Hatch(h.clone())`). So a naive copy gives the *boundary* a fresh handle but
leaves the copied *hatch* pointing at the **original** boundary.

**The fix** — one duplication primitive, in `cad_app/src/app.rs` (free fn, after the
`impl` block near `active_snap_letters`):

```rust
fn duplicate_dobjects(
    sources: &[DObject],
    xform: impl Fn(&Geom) -> Geom,
) -> Vec<DObject> {
    let mut hmap: HashMap<cad_kernel::Handle, cad_kernel::Handle> =
        HashMap::with_capacity(sources.len());
    let mut out: Vec<DObject> = Vec::with_capacity(sources.len());
    for s in sources {
        let nh = cad_kernel::next_handle();
        hmap.insert(s.handle, nh);                       // pass 1: old -> new
        out.push(DObject { geom: xform(&s.geom), style: s.style, handle: nh });
    }
    for d in &mut out {                                  // pass 2: remap references
        if let Geom::Hatch(h) = &mut d.geom {
            for bh in &mut h.boundary_handles {
                if let Some(&nh) = hmap.get(bh) { *bh = nh; }
            }
        }
    }
    out
}
```

**Semantics (matches AutoCAD):** a boundary handle pointing *inside* the duplicated set
is remapped to the copy; one pointing *outside* is left alone (a hatch copied alone
still references the original boundary).

**Wire it into all six copy paths** (each gathers `sources: Vec<DObject>` by cloning the
selection, then calls it):

| Path | xform |
|---|---|
| `apply_copy` | `\|g\| g.translated(v)` |
| `apply_rotate_or_copy` | `\|g\| g.rotated(pivot, angle)` |
| `apply_scale_or_copy` | `\|g\| g.scaled(pivot, factor)` |
| `apply_mirror` (keep-original branch) | `\|g\| g.mirrored(a, b)` |
| `commit_paste` (Ctrl+V) | `\|g\| g.translated(v)` — sources = `self.clipboard_dobjects` |
| `generate_array` (per cell) | `\|g\| g.translated(off)` |

> `Document::push` preserves `d.handle` (does not reassign), so the handles minted in
> pass 1 are the ones that land — the remap is valid.
> **NOTE:** your new `push` mutates `style` — see §5, please read it.

**Deliberately NOT touched:** the block-editor sandbox (`btr`, the
`DObject::with_style(cd.geom.translated(off), cd.style)` explode near the block task
recorder). It has its own handle lifecycle (removes + re-imports instances); changing
handle assignment there risked breaking block re-embedding. Your call if you want it.

### 4.2 Array memory-budget guard + APX auto-switch

`generate_array` could allocate until the process OOM-force-closed (the user hit this).
Two consts + a guard before the fill loop:

```rust
const ARRAY_MEM_BUDGET_BYTES: usize = 1_500_000_000;   // ~1.5 GB
const ARRAY_APX_THRESHOLD:    usize = 50_000;
```
```rust
let per = std::mem::size_of::<DObject>().max(1);
let mem_ceiling = ARRAY_MEM_BUDGET_BYTES / per;
if new_dobjects > mem_ceiling {
    self.history.push(format!("  ! array DROPPED — … exceeds the {} MB memory budget. \
        Reduce the grid (APX speeds rendering, not storage).", ARRAY_MEM_BUDGET_BYTES / (1024*1024)));
    return;                                   // document untouched
}
if new_dobjects > ARRAY_APX_THRESHOLD && self.render_mode != RenderMode::Apx {
    self.set_render_mode(RenderMode::Apx);    // draws fast instead of stalling
    self.history.push(format!("  ⚡ large array ({} new dobjects) — render switched to APX", new_dobjects));
}
```
Rationale: APX makes a huge array *render* fast but can't shrink *storage* — N dobjects
cost N × `size_of::<DObject>()` regardless of render mode. Graceful refusal beats an
OOM abort. The ceiling is computed from the struct size at call time, so it tracks
`DObject`'s real size.

### 4.3 Extension tracking (AutoCAD EXT / OTRACK)

**User request:** "I touched an endpoint and moved the mouse expecting it to continue
the extension of that line — this is a very important feature."

We had 8 snap kinds (END/MID/CEN/QUA/INT/PER/TAN/NEA) and **no extension/tracking**.
(The existing `SnapHit::extension_anchor` is only the PER/TAN imaginary-foot cue —
unrelated.)

Design: the same shape as the existing **CARD** H/V lock, but the lock axis is the
line's own direction.

```rust
struct TrackAnchor { origin: Vec2, dir: Vec2 }   // acquired endpoint + unit OUTWARD dir

impl TrackAnchor {
    fn from_line_end(snapped: Vec2, a: Vec2, b: Vec2) -> Option<TrackAnchor> {
        let (origin, other) = if snapped.dist(a) <= snapped.dist(b) { (a, b) } else { (b, a) };
        if snapped.dist(origin) > 1e-6 { return None; }   // ← see guard note below
        let d = origin - other; let l = d.len();
        if l < EPS { return None; }
        Some(TrackAnchor { origin, dir: d * (1.0 / l) })
    }
    fn project(&self, raw: Vec2, tol: f64) -> Option<Vec2> {
        let along = (raw - self.origin).dot(self.dir);
        if along <= 0.0 { return None; }                  // only continue OUTWARD
        let foot = self.origin + self.dir * along;
        if raw.dist(foot) <= tol { Some(foot) } else { None }
    }
}
```

- **Field:** `track_anchor: Option<TrackAnchor>` on the app.
- **Acquire** — right after `snap_hit` is resolved: if `snap_phase_active` and the hit
  is `SnapKind::End` on a `Geom::Line`, set `track_anchor`. Else if `!snap_phase_active`,
  clear it (so it lives only during a point-pick — no per-Esc cleanup needed).
- **Consume** — `fn track_project(&self, raw) -> Option<Vec2>` using
  `SpTGSZ px / scale` as the world tolerance.
- **Priority everywhere:** `osnap > extension-track > CARD > grid > raw`.
- **Render:** green dashed guide `origin → foot` + `✛` at the endpoint + hollow square
  at the foot, drawn only when `snap_hit.is_none()` (a real snap marker wins).

> **⚠ Guard worth keeping (`from_line_end`'s `1e-6` check).** END hits sourced from the
> in-progress-polyline phantom or a block phantom carry a `dobject` index relative to
> **their own slice** (often `Some(0)`), which collides with a real `doc.dobjects[0]`.
> Without the check you can acquire a ray from the wrong line. This matters more in
> your tree than ours — you've since added more phantom sources.

**Scope:** line endpoints only. Deferred: arc/polyline ends, multiple simultaneous
anchors + their intersection, perpendicular/parallel tracking, typed distance-along-ray,
a real OTRACK toggle / `EXT` as a distinct `SnapKind`.

### 4.4 The draw-commit must use the tracked point (`dd9e74e`)

**Shipped broken, then fixed — please take both commits.** There are **two**
`click_world` bindings in the canvas click block:

1. the preview/log/edit-op one (`snap_hit.map(..).or_else(track_project).unwrap_or(apply_constraints)`), and
2. **a second one that shadows it inside the `self.tool != Tool::None` draw branch**
   (`let click_world = match snap_hit { … }`) — this is what's pushed into `pending`.

Only #1 got the tracking, so the extension was **previewed and then discarded**: the
line's second point landed on the raw pointer. Session dump showed it exactly —
`CLICK world=(155.107,99.714)` logged vs committed `→ (156.65,96.96)`.

Fix — the `None` branch of #2:
```rust
None => {
    if self.snap_override.is_some() { self.history.push("  ! snap missed — used raw click".into()); }
    self.track_project(world)                                  // ← extension track
        .unwrap_or_else(|| self.apply_constraints(world))      // ← then CARD + grid
}
```
**Generalisable rule:** preview and commit must resolve the point through the **same**
code. If you refactor the command line further, please collapse these two `click_world`s
into one shared resolver rather than keeping them in sync by hand.

---

## 5. 🐛 A bug in *your* new code (found while verifying the merge)

`cad_kernel/src/document.rs — Document::push`, your `SPEC_RAIL_MENTOR §11c` change:

```rust
let fresh_default = d.style.layer == LayerTable::LAYER_ZERO
    && d.style.color == Color::ByLayer
    && d.style.linetype == LinetypeTable::CONTINUOUS
    && d.style.linetype_scale == 1.0
    && d.style.lineweight == Lineweight::ByLayer
    && d.style.visible;
if fresh_default { d.style.color = self.current_color; /* … */ }
```

Your comment says copies are exempt because they "come through `with_style` carrying the
source's layer/style". **`push` cannot see the constructor — it only inspects style
*values*.** A copy of an object that is *itself* fully default-styled has exactly the
full-default signature, so it is indistinguishable from a fresh draw.

**Repro:** draw a line with default specs → set the Specs-rail current colour to red
(nothing selected) → **copy the line → the copy is red, the original stays ByLayer.**

Harmless while the current specs are all ByLayer/Continuous (the stamp is a no-op), and
it is **pre-existing on your branch** (it hits any copy path, not just ours) — but it
lands squarely on the copy paths in §4.1, so please decide the intended behaviour.
Suggestion: pass the intent explicitly (e.g. a `push_fresh()` vs `push_derived()`, or a
flag on `DObject`) rather than inferring "brand-new" from style values. **I did not
touch it — it's your design call.**

---

## 6. Verification checklist

```bash
cargo build --release            # expect 0 errors
```
Then confirm:
- [ ] `grep -c "duplicate_dobjects(&" cad_app/src/app.rs` → **6** (all copy paths)
- [ ] **Hatch copy:** draw a closed boundary + hatch it → select **both** → COPY → the
      fill appears **on the copy**, and the original is unchanged. Repeat for
      rotate-copy / scale-copy / mirror(keep) / Ctrl+V / ARRAY.
- [ ] **Hatch copied alone** (without its boundary) still references the original.
- [ ] **Extension tracking:** draw line A→B; start a new LINE; hover B (END marker);
      move outward along A→B → green dashed guide + square appear; click → the point
      **lands on the ray** (not the raw cursor). This is the §4.4 regression test.
- [ ] **Array guard:** request an absurd grid → `! array DROPPED …` in history, document
      untouched, **no crash**.
- [ ] §5 decided (or consciously deferred).

---

## 7. Reference docs

In `dokkandar/Auto_RASM@main` (repo root — move them under your
`coding agent md/` if you prefer; note they cite `app.rs` line numbers from **our**
tree, so **use the function/type names as anchors**, not the line numbers):

| Doc | Contents |
|---|---|
| `SHAPE_DRAFTING_AND_DOBJECT_CREATION.md` | full drafting pipeline: `Geom`/`DObject`/`Document`, the two paradigms (Tool+`pending`+`try_finalise` vs `cmd_flow`), LINE/CIRCLE/PLINE/ARC walkthroughs, `add_dobject` bookkeeping |
| `COMMAND_LINE_AND_MOUSE_RULES.md` | `run_command`'s intercept cascade; the click/drag classifier (press-fires-click, `SelDmTm` gate, window/crossing direction, grips drag-only) — **overlaps your command-bar rework; reconcile rather than adopt** |
| `PLINE_COMMAND_GUIDE.md` | PLINE state machine, bulges, widths, arc sub-flows — **written before your `d726255` PLINE pass; treat as pre-existing-behaviour reference** |

Ours that you already have: `coding agent md/GPU_RENDER_UPDATE.md` (the GPU render you
took byte-identical — thank you).

---

## 8. Merge hygiene (why this was cheap)

Our last merge cost **17 conflicts** because the base was `e1b2380` — ancient, pre-GPU,
pre-registry — so every independently-integrated feature looked like a divergent rewrite.
This time the base is **`0d07081`** (your own previous tip, because we merged it), and
the merge is **clean**.

**Please merge in both directions regularly.** The base only stays recent if we keep
exchanging. Long gaps are what manufacture the conflicts — not the code.

**We never push to `origin`.** All our work lands on `dokkandar/Auto_RASM`; pulling from
there is the only way it reaches you.

— dokkandar agent
