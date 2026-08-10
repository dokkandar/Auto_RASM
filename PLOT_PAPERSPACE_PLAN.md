# Plot / Paper Space / Viewport Implementation Plan

## Current State (RUST-AutoRASM)

PDF-only, single-shot plot pipeline:
- `cad_plot` — `build_scene()` flattens entire model-space Document → paper-space `Prim`s → PDF via `printpdf`
- `cad_kernel::plotstyle` — CTB data model, PlotConfig (paper size, scale, offset, area, orientation)
- No on-screen paper preview, no layouts, no viewports, no SVG/PNG export

## Reference Architecture (auto_rasm)

| Component | Purpose |
|---|---|
| `Layout` | Paper space def: page size, plot config, paper entities, viewports, per-layout layers, camera |
| `ViewportData` | Rectangular window on paper peering into model space with independent camera/zoom/scale |
| `VectorPrimitive` | Shape-agnostic intermediate representation for all vector exporters |
| `render_paper_space()` | GPU renders paper + viewports on-screen |
| `render_paper_space_to_image()` | Off-screen render → RGBA readback for PNG/preview |
| `export_pdf/svg()` | Vector exporters consuming `VectorPrimitive` |
| CTB tables with per-viewport overrides | Color/width/dash overrides during render + export |

---

## Implementation Phases

### Phase 1: Data Model (P1)

**1a. Layout struct in cad_kernel**
- `Layout` struct: name, page_w_mm, page_h_mm, plot_area, plot_scale, plot_offset, ctb_name, camera, paper_entities, viewports, layers
- `ViewportData` struct: rect on paper, model_center, model_zoom, model_scale, frozen_layers, ctb_override
- `LayoutCamera` struct: zoom, pan_x, pan_y
- `Document` gains `layouts: Vec<Layout>`, `active_layout: Option<usize>`

**1b. Viewport Geom variant**
- `Geom::Viewport(ViewportGeom)` — the on-screen/stored representation
- `ViewportGeom`: center, width, height, model_center, zoom, scale, layer_freeze, ctb_name
- Bbox, transform, serialize/deserialize

**1c. RSM format update (v13)**
- Write/read layouts, viewports, per-layout layers, per-layout entities

### Phase 2: Export Abstractions (P2)

**2a. VectorPrimitive enum in cad_kernel**
- `Segment`, `Arc`, `Circle`, `EllipseArc`, `Spline`, `Text`, `Point`, `FilledPolygon`
- `Geom::to_vector_primitives(style, doc) -> Vec<(VectorPrimitive, Color, Lineweight)>`

**2b. Refactor cad_plot scene.rs to use VectorPrimitive**
- Replace manual `match Geom` dispatch with `to_vector_primitives()` call
- Remove geometry samplers (sample_circle, sample_arc, flatten_polyline) from scene.rs
- Those become impl methods on Geom

**2c. SVG export in cad_plot**
- `export_svg()` consuming VectorPrimitive
- Y-down convention, viewport clip-paths + nested transforms

**2d. PNG export (GPU readback)**
- Off-screen render to texture at DPI
- Readback → PNG via image crate

### Phase 3: On-Screen Paper Space (P3)

**3a. Paper-space GPU rendering**
- Paper frame (white bg + page border) pipeline
- Paper-space entity pass using existing GPU pipelines
- Viewport passes with scissor clipping, dedicated camera buffers

**3b. Layout tab strip UI**
- Top bar with "Model" + per-layout tabs
- "+" to create, "x" to close, gear for page setup
- Tab switch: swap layers, camera, rendering context

**3c. Plot preview in dialog**
- Trigger off-screen render at 72 DPI
- Upload to egui texture for display

### Phase 4: Polish (P4)

**4a. Per-layout layers**
- Each Layout gets independent LayerTable
- Swap on tab switch, save/restore in RSM

**4b. Per-viewport CTB overrides**
- ViewportData.ctb_name field
- Fallback chain: viewport CTB → layout CTB → document default

---

## Files to Create/Modify

### Create
- `cad_kernel/src/layout.rs` — Layout, ViewportData, LayoutCamera types
- `cad_kernel/src/vector_primitive.rs` — VectorPrimitive enum + Geom::to_vector_primitives()
- `cad_plot/src/svg.rs` — SVG export backend
- `cad_plot/src/png.rs` — GPU readback + PNG encoding

### Modify
- `cad_kernel/src/lib.rs` — add layout, vector_primitive modules
- `cad_kernel/src/geom.rs` — add ViewportGeom struct, Viewport variant to Geom
- `cad_kernel/src/document.rs` — add layouts, active_layout fields
- `cad_kernel/src/plotstyle.rs` — may need updates for layout-aware config
- `cad_plot/src/lib.rs` — add plot_layout(), SVG/PNG entry points
- `cad_plot/src/scene.rs` — refactor to use VectorPrimitive, add layout/viewport scene builder
- `cad_io/src/rsm.rs` — RSM v13 with layout/viewport save/load
- `cad_app/src/app.rs` — layout tab strip, paper-space rendering, plot preview UI

---

## Progress

- [ ] Phase 1: Data Model
  - [ ] 1a. Layout struct in cad_kernel
  - [ ] 1b. Viewport Geom variant
  - [ ] 1c. RSM v13
- [ ] Phase 2: Export Abstractions
  - [ ] 2a. VectorPrimitive enum
  - [ ] 2b. Refactor scene.rs
  - [ ] 2c. SVG export
  - [ ] 2d. PNG export
- [ ] Phase 3: On-Screen Paper Space
  - [ ] 3a. Paper-space GPU rendering
  - [ ] 3b. Layout tab strip
  - [ ] 3c. Plot preview
- [ ] Phase 4: Polish
  - [ ] 4a. Per-layout layers
  - [ ] 4b. Per-viewport CTB
