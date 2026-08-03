// Plot-style table — AutoCAD "Color-Dependent Plot Style Table" (CTB) analog.
//
// The whole feature: assign a PRINT THICKNESS (mm on paper) per color, applied
// at plot time. A table is indexed by ACI (1..=255) — matching AutoCAD's CTB and
// our ACI-primary color picker. Truecolor entities have no ACI slot, so the plot
// pipeline resolves them as `UseObject` (never a silent hairline).
//
// This module is PURE DATA + a width resolver. No rendering, no I/O. It reuses
// the kernel's existing `Color` / `Lineweight` / `resolve_lineweight` — a plot
// pen is a per-color OVERRIDE that composes on top of the normal lineweight
// chain: `Fixed(mm)` wins; `UseObject` falls through to `resolve_lineweight`.
//
// Spec: `kernel mentor MD/PRINT_PLOT_MENTOR.md` §1–§2.

use crate::color::Color;
use crate::layer::LayerTable;
use crate::lineweight::{resolve_lineweight, Lineweight};
use crate::math::Vec2;
use std::path::PathBuf;

// ===================================================================
// §1 — per-color plot style
// ===================================================================

/// How a plotted primitive's stroke WIDTH is chosen for a given color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlotWidth {
    /// Honour the object's own resolved lineweight (the normal
    /// `resolve_lineweight` chain). This is the default for every color.
    UseObject,
    /// Force a fixed physical width in **millimetres on paper**, independent of
    /// the plot scale. `0.00` = thinnest renderable hairline.
    Fixed(f32),
}

impl Default for PlotWidth {
    fn default() -> Self { PlotWidth::UseObject }
}

/// How a plotted primitive's COLOR is chosen. MVP uses `AsIs` | `Monochrome`;
/// `Force` is wired for P2 (per-color plot-color override).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlotColor {
    /// Plot the object in its own resolved color.
    AsIs,
    /// Plot this color as black (per-color monochrome).
    Monochrome,
    /// Plot this color as a fixed override color (P2 — dialog exposes it later).
    Force(Color),
}

impl Default for PlotColor {
    fn default() -> Self { PlotColor::AsIs }
}

/// One row of the plot-style table — the pen for a single ACI color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotStyle {
    pub width:     PlotWidth,
    pub color:     PlotColor,
    /// Screening 0..=100 (% ink). MVP stores it; P2 applies it. 100 = full.
    pub screening: u8,
}

impl Default for PlotStyle {
    fn default() -> Self {
        Self { width: PlotWidth::UseObject, color: PlotColor::AsIs, screening: 100 }
    }
}

/// A full color→pen table. 256 rows indexed by ACI; index 0 is the DXF ByBlock
/// sentinel and is unused by the resolver (kept so `by_aci[aci]` never needs a
/// bounds branch for a valid `Color::Aci`).
#[derive(Clone, Debug, PartialEq)]
pub struct PlotStyleTable {
    pub name:   String,
    pub by_aci: Box<[PlotStyle; 256]>,
}

impl Default for PlotStyleTable {
    /// The default table: every color `UseObject` / `AsIs` / 100 — i.e. plot
    /// honours each object's own lineweight and color until pens are assigned.
    fn default() -> Self {
        Self {
            name:   "Default".into(),
            by_aci: Box::new(std::array::from_fn(|_| PlotStyle::default())),
        }
    }
}

impl PlotStyleTable {
    /// A fresh default (all `UseObject`) table with a given name.
    pub fn named(name: impl Into<String>) -> Self {
        Self { name: name.into(), ..Self::default() }
    }

    /// The pen for an ACI color (saturating at 255). ACI 0 → row 0 (unused).
    pub fn style(&self, aci: u8) -> &PlotStyle {
        &self.by_aci[aci as usize]
    }

    /// Mutable pen for an ACI color, for the dialog editor.
    pub fn style_mut(&mut self, aci: u8) -> &mut PlotStyle {
        &mut self.by_aci[aci as usize]
    }

    /// Convenience: set a fixed print width (mm) for one ACI color.
    pub fn set_fixed_width(&mut self, aci: u8, mm: f32) {
        self.by_aci[aci as usize].width = PlotWidth::Fixed(mm);
    }

