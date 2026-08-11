# Units — decision, rationale, and the work still owed

**Status:** foundation landed on `3d-factory` (`DocUnits` in `cad_kernel`). Steps 1–4 below are owed.
**Scope rule:** *everything* happens on `3d-factory`. `main` (the stable 2D app) is not touched.

---

## 1. Why units exist at all

The 2D side draws in whatever the user picks — **`app unit = mm | cm | meter`** (owner, 2026‑08‑11).
The 3D Factory, the renderer and the lux engine are **all metres**.

Without a declared unit those two worlds guess, and the guess is wrong in the common case: an
architectural plan in millimetres draws a 3 m wall as `3000`, so the 3D Factory builds a **3000‑metre
wall — a model 1000× too large**. That is the entire reason this type exists. It is not a display
convenience.

## 2. The decision, and the one that was reversed

**Units are needed.** The upstream doc frames the choice as a single question — *do your drawings
arrive in millimetres?* Ours arrive per a user setting, so mm is a first-class input and skipping
units would leave the 3D Factory wrong for the main input format.

**Where they live: `3d-factory`, not `main`** (owner, 2026‑08‑11: *"do everything in 3d factory"*).

An earlier commit put `DocUnits` on `main`, reasoning that a unit setting is a 2D product feature
(our own `varreg` already carries `UntMod` "Unit display mode" as *Planned/unwired*, and
`cad_io/src/dxf.rs` already writes `$INSUNITS` as `0`). That was **reverted** (`1ced09d`) and
re-applied here. The owner's constraint — *2D is a stable app, do not disturb it* — outranks the
architectural tidiness argument.

**Accept the cost knowingly:** this is the first deliberate divergence of a shared crate.
`cad_kernel/src/document.rs` on `3d-factory` no longer matches `main`, so the
*"all 10 shared crates byte-identical"* invariant now reads *"9 of 10, plus a known units delta in
`document.rs`"*. Future `main → 3d-factory` merges may conflict in that one file. That is a real,
recurring cost, and it buys total 2D stability. **If merges there ever start to hurt, the fix is to
promote units to `main` — not to fight the conflict.**

## 3. What landed

```rust
DocUnits { metres_per_unit: f64, source: UnitSource }
UnitSource { Assumed | Declared | User }
Document.units
```

* `metres_per_unit` is stored in the **doc → metres** direction, because that is the direction every
  boundary needs.
* `UnitSource` exists so the app never writes an **Assumed** unit out as a positive assertion (e.g.
  into `$INSUNITS`), and never rescales geometry on the strength of a guess.
* **Zero-delta default** — `1 unit = 1 metre, Assumed`. Every existing drawing behaves exactly as
  before because every conversion multiplies by 1.0. Loading a file never rescales anything.
* `from_name()` ("mm"/"cm"/"m"/"in"/"ft", case-insensitive) is ours, added for the unit picker.
* 4 tests pin the contract, including the headline case: **3000 units in a mm plan = 3.0 m**.

Notably this produced **no `E0063` break** — the upstream doc warns that adding a `Document` field
breaks struct-literal construction, but our tree has none; everything goes through `Default`.

## 4. Work still owed, in order

| # | Where | What | Note |
|---|---|---|---|
| 1 | `cad_io/src/rsm.rs` | `.rsm` v7→v8, **conditional** | `version_for()` must keep writing **v7** whenever `source == Assumed`, so a drawing that never declared a unit still opens in an older build. Only an explicitly-united drawing becomes v8. |
| 2 | `cad_io/src/dxf.rs` | **read** `$INSUNITS` on import; write the real code | The one that matters most: this is how an imported mm plan carries its own scale. We currently hardcode `0` (unitless) on write and never read. Set `source = Declared` when the file says so. |
| 3 | `cad_app` | wire the unit setting | `UntMod` in `varreg` is Planned/unwired — point it at `doc.units`, plus a `units mm\|cm\|m` command. Changing the unit must **not** rescale geometry; it declares meaning. A separate explicit `units <u> rescale` does the scaling. |
| 4 | `cad_light/src/extrude.rs` | multiply by `metres_per_unit` in `extrude`, `extrude_handles`, `bbox` | **Silent change, no compile error.** Safe because the multiplier is 1.0 for any undeclared drawing. If a caller was compensating for the old drawing-unit output, remove the compensation rather than reverting this. |

Then: `cad_solid` / the Factory read `doc.units` at the 2D→3D boundary, so a mm plan extrudes to
true size.

## 5. Traps recorded from the upstream review

* **Do not hand-port the 13,402-line `app.rs` diff.** We hoisted their 3D block into
  `app/factory3d.rs`, so their `app.rs` patches have nowhere to land (verified: *"Applied patch with
  conflicts"*). The route that works is re-extracting the 3D `impl CadApp` block from their tree
  wholesale — one extraction instead of 274 hunks.
* **`cad_kernel/src/parser.rs` is not only Units.** It also carries `Diag`, `Dedupe`, `RepairCuts`
  and `Scene` — 3D-only diagnostics. Re-home those in our `Plugin::command` hook rather than adding
  variants to `cad_kernel::Command`; they only ever act on 3D state.
* **Two claims of mine were wrong** and are corrected here so they are not repeated: the `.rsm`
  change does **not** reach a 2D-only app (the writer is conditional), and `extrude` returning
  metres is bit-identical for any undeclared drawing (multiplier 1.0).
* **`git apply -3` works for the additive crates** (`cad_solid`, `cad_light`, the 99 new files)
  because those are verbatim copies. It does **not** work for `cad_kernel`/`cad_io` — ours are
  ~7 weeks ahead (layouts, plotstyle, vector_primitive), so all four Units files conflict and must
  be hand-applied, as `DocUnits` was.

## 6. Verification

```bash
cargo test -p cad_kernel doc_units          # 4 tests, the contract
cargo build --release                        # 2D config: 0 errors, no 3D compiled
cargo build --release --features factory3d   # 3D config: 0 errors
```

The acceptance test for the whole feature, once steps 1–4 are done: **draw a 3000-unit wall with the
app unit set to mm, build it in the Factory, and measure 3 m — not 3000.**
