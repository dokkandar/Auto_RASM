# KERNEL / CLI surface — Array · Divide/Measure · Layer (as-built + arch questions)

> **Living as-built doc for the KERNEL/ARCH mentor.** These three features are
> **overwhelmingly app-layer** (UI + geometry generation in `cad_app`); this file
> records their **small kernel / CLI touch** + the **architecture questions** worth
> a ruling. The UI/design for each lives in the UI mentor's per-menu MDs
> (`ARRAY_MENU.md` / `DIVMEASURE_MENU.md` / `LAYER_MENU.md` + `mentor MD/…`).
> Every kernel/command-line edit here is already logged in `KERNEL_EDITS.md`
> (**#064** Array, **#065/#066** Divide/Measure, **#070** Layer).

- **Bottom line:** no un-handed-off kernel *code* beyond the KERNEL_EDITS entries.
  What was never handed off is a **consolidated view + two arch decisions** (§4).

---

## 1. Layer — kernel predicates (feature = app-only, #070)
The Layer Manager rebuild (#070) is **app-layer only, no kernel edits**. Lock/
freeze behaviour rides on **pre-existing kernel predicates** — the session only
changed which one the *app* consults:
- `LayerTable::renders(id)` = `visible && !frozen`.
- `LayerTable::selectable(id)` = `!locked && renders(id)`.
- `Document::is_visible(i)` = `dobj.style.visible && layers.renders(layer)` — gates
  **rendering + selection**.
- `Document::is_selectable(i)` = `dobj.style.visible && layers.selectable(layer)` —
  adds `!locked`; gates **grips / editing**.
- **As-built rule (owner):** a **locked** layer's dobjects are **selectable but show
  NO grips** (inspect specs, don't edit). So the app selects on `is_visible` and
  gates grips on `editable_grip_targets` (which excludes locked). `is_selectable`
  stays the edit predicate. **Confirm the predicate split is the contract you want.**

## 2. Array — no parser verb; app generators (#064)
- **`array` is NOT a parser `Command`.** It's an **app-side intercept** in
  `run_command_inner` (before `parse`), logged under the command-line exception
  (#064). Typing/rail/menu all route there. → **Not scriptable / not in `cad_cli`.**
- **All generators live in `cad_app`** (`generate_array` linear, `generate_polar_
  array`, `generate_path_array` + free `sample_path_points`, `path_array_
  placements`). Methods: **Linear / Polar / Path** (`ArrayMethod`).
- **Kernel reuse only:** `Geom::rotated(centre, θ)` (polar), `duplicate_dobjects`
  (copies), path tangent alignment via the sampler, group via `self.groups`. No new
  kernel geometry.

## 3. Divide / Measure — parser verbs; app placement (#065, #066)
- **Real parser verbs (kernel):** `Command::Divide` (`divide` | `div`),
  `Command::Measure` (`measure` | `me`) + `canonical_name` → `"Divide"` / `"Measure"`
  (`cad_kernel::parser`). (First attempt intercepted them like Array and failed —
  a *prompt*-based command needs the parser to recognise the verb or the submit
  clears the prompt as "unknown command"; only the typed COUNT/DISTANCE value is
  still intercepted before the parser so a bare number isn't read as a coordinate.)
- **`cad_cli` exhaustiveness:** both handled in the **"editing op ignored"** arm
  (`Ok(Command::Divide) | Ok(Command::Measure) | Ok(Command::PlotStyle) |
  Ok(Command::Plot)`), so the CLI compiles but does **no** placement.
- **All placement geometry lives in `cad_app`:** `point_at_arclen`,
  `geom_is_closed_loop`, `sample_path_points`, `apply_divmeasure(obj_idx)` (the one
  commit path for Apply / canvas-click / typed value). Divide = n segments (open →
  n−1 interior marks, closed → n); Measure = stepped from an end until the remainder
  is shorter than the step, with a Left/Middle/Right anchor.
- **Marks place `Geom::Point` OR `Geom::BlockRef`** (point/block accordion), plus
  optional **group** and **break** (splits the curve at the marks via kernel
  `Geom::split_at`, loop keep-tail; a "remove marks" sub-toggle drops the points).
- **Known gap (#066):** point **style/size are runtime-only** (no env var) → don't
  persist across launches; a `PtMode`/`PtSz` var is the fix (deferred).

## 4. ★ Architecture questions for the kernel mentor (the real asks)
1. **Geometry generation lives in the app, not the kernel.** The array polar/path
   generators, the divide/measure arc-length placement, and the break-split
   orchestration are all in `cad_app`. So `cad_cli` (and any headless/test path)
   can **parse** `divide`/`measure` but produces **no geometry**, and `array` isn't
   scriptable at all. **Should the placement/tessellation core migrate to
   `cad_kernel`** (app keeps only the dialog/preview), so the CLI, tests, and future
   automation can exercise it? Or is app-resident generation the intended layering?
2. **Parser asymmetry.** `divide`/`measure` are real `Command`s; `array` is an
   app-only intercept. **Rule:** promote `array` to `Command::Array` (consistent +
   scriptable), or keep it UI-only?
3. **Point style/size persistence** (§3) — should `PtMode`/`PtSz` become kernel
   `varreg` variables (like the other drafting vars)?
4. **Layer predicate split** (§1) — bless `is_visible`-for-selection /
   `is_selectable`-for-grips as the standing contract.

## 5. Tests
No new kernel tests for these (geometry is app-side). `cargo test -p cad_app` 121
green covers the app generators; `cad_kernel` parser round-trips the new verbs.