    /// Convenience: revert one ACI color to honour the object lineweight.
    pub fn set_use_object(&mut self, aci: u8) {
        self.by_aci[aci as usize].width = PlotWidth::UseObject;
    }
}

/// AutoCAD's standard lineweight ladder (mm) offered by the Print-width
/// dropdown, plus a `UseObject` sentinel supplied by the UI separately. `0.00`
/// is the thinnest renderable hairline.
pub const PLOT_WIDTH_LADDER: [f32; 23] = [
    0.00, 0.05, 0.09, 0.13, 0.15, 0.18, 0.20, 0.25, 0.30, 0.35, 0.40, 0.50,
    0.53, 0.60, 0.70, 0.80, 0.90, 1.00, 1.06, 1.20, 1.40, 2.00, 2.11,
];

// ===================================================================
// The core resolver — per-color print width in physical mm.
// ===================================================================

/// Resolve the print WIDTH (mm on paper) for an entity of ACI color `aci`.
///
/// - `Fixed(w)` in the table → `w` (the per-color pen — the owner's ask).
/// - `UseObject` → the object's own resolved lineweight via `resolve_lineweight`
///   (the normal ByLayer / ByBlock / Default chain).
///
/// The returned value is a PHYSICAL width in mm; the pipeline must NOT scale it
/// by the plot scale (0.25 mm prints 0.25 mm at 1:1 and at 1:100). `cfg.lw_scale`
/// (a deliberate global multiplier) is applied by the caller, not here.
pub fn plot_width_mm(
    table:     &PlotStyleTable,
    aci:       u8,
    entity_lw: Lineweight,
    layer:     u32,
    layers:    &LayerTable,
) -> f32 {
    match table.style(aci).width {
        PlotWidth::Fixed(w)   => w,
        PlotWidth::UseObject  => resolve_lineweight(entity_lw, layer, layers),
    }
}

// ===================================================================
// §2 — plot configuration (paper, area, scale, output)
// ===================================================================

/// Where the plot goes. MVP implements `PdfFile`; `SystemPrinter` is P2.
#[derive(Clone, Debug, PartialEq)]
pub enum PlotTarget {
    PdfFile(PathBuf),
    SystemPrinter(String),
}

/// Standard paper sizes (mm). `dims_mm` returns the PORTRAIT (w, h).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PaperSize {
    A4, A3, A2, A1, A0, Letter,
    Custom { w_mm: f32, h_mm: f32 },
}

impl PaperSize {
    /// Portrait width × height in millimetres.
    pub fn dims_mm(self) -> (f32, f32) {
        match self {
            PaperSize::A4     => (210.0, 297.0),
            PaperSize::A3     => (297.0, 420.0),
            PaperSize::A2     => (420.0, 594.0),
            PaperSize::A1     => (594.0, 841.0),
            PaperSize::A0     => (841.0, 1189.0),
            PaperSize::Letter => (216.0, 279.0),
            PaperSize::Custom { w_mm, h_mm } => (w_mm, h_mm),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Orientation { Portrait, Landscape }

/// Which part of the drawing to plot. `Display` needs the current view rect,
/// which the command supplies as a `Window` at call time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlotArea {
    Extents,
    Display,
    Window { min: Vec2, max: Vec2 },
}

/// Plot scale. `Fit` sizes the drawing to the printable area; `Ratio` is a
/// fixed drawing scale (`model` model-units drawn as `paper_mm` on paper → 1:N).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlotScale {
    Fit,
    Ratio { model: f64, paper_mm: f64 },
}

/// How the plotted image is positioned within the printable area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Offset {
    Center,
    Xy { x_mm: f32, y_mm: f32 },
}

/// The full plot job configuration. The `PlotStyleTable` travels on the
/// Document (per-doc) and is passed to `plot()` separately — not owned here.
#[derive(Clone, Debug, PartialEq)]
pub struct PlotConfig {
    pub output:      PlotTarget,
    pub paper:       PaperSize,
    pub orientation: Orientation,
    pub area:        PlotArea,
    pub scale:       PlotScale,
    pub offset:      Offset,
    /// Global thickness multiplier (default 1.0). Deliberate — distinct from the
    /// plot scale, which must NOT affect physical lineweight.
    pub lw_scale:    f32,
    pub monochrome:  bool,
    /// Printable inset from each paper edge (mm). Default ~5.
    pub margins_mm:  f32,
}

