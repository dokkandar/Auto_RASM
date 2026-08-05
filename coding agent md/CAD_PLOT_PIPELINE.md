# CAD_PLOT PIPELINE — as-built (kernel model + PDF pipeline + I/O)

> **Living as-built doc for the KERNEL/ARCH mentor** (owner of `kernel mentor MD/`),
> the pipeline-side counterpart of the UI mentor's per-menu MDs. This is the ground
> truth for the PRINT/PLOT **model + pipeline + I/O**; update THIS file on any
> change. Design authority: `kernel mentor MD/PRINT_PLOT_MENTOR.md` (mentor-owned).
> The Plot **dialog / editor UI** lives in `PLOT_MENU.md` / `PLOTSTYLE_EDITOR_MENU.md`
> (UI mentor). KERNEL_EDITS **#071** (plotstyle model), **#072** (plot command).

- **Status:** SHIPPED + owner-verified + PUSHED. No kernel/IO/plot code has changed
  since the kernel handoff prompt (`MENTOR_HANDOFF_PROMPT_KERNEL_PLOT.md`, commit
  `f99b84c`) — this doc is the standing as-built.
- **Crates:** `cad_kernel::plotstyle` (model), `cad_plot` (xform/scene/emit —
  PDF), `cad_io` (RSM v12 + `.pst`). Renderer: **printpdf 0.7** (pinned, pure-Rust).

---

## 1. Kernel model — `cad_kernel::plotstyle` (#071)
- **`PlotStyle`** = the 12 CTB properties: `plot_color`
  (`PlotColor::{UseObject,Black,Aci(u8),Rgb(u8,u8,u8)}`), `dither`, `grayscale`,
  `pen_number`/`virtual_pen` (`PenNum::{Automatic,N(u16)}`), `screening` (0–100),
  `linetype` (`PlotLinetype::{UseObject,Id(u32)}`), `adaptive`, `lineweight`
  (`PlotWidth::{UseObject,Fixed(f32 mm)}`), `end_style` (`EndStyle`), `join_style`
  (`JoinStyle`), `fill_style` (`FillStyle`).
- **`PlotStyleTable`** = `{ name, description, apply_global_ltscale,
  ltscale_percent, lineweight_ladder: Vec<f32>, by_aci: Box<[PlotStyle; 256]> }`.
  `[T;256]` isn't serde-derivable → **manual `Serialize`/`Deserialize` via a `Vec`
  DTO** (`PlotStyleTableDto`). `AUTOCAD_LADDER: [f32;23]` = the default mm ladder.
- **Config enums:** `PlotConfig`, `PaperSize` (`dims_mm` = portrait w×h),
  `Orientation`, `PlotArea::{Extents,Display,Window{min,max}}`,
  `PlotScale::{Fit, Ratio{model,paper_mm}}`, `Offset::{Center, Xy{x_mm,y_mm}}`,
  `PlotTarget::{PdfFile,SystemPrinter}`, `PlotError`.
- **`plot_width_mm(table, aci, entity_lw, layer, layers)`** — `Fixed` pen wins,
  else `resolve_lineweight`. **NB:** the plot NO LONGER uses this for the object
  case — see §3 lineweight semantics.
- **Deps:** `serde` added to `cad_kernel`; `serde_json` dev-dep here / real dep in
  `cad_io`. `Document.plot_styles` field added (Default, `..Document::default()`-safe).
- **Parser:** `Command::PlotStyle` (`plotstyle|pst|stylesmanager`), `Command::Plot`
  (`plot|print`). `cad_cli` handles both in the "editing op ignored" arm.

## 2. PDF pipeline — `cad_plot` (#072)
- **`xform.rs` `PageXform`** — the plot math. `page_mm = model·s + t`, **bottom-left
  origin, no Y-flip** (matches `printpdf::Point`). ★ **Physical-mm invariant:** it
  scales *coordinates*, NEVER *lineweights* — 0.25 mm prints 0.25 mm at 1:1 AND
  1:100. Test-locked (`lineweight_is_physical_across_scales`).
- **`scene.rs` `build_scene`** — READ-ONLY flatten to paper-space `Prim`s
  (`Stroke{pts,closed,width_mm,rgb,dash_mm}` / `Fill{loops,rgb}` /
  `Tris{tris,rgb}`). Resolves plot colour (per-ACI override → grayscale →
  screening → global monochrome), width (§3), and the linetype dash (§3).
  Flattens circle/arc/ellipse/ellipse-arc/polyline/spline/wall/hatch/text/block;
  **dimensions skipped** (`skipped_dims`, §5). Curve tessellation §3.
