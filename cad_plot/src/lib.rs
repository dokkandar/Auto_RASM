//! cad_plot — the plot/print pipeline.
//!
//! `plot(doc, table, cfg)` flattens a `Document` to a PDF, applying a
//! color→thickness plot-style table (AutoCAD CTB analog). The pipeline is
//! READ-ONLY on the document: it never mutates, snapshots, or undoes.
//!
//! Pipeline: `build_scene` (flatten + resolve color/width in paper space) →
//! `emit::scene_to_pdf_bytes` (printpdf). The physical-mm lineweight invariant
//! — 0.25 mm prints 0.25 mm at any plot scale — is enforced in `scene` and
//! guarded by `tests::lineweight_is_physical_across_scales`.

pub mod emit;
pub mod scene;
pub mod svg;
pub mod png;
pub mod xform;

pub use scene::{build_scene, Prim, Scene};
pub use xform::PageXform;

use cad_kernel::plotstyle::{PlotConfig, PlotStyleTable, PlotTarget};
use cad_kernel::Document;
use std::path::PathBuf;

/// What `plot()` produced (for reporting in the command history).
#[derive(Clone, Debug)]
pub struct PlotOutcome {
    pub path:         PathBuf,
    pub bytes:        usize,
    pub prim_count:   usize,
    pub skipped_dims: usize,
}

#[derive(Debug)]
pub enum PlotError {
    /// The chosen output has no file path.
    NoOutputPath,
    /// P2 target (system printer) not implemented in the MVP.
    UnsupportedTarget,
    /// PDF backend error.
    Pdf(String),
    /// SVG backend error.
    Svg(String),
    /// Filesystem error writing the output.
    Io(std::io::Error),
}

impl std::fmt::Display for PlotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlotError::NoOutputPath => write!(f, "no output file path set"),
            PlotError::UnsupportedTarget => write!(f, "system-printer output is not implemented (PDF/SVG only)"),
            PlotError::Pdf(e) => write!(f, "PDF backend error: {e}"),
            PlotError::Svg(e) => write!(f, "SVG backend error: {e}"),
            PlotError::Io(e) => write!(f, "write error: {e}"),
        }
    }
}
impl std::error::Error for PlotError {}

/// Flatten `doc` and write a PDF per `cfg`, applying the plot-style `table`.
/// Read-only on the document.
pub fn plot(
    doc: &Document,
    table: &PlotStyleTable,
    cfg: &PlotConfig,
) -> Result<PlotOutcome, PlotError> {
    let path = match &cfg.output {
        PlotTarget::PdfFile(p) => {
            if p.as_os_str().is_empty() {
                return Err(PlotError::NoOutputPath);
            }
            p.clone()
        }
        PlotTarget::SystemPrinter(_) => return Err(PlotError::UnsupportedTarget),
    };

    let scene = build_scene(doc, table, cfg);
    let bytes = emit::scene_to_pdf_bytes(&scene, "RUST-AutoRASM plot")
        .map_err(|e| PlotError::Pdf(format!("{e:?}")))?;
    std::fs::write(&path, &bytes).map_err(PlotError::Io)?;

    Ok(PlotOutcome {
        path,
        bytes: bytes.len(),
        prim_count: scene.prims.len(),
        skipped_dims: scene.skipped_dims,
    })
}

/// Flatten and render to PDF bytes without touching the filesystem.
pub fn plot_to_bytes(
    doc: &Document,
    table: &PlotStyleTable,
    cfg: &PlotConfig,
) -> Result<Vec<u8>, PlotError> {
    let scene = build_scene(doc, table, cfg);
    emit::scene_to_pdf_bytes(&scene, "RUST-AutoRASM plot")
        .map_err(|e| PlotError::Pdf(format!("{e:?}")))
}

/// Flatten `doc` and write an SVG file per `cfg`, applying the plot-style
/// `table`. Read-only on the document.
pub fn export_svg(
    doc: &Document,
    table: &PlotStyleTable,
    cfg: &PlotConfig,
    path: &std::path::Path,
) -> Result<usize, PlotError> {
    let scene = build_scene(doc, table, cfg);
    let svg_str = svg::scene_to_svg(&scene, "RUST-AutoRASM plot");
    std::fs::write(path, svg_str.as_bytes()).map_err(PlotError::Io)?;
    Ok(svg_str.len())
}

/// Flatten and render to SVG string (for preview / tests).
pub fn export_svg_string(
    doc: &Document,
    table: &PlotStyleTable,
    cfg: &PlotConfig,
) -> Result<String, PlotError> {
    let scene = build_scene(doc, table, cfg);
    Ok(svg::scene_to_svg(&scene, "RUST-AutoRASM plot"))
}