impl Default for PlotConfig {
    fn default() -> Self {
        Self {
            output:      PlotTarget::PdfFile(PathBuf::new()),
            paper:       PaperSize::A3,
            orientation: Orientation::Landscape,
            area:        PlotArea::Extents,
            scale:       PlotScale::Fit,
            offset:      Offset::Center,
            lw_scale:    1.0,
            monochrome:  false,
            margins_mm:  5.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use crate::layer::{Layer, LayerTable};
    use crate::lineweight::{Lineweight, DEFAULT_LINEWEIGHT_MM};

    #[test]
    fn default_table_is_all_use_object() {
        let t = PlotStyleTable::default();
        assert_eq!(t.name, "Default");
        for aci in 0..=255u16 {
            let s = t.style(aci as u8);
            assert_eq!(s.width, PlotWidth::UseObject);
            assert_eq!(s.color, PlotColor::AsIs);
            assert_eq!(s.screening, 100);
        }
    }

    #[test]
    fn fixed_width_round_trips() {
        let mut t = PlotStyleTable::default();
        t.set_fixed_width(1, 0.70);
        assert_eq!(t.style(1).width, PlotWidth::Fixed(0.70));
        t.set_use_object(1);
        assert_eq!(t.style(1).width, PlotWidth::UseObject);
    }

    #[test]
    fn fixed_overrides_object() {
        // Object carries 0.25 mm, but the ACI-1 pen forces 0.70 mm.
        let layers = LayerTable::with_defaults();
        let mut t = PlotStyleTable::default();
        t.set_fixed_width(1, 0.70);
        let w = plot_width_mm(&t, 1, Lineweight::Custom(0.25), 0, &layers);
        assert_eq!(w, 0.70);
    }

    #[test]
    fn useobject_falls_through_to_lineweight() {
        // No pen set → the object's own lineweight is used.
        let layers = LayerTable::with_defaults();
        let t = PlotStyleTable::default();
        let w = plot_width_mm(&t, 3, Lineweight::Custom(0.13), 0, &layers);
        assert_eq!(w, 0.13);
        // And Default falls through to the document default.
        let w2 = plot_width_mm(&t, 3, Lineweight::Default, 0, &layers);
        assert_eq!(w2, DEFAULT_LINEWEIGHT_MM);
    }

    #[test]
    fn useobject_reads_layer_lineweight_via_bylayer() {
        let mut layers = LayerTable::with_defaults();
        let id = layers.add(Layer {
            name: "HEAVY".into(), color: Color::ByLayer, linetype: 0,
            lineweight: Lineweight::Custom(1.0),
            visible: true, locked: false, frozen: false, plottable: true,
        });
        let t = PlotStyleTable::default();
        let w = plot_width_mm(&t, 7, Lineweight::ByLayer, id, &layers);
        assert_eq!(w, 1.0);
    }

    #[test]
    fn ladder_is_sorted_and_starts_at_zero() {
        assert_eq!(PLOT_WIDTH_LADDER[0], 0.00);
        for w in PLOT_WIDTH_LADDER.windows(2) {
            assert!(w[1] > w[0], "ladder must be strictly increasing: {:?}", w);
        }
    }

    #[test]
    fn paper_dims_portrait() {
        assert_eq!(PaperSize::A4.dims_mm(), (210.0, 297.0));
        assert_eq!(PaperSize::A0.dims_mm(), (841.0, 1189.0));
        assert_eq!(PaperSize::Custom { w_mm: 100.0, h_mm: 200.0 }.dims_mm(), (100.0, 200.0));
    }

    #[test]
    fn config_default_is_pdf_fit_extents() {
        let c = PlotConfig::default();
        assert!(matches!(c.output, PlotTarget::PdfFile(_)));
        assert_eq!(c.scale, PlotScale::Fit);
        assert_eq!(c.area, PlotArea::Extents);
        assert_eq!(c.lw_scale, 1.0);
        assert!(!c.monochrome);
    }
}