- **`emit.rs`** — printpdf 0.7. `set_outline_thickness = width_mm.max(MIN_STROKE_MM)
  × (72/25.4)` pt; per-stroke `set_line_dash_pattern` (§3); Fill = even-odd polygon,
  Tris = non-zero. `doc.save_to_bytes()`.
- **`lib.rs`** — `plot()` (→ PDF file) / `plot_to_bytes()`; `PlotOutcome{path,
  bytes,prim_count,skipped_dims}`. **15 tests.**

## 3. Behaviour decisions from the owner rounds (all cad_plot-local)
- **★ Lineweight semantics (OPEN — needs a kernel-mentor ruling).** The kernel
  resolves `Lineweight::Default` (and ByLayer→a non-Custom layer) to
  **`DEFAULT_LINEWEIGHT_MM = 0.25`**, but the UI labels those **"0.00"** — so a
  "0.00" object and an explicit 0.25 plotted identically. Fixed **locally in
  `cad_plot`** (`scene::width_mm` / `object_width_mm`): a 0.00/Default width plots
  a thin **`DEFAULT_PLOT_MM = 0.1 mm`** line; explicit `Custom` widths print
  exactly; `Fixed` pen still wins. **Kernel `resolve_lineweight` + the canvas are
  UNCHANGED** → plot and canvas disagree on "Default". **Ruling:** reconcile
  app-wide (change the kernel default) or bless the plot-local override?
- **Empty-PDF floor** — `emit::MIN_STROKE_MM = 0.05` (below the 0.1 default so it
  never lifts a real width; a 0-width object was invisible in viewers).
- **Window clip** — `PlotArea::Window` clips every primitive to the rect: strokes
  Liang-Barsky (each inside run → its own open stroke), Solid fills
  Sutherland-Hodgman, glyph triangles kept if fully inside. Test
  `window_clips_geometry_to_the_rect`. **Confirm this belongs in cad_plot** (vs a
  shared kernel clip util).
- **Linetype dashes** — `Prim::Stroke.dash_mm` = the object's (or layer's) linetype
  pattern × plot-scale × `linetype_scale`, in paper mm; `emit` → printpdf
  `LineDashPattern` (≤3 dash/gap pairs). **Gap:** the table's `apply_global_ltscale`
  / `ltscale_percent` are NOT yet applied to the dash.
- **Curve tessellation** — `CHORD_TOL_MM = 0.02` + `MIN_SEGS_PER_TURN = 96`
  smoothness floor (capped 4096); was 0.1 mm / min-4 → polygonal circles/arcs.

## 4. I/O — `cad_io`
- **`rsm.rs` RSM v11→v12:** plot-styles written as a length-prefixed JSON blob,
  **skipped (u32=0) when the table == default** (keeps a plain drawing's RSM
  compact — the `bytes_are_compact` guard). Reader gates on `ver >= 12`; n==0 →
  default. Round-trip + old-file tests pass.
- **`plot_table.rs` `.pst`:** `save_plot_table` / `load_plot_table` — the table as
  JSON, name from the file stem. **Confirm `.pst`-as-JSON** (vs binary / an
  AutoCAD-CTB-compatible format).

## 5. Deferred / open (for the kernel mentor to rule)
1. **Lineweight semantics** (§3 ★) — the one real decision.
2. **Dimensions skipped** — `build_scene` reports `skipped_dims`, doesn't flatten
   `Geom::Dimension` (needs the app-layer DimStyle geometry generator). P2.
3. **Store-only §1a fields** — `Dither / Pen# / Virtual pen / Adaptive / Fill` are
   stored for CTB fidelity but have **no PDF effect yet** (tagged in the editor).
4. **Global-ltscale on dashes** — not wired (§3).
5. **`.pst` format** + **clip location** (§4 / §3) — confirm.

## 6. Tests
`cargo test` green: **`cad_plot` 15** (physical-mm invariant, window clip,
default-width-distinct-from-0.25, colour/screening), `cad_io` RSM v12 + `.pst`
round-trips + old-file, `cad_kernel` plotstyle round-trip.
