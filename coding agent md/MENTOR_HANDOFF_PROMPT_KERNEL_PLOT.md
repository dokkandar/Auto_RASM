# Kernel-mentor handoff prompt — 2026-08-04 (PRINT/PLOT feature: kernel model + cad_plot pipeline + I/O)

Paste the block below into the **kernel/architecture mentor** session (owner of
`kernel mentor MD/`). It frames the PRINT/PLOT feature as **shipped + owner-verified
+ PUSHED** and asks the mentor to reconcile their authoritative docs (esp.
`PRINT_PLOT_MENTOR.md`) to it and confirm the kernel/IO touches — not to re-open
the design. The Plot **dialog / editor UI** went to the UI mentor separately
(`MENTOR_HANDOFF_PROMPT_PLOT_UI.md`); this batch is the **model + pipeline + I/O**.

Branch `windows-ui-session-2026-06-20`, pushed **`825c8d7..f0437e5`** (docs to
`e21f558`) on `HSI-Lighting/RUST-AutoRASM`.

---

You are the kernel/architecture mentor for RUST-AutoRASM. The coding-agent session
has **shipped, owner-verified, and PUSHED** the PRINT/PLOT feature (branch
`windows-ui-session-2026-06-20`, `825c8d7..f0437e5`). Treat it as **final/done,
not a proposal** — reconcile your authoritative docs to it, confirm the kernel/IO
touches, and rule on the two open semantics questions below.

**Read first (coding-agent side = source of truth):**
- ★ `coding agent md/CAD_PLOT_PIPELINE.md` — the **living as-built** for the whole
  model + pipeline + I/O (the pipeline-side counterpart of the UI per-menu MDs;
  reconcile `PRINT_PLOT_MENTOR.md` to it). **Nothing in `cad_kernel` / `cad_io` /
  `cad_plot` has changed since this prompt** — that doc is the current state.