/// Flatten `doc` and write a PNG file at `dpi` (default 300), applying the
/// plot-style `table`. Read-only on the document.
pub fn export_png(
    doc: &Document,
    table: &PlotStyleTable,
    cfg: &PlotConfig,
    path: &std::path::Path,
    dpi: f32,
) -> Result<usize, PlotError> {
    let scene = build_scene(doc, table, cfg);
    let bytes = png::scene_to_png_bytes(&scene, dpi)
        .map_err(PlotError::Pdf)?; // reuse Pdf variant for raster errors
    std::fs::write(path, &bytes).map_err(PlotError::Io)?;
    Ok(bytes.len())
}

/// Flatten and render to PNG bytes (for preview / tests).
pub fn export_png_bytes(
    doc: &Document,
    table: &PlotStyleTable,
    cfg: &PlotConfig,
    dpi: f32,
) -> Result<Vec<u8>, PlotError> {
    let scene = build_scene(doc, table, cfg);
    png::scene_to_png_bytes(&scene, dpi)
        .map_err(PlotError::Pdf)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_kernel::color::Color;
    use cad_kernel::geom::{Geom, Line};
    use cad_kernel::lineweight::Lineweight;
    use cad_kernel::math::Vec2;
    use cad_kernel::plotstyle::{
        Offset, Orientation, PaperSize, PlotArea, PlotConfig, PlotScale, PlotStyleTable, PlotTarget,
    };
    use cad_kernel::{DObject, Document, Style};

    /// A doc with one ACI-1 line carrying a 0.50 mm lineweight, on plottable
    /// visible layer 0.
    fn doc_with_aci1_line(lw: Lineweight) -> Document {
        let mut doc = Document::default();
        let style = Style {
            color: Color::Aci(1),
            lineweight: lw,
            ..Style::default()
        };
        doc.push(DObject {
            geom: Geom::Line(Line { a: Vec2::new(0.0, 0.0), b: Vec2::new(100.0, 50.0) }),
            style,
            handle: 1,
        });
        doc
    }

    fn cfg(scale: PlotScale) -> PlotConfig {
        PlotConfig {
            output: PlotTarget::PdfFile(std::path::PathBuf::from("mem")),
            paper: PaperSize::A3,
            orientation: Orientation::Landscape,
            area: PlotArea::Extents,
            scale,
            offset: Offset::Center,
            lw_scale: 1.0,
            monochrome: false,
            margins_mm: 5.0,
        }
    }

    fn stroke_widths(scene: &Scene) -> Vec<f32> {
        scene
            .prims
            .iter()
            .filter_map(|p| match p {
                Prim::Stroke { width_mm, .. } => Some(*width_mm),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn lineweight_is_physical_across_scales() {
        // THE #1 invariant: a 0.50 mm object prints 0.50 mm at Fit AND at 1:100.
        let doc = doc_with_aci1_line(Lineweight::Custom(0.50));
        let table = PlotStyleTable::default();

        let fit = build_scene(&doc, &table, &cfg(PlotScale::Fit));
        let hundred = build_scene(&doc, &table, &cfg(PlotScale::Ratio { model: 100.0, paper_mm: 1.0 }));

        let wf = stroke_widths(&fit);
        let wh = stroke_widths(&hundred);
        assert_eq!(wf, vec![0.50]);
        assert_eq!(wh, vec![0.50], "lineweight must NOT scale with plot scale");

        // And the coordinates DID scale differently (sanity: the transform works).
        let pf = match &fit.prims[0] { Prim::Stroke { pts, .. } => pts.clone(), _ => panic!() };
        let ph = match &hundred.prims[0] { Prim::Stroke { pts, .. } => pts.clone(), _ => panic!() };
        assert_ne!(pf, ph, "positions should differ between Fit and 1:100");
    }

    #[test]
    fn default_width_plots_thin_and_distinct_from_025() {
        // "0.00"/Default plots at the thin 0.1 mm default; an explicit 0.25 plots
        // exactly — so the two are clearly different on paper (owner survey).
        let table = PlotStyleTable::default();
        let w0 = stroke_widths(&build_scene(
            &doc_with_aci1_line(Lineweight::Default), &table, &cfg(PlotScale::Fit)));
        let w25 = stroke_widths(&build_scene(
            &doc_with_aci1_line(Lineweight::Custom(0.25)), &table, &cfg(PlotScale::Fit)));
        assert_eq!(w0, vec![0.10], "default/0.00 → thin 0.1 mm");
        assert_eq!(w25, vec![0.25], "explicit 0.25 → exactly 0.25 mm");
        assert_ne!(w0, w25, "0.00 and 0.25 must NOT be the same width");
    }

    #[test]
    fn window_clips_geometry_to_the_rect() {
        // Line (0,0)–(100,50). Window (10,10)–(40,40): the visible part is the
        // (20,10)–(40,20) run → exactly one stroke. A window far away → nothing.
        let doc = doc_with_aci1_line(Lineweight::Custom(0.50));
        let table = PlotStyleTable::default();

        let mut c = cfg(PlotScale::Fit);
        c.area = PlotArea::Window { min: Vec2::new(10.0, 10.0), max: Vec2::new(40.0, 40.0) };
        let inside = build_scene(&doc, &table, &c);
        assert_eq!(inside.prims.len(), 1, "a crossing line clips to one stroke");

        let mut c2 = cfg(PlotScale::Fit);
        c2.area = PlotArea::Window { min: Vec2::new(200.0, 200.0), max: Vec2::new(300.0, 300.0) };
        let outside = build_scene(&doc, &table, &c2);
        assert_eq!(outside.prims.len(), 0, "a line outside the window is fully clipped");
    }

    #[test]
    fn fixed_pen_overrides_object_width() {
        // ACI-1 pen = 0.70 mm forces 0.70 regardless of the object's 0.25.
        let doc = doc_with_aci1_line(Lineweight::Custom(0.25));
        let mut table = PlotStyleTable::default();
        table.set_fixed_width(1, 0.70);
        let scene = build_scene(&doc, &table, &cfg(PlotScale::Fit));
        assert_eq!(stroke_widths(&scene), vec![0.70]);
    }

    #[test]
    fn useobject_emits_object_lineweight() {
        let doc = doc_with_aci1_line(Lineweight::Custom(0.13));
        let table = PlotStyleTable::default(); // all UseObject
        let scene = build_scene(&doc, &table, &cfg(PlotScale::Fit));
        assert_eq!(stroke_widths(&scene), vec![0.13]);
    }

    #[test]
    fn lw_scale_multiplies_width() {
        let doc = doc_with_aci1_line(Lineweight::Custom(0.20));
        let table = PlotStyleTable::default();
        let mut c = cfg(PlotScale::Fit);
        c.lw_scale = 2.0;
        let scene = build_scene(&doc, &table, &c);
        assert_eq!(stroke_widths(&scene), vec![0.40]);
    }

    #[test]
    fn monochrome_forces_black() {
        let doc = doc_with_aci1_line(Lineweight::Custom(0.25)); // red object
        let table = PlotStyleTable::default();
        let mut c = cfg(PlotScale::Fit);
        c.monochrome = true;
        let scene = build_scene(&doc, &table, &c);
        let rgb = match &scene.prims[0] { Prim::Stroke { rgb, .. } => *rgb, _ => panic!() };
        assert_eq!(rgb, (0, 0, 0));
    }

    #[test]
    fn asis_color_is_object_color() {
        let doc = doc_with_aci1_line(Lineweight::Custom(0.25)); // ACI 1 = red
        let table = PlotStyleTable::default();
        let scene = build_scene(&doc, &table, &cfg(PlotScale::Fit));
        let rgb = match &scene.prims[0] { Prim::Stroke { rgb, .. } => *rgb, _ => panic!() };
        assert_eq!(rgb, (255, 0, 0));
    }

    #[test]
    fn plot_writes_a_pdf_file() {
        let doc = doc_with_aci1_line(Lineweight::Custom(0.25));
        let table = PlotStyleTable::default();
        let dir = std::env::temp_dir();
        let path = dir.join("cad_plot_test_out.pdf");
        let mut c = cfg(PlotScale::Fit);
        c.output = PlotTarget::PdfFile(path.clone());
        let out = plot(&doc, &table, &c).expect("plot ok");
        assert!(out.bytes > 200);
        let bytes = std::fs::read(&path).expect("read back");
        assert!(bytes.starts_with(b"%PDF"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn non_plottable_layer_is_skipped() {
        let mut doc = doc_with_aci1_line(Lineweight::Custom(0.25));
        // Mark layer 0 non-plottable → nothing emitted.
        if let Some(l0) = doc.layers.get_mut(0) {
            l0.plottable = false;
        }
        let table = PlotStyleTable::default();
        let scene = build_scene(&doc, &table, &cfg(PlotScale::Fit));
        assert!(stroke_widths(&scene).is_empty(), "non-plottable layer must not plot");
    }
}