- ★ `coding agent md/KERNEL_SURFACE_ARRAY_DIVMEASURE_LAYER.md` — the **kernel/CLI
  surface** of the Array, Divide/Measure, and Layer features (mostly app-layer;
  small kernel touch already in KERNEL_EDITS #064/#065/#066/#070) **plus two
  architecture questions** — should the array/divide/measure geometry generation
  migrate from `cad_app` into `cad_kernel` (so `cad_cli`/headless/tests can run it),
  and should `array` become a real `Command`. Please rule on §4 there too.
- ★ `coding agent md/KERNEL_SURFACE_FILLET_CHAMFER_OFFSET.md` — **real `cad_kernel`
  geometry** shipped this branch (fillet/chamfer corner-selection rewrite in
  `fillet.rs`, self-crossing rejection + spline offset in `modify.rs`; KERNEL_EDITS
  #055/#056/#057/#058/#060). Surfaced by the handoff audit — these were logged but
  never packaged for you. Reconcile + rule on §3.
- `coding agent md/PROJECT_REVIEW.md` — top banner **`2026-08-04 — PUSHED`**.
- `coding agent md/KERNEL_EDITS.md` — **#071** (plotstyle model), **#072** (plot
  command + Ctrl+P; the command-line exception logged there — please note/accept).
- `coding agent md/PLOT_MENU.md` + `PLOTSTYLE_EDITOR_MENU.md` — as-built; the
  §7/§8 "notes" callouts document the pipeline behaviour changes below.
- Your own `kernel mentor MD/PRINT_PLOT_MENTOR.md` — the spec to reconcile.

`git diff --stat 825c8d7..HEAD` on the kernel/IO/plot crates (2077 insertions):
```
 cad_kernel/src/plotstyle.rs      | 535 ++   (the model — see §1)
 cad_kernel/src/{document,lib,parser}.rs, Cargo.toml   (field + re-exports + Command + serde dep)
 cad_io/src/plot_table.rs         |  99 ++   (.pst I/O)
 cad_io/src/rsm.rs                |  80 ++   (RSM v11→v12 plot-styles section)
 cad_plot/src/scene.rs            | 680 ++   (build_scene: resolve/flatten/clip/dash/tessellate)
 cad_plot/src/xform.rs            | 162 ++   (PageXform — the plot math)
 cad_plot/src/emit.rs             | 101 ++   (printpdf 0.7 emit + dash + stroke floor)
 cad_plot/src/lib.rs              | 278 ++   (plot()/plot_to_bytes() + 15 tests)
```

---

## KERNEL / IO touches — please confirm & log

### 1. `cad_kernel::plotstyle` — the Color-Dependent Plot Style (CTB) model (#071)
- **`PlotStyle`** = the 12 CTB properties: `plot_color` (`PlotColor::{UseObject,
  Black,Aci,Rgb}`), `dither`, `grayscale`, `pen`/`virtual_pen` (`PenNum`),
  `screening`, `linetype` (`PlotLinetype`), `adaptive`, `lineweight`
  (`PlotWidth::{UseObject,Fixed(mm)}`), `end_style`, `join_style`, `fill_style`.
- **`PlotStyleTable`** = `{ name, description, apply_global_ltscale,
  ltscale_percent, lineweight_ladder: Vec<f32>, by_aci: Box<[PlotStyle;256]> }`.
  `[T;256]` is not serde-derivable → **manual `Serialize`/`Deserialize` via a
  `Vec` DTO** (`PlotStyleTableDto`). `serde` added as a `cad_kernel` dep;
  `serde_json` is a dev-dep here / real dep in `cad_io`.
- **`PlotConfig`** + `PaperSize` / `Orientation` / `PlotArea` / `PlotScale`
  (`Fit` | `Ratio{model,paper_mm}`) / `Offset` (`Center` | `Xy{x_mm,y_mm}`) /
  `PlotTarget`. `AUTOCAD_LADDER: [f32;23]` default ladder.
- **`plot_width_mm(table, aci, entity_lw, layer, layers)`** — `Fixed` pen wins,
  else `resolve_lineweight`. **NB — the plot no longer calls this for the object
  case; see §4.** `Document.plot_styles` field added (defaults, spread-safe).
- **`parser`**: `Command::PlotStyle` (`plotstyle|pst|stylesmanager`) and
  `Command::Plot` (`plot|print`). **Confirm the 12-prop set + enum shapes are the
  contract you want** (the store-only subset in §6 is intentionally inert).

### 2. `cad_io` — RSM v12 + `.pst`
- `rsm.rs`: **`VERSION` 11 → 12**; plot-styles written as a length-prefixed JSON
  blob, **skipped (u32=0) when the table == default** so a plain drawing's RSM
  doesn't grow (the `bytes_are_compact` guard). Reader gates by `ver >= 12`;
  n==0 → default. Round-trip + old-file tests pass.
- `plot_table.rs`: `save_plot_table` / `load_plot_table` (`.pst` = the table as
  JSON; name from the file stem). **Confirm the `.pst`-as-JSON choice** (vs a
  binary or an AutoCAD-CTB-compatible format) is acceptable for now.

### 3. `cad_plot` crate — the PDF pipeline (#072, printpdf 0.7, pure-Rust)
- **`xform.rs` `PageXform`** — the plot math (`page_mm = model*s + t`, bottom-left
  origin, no Y-flip). **The physical-mm invariant lives here**: it scales
  coordinates, NEVER lineweights (0.25 mm prints 0.25 mm at 1:1 AND 1:100) —
  test-locked (`lineweight_is_physical_across_scales`).
- **`scene.rs` `build_scene`** — read-only flatten to paper-space `Prim`s
  (Stroke / Fill / Tris), resolving plot colour (per-ACI override → grayscale →
  screening → monochrome) and width. Then the owner-round refinements in §4.
- **`emit.rs`** — printpdf 0.7 emit; `mm × 72/25.4` → the PDF `w` (points).

### 4. Pipeline behaviour changes from owner rounds — please rule / reconcile
- **★ Lineweight semantics (needs your ruling).** The kernel resolves
  `Lineweight::Default` (and ByLayer→a non-Custom layer) to
  **`DEFAULT_LINEWEIGHT_MM = 0.25`**, but the **UI labels those "0.00"** — so a
  "0.00" object and an explicit 0.25 plotted identically (owner-reported). Fixed
  **locally in `cad_plot`** (`scene::width_mm`/`object_width_mm`): a 0.00/Default
  width → a thin **`DEFAULT_PLOT_MM = 0.1 mm`** line (owner rule), explicit
  `Custom` widths print exactly, `Fixed` pen still wins. **Kernel
  `resolve_lineweight` / the canvas are UNCHANGED** — so the plot and the canvas
  now disagree on what "Default" means. **Decide:** reconcile app-wide (change the
  kernel default / the `resolve_lineweight` contract so canvas agrees), or bless
  the plot-local override as the long-term design?
- **Empty-PDF floor.** A ~0 width emitted PDF thickness 0 (invisible in many
  viewers). `emit::MIN_STROKE_MM = 0.05` floors it — kept **below** the 0.1
  default so it never lifts a real width.
- **Window clip.** `PlotArea::Window` now **clips every primitive to the rect**:
  strokes Liang-Barsky (each inside run → its own open stroke), Solid fills
  Sutherland-Hodgman, glyph triangles kept if fully inside. cad_plot-local
  geometry; test `window_clips_geometry_to_the_rect`. **Confirm the clip belongs
  in `cad_plot` (vs a shared kernel clip util).**
- **Linetype dashes.** `Prim::Stroke` carries `dash_mm` resolved from the object's
  (or layer's) linetype × plot-scale × `linetype_scale`; `emit` sets a printpdf
  `LineDashPattern` (≤3 dash/gap pairs) per stroke. **Gap:** the table's
  `apply_global_ltscale` / `ltscale_percent` are **not yet applied** to the dash —
  flag if you want that wired.
- **Curve tessellation.** `curve_segments` was too coarse (0.1 mm, min 4) →
  polygonal circles/arcs. Now `CHORD_TOL_MM = 0.02` + a `MIN_SEGS_PER_TURN = 96`
  smoothness floor (capped 4096).

### 5. Dimensions skipped
`build_scene` reports `skipped_dims` and does not flatten `Geom::Dimension` (needs
the app-layer DimStyle geometry generator). P2 — **confirm deferral.**

### 6. Store-only §1a fields
`Dither / Pen# / Virtual pen / Adaptive / Fill` are **stored for CTB fidelity but
have no PDF effect yet** (tagged in the editor). Intentional — confirm.

---

**Test status:** `cargo test` green — **`cad_plot` 15** (incl. clip, default-width,
physical-mm invariant), `cad_io` RSM/`.pst` round-trips, `cad_kernel` plotstyle.
Release build clean.

**Not for you this batch (UI mentor):** the Plot dialog + Plot Style editor UI,
the Print-preview window, and the field/`pp_box` treatment — handed off via
`MENTOR_HANDOFF_PROMPT_PLOT_UI.md`.

Do not touch code or `coding agent md/`. When done, reflect the reconciled state in
your `kernel mentor MD/` files (esp. `PRINT_PLOT_MENTOR.md`), **rule on the
lineweight-semantics question (§4)**, note KERNEL_EDITS #071/#072, and flag
anything you'd decide differently for the owner.
