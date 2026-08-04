//! Scene builder — flatten a Document into paper-space primitives.
//!
//! `build_scene` is PURE and READ-ONLY on the doc: it resolves each entity's
//! plot color + physical print width, flattens geometry to straight segments /
//! fill loops / text triangles, and maps every coordinate through the
//! `PageXform`. The resulting `Scene` is what `emit` writes to PDF.
//!
//! The physical-mm invariant lives here: `width_mm` on every `Prim::Stroke` is
//! `plot_width_mm(...) × cfg.lw_scale` — a value that never touches the plot
//! scale. Two builds of the same drawing at different scales differ only in
//! point coordinates, not in stroke widths (asserted in `lib::tests`).

use cad_kernel::block::BlockRef;
use cad_kernel::color::{resolve_color, Color};
use cad_kernel::geom::Geom;
use cad_kernel::lineweight::Lineweight;
use cad_kernel::math::Vec2;
use cad_kernel::plotstyle::{PlotColor, PlotConfig, PlotStyleTable, PlotWidth};
use cad_kernel::{Document, Style};

use crate::xform::PageXform;

/// A single paper-space drawing primitive (coordinates already in page mm).
#[derive(Clone, Debug, PartialEq)]
pub enum Prim {
    /// A stroked polyline. `width_mm` is physical paper width (scale-independent).
    /// `dash_mm` is the paper-space [dash, gap, …] linetype pattern (empty = solid).
    Stroke { pts: Vec<(f64, f64)>, closed: bool, width_mm: f32, rgb: (u8, u8, u8), dash_mm: Vec<f32> },
    /// A filled region (even-odd): outer loop first, successive loops are holes.
    Fill { loops: Vec<Vec<(f64, f64)>>, rgb: (u8, u8, u8) },
    /// A triangle soup fill (text glyphs).
    Tris { tris: Vec<[(f64, f64); 3]>, rgb: (u8, u8, u8) },
}

/// The full flattened plot: page size + primitives, ready to emit.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub page_w_mm: f64,
    pub page_h_mm: f64,
    pub prims: Vec<Prim>,
    /// Entities the MVP does not flatten (dimensions) — reported to the caller.
    pub skipped_dims: usize,
}

/// Chord-error tolerance on paper (mm) for curve flattening. Tight enough that
/// facets are imperceptible in print (was 0.1 mm → visibly polygonal circles).
const CHORD_TOL_MM: f64 = 0.02;

/// Minimum segments per FULL turn, so even a small / scaled-down circle still
/// reads as round (the chord-error count can drop very low at tiny paper radii).
const MIN_SEGS_PER_TURN: f64 = 96.0;

/// Plot width for a "0.00" / Default lineweight (owner rule): a thin 0.1 mm
/// line, distinct from an explicit 0.25 mm.
const DEFAULT_PLOT_MM: f32 = 0.1;

/// Number of straight segments to approximate an arc of `sweep_abs` radians at
/// world radius `r_world` — the max of a chord-error count (≤ CHORD_TOL_MM on
/// paper) and a per-turn smoothness floor, so curves read as smooth in print.
fn curve_segments(r_world: f64, sweep_abs: f64, s: f64) -> usize {
    if sweep_abs <= 1e-9 {
        return 2;
    }
    let r_paper = (r_world * s).abs();
    // Chord-error count.
    let by_err = if r_paper <= 1e-6 {
        8
    } else {
        let ratio = (1.0 - CHORD_TOL_MM / r_paper).clamp(-1.0, 1.0);
        let theta_max = 2.0 * ratio.acos(); // max radians per segment
        if theta_max <= 1e-6 { 4096 } else { (sweep_abs / theta_max).ceil() as usize }
    };
    // Smoothness floor: at least MIN_SEGS_PER_TURN over a full circle, scaled
    // to this arc's sweep.
    let by_min = ((sweep_abs / std::f64::consts::TAU) * MIN_SEGS_PER_TURN).ceil() as usize;
    by_err.max(by_min).max(2).min(4096)
}

/// Build the paper-space scene from a document, plot table and config.
///
/// READ-ONLY on `doc`. Never mutates, never snapshots.
pub fn build_scene(doc: &Document, table: &PlotStyleTable, cfg: &PlotConfig) -> Scene {
    let (mn, mx) = resolve_extents(doc, cfg);
    let xform = PageXform::build(cfg, mn, mx);
    let bbox_diag = ((mx.x - mn.x).powi(2) + (mx.y - mn.y).powi(2)).sqrt().max(1.0);
    // Window area → clip every primitive to the picked rectangle (only the parts
    // INSIDE the window are plotted). Extents/Display → no clip.
    let clip = if let cad_kernel::plotstyle::PlotArea::Window { min, max } = cfg.area {
        Some((min, max))
    } else {
        None
    };

    let mut b = Builder {
        doc,
        table,
        cfg,
        xform,
        bbox_diag,
        clip,
        cur_dash: Vec::new(),
        scene: Scene {
            page_w_mm: xform.page_w_mm,
            page_h_mm: xform.page_h_mm,
            prims: Vec::new(),
            skipped_dims: 0,
        },
        fonts: None,
    };

    for (i, d) in doc.dobjects.iter().enumerate() {
        if !doc.is_visible(i) {
            continue;
        }
        // AutoCAD plot gating: skip non-plottable layers.
        if doc.layers.get(d.style.layer).map(|l| !l.plottable).unwrap_or(false) {
            continue;
        }
        b.emit_dobject(&d.geom, &d.style, None, 0);
    }
    b.scene
}

/// Resolve the world bbox for the configured area. Extents/Display union each
/// entity's own bbox; Window uses the two picked points.
fn resolve_extents(doc: &Document, cfg: &PlotConfig) -> (Vec2, Vec2) {
    use cad_kernel::plotstyle::PlotArea;
    if let PlotArea::Window { min, max } = cfg.area {
        return (min, max);
    }
    // Extents / Display (Display has no view rect at this layer → treat as Extents).
    let mut mn = Vec2::new(f64::INFINITY, f64::INFINITY);
    let mut mx = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut any = false;
    for (i, d) in doc.dobjects.iter().enumerate() {
        if !doc.is_visible(i) {
            continue;
        }
        if doc.layers.get(d.style.layer).map(|l| !l.plottable).unwrap_or(false) {
            continue;
        }
        let (lo, hi) = d.bbox();
        if !lo.x.is_finite() || !hi.x.is_finite() {
            continue;
        }
        mn.x = mn.x.min(lo.x); mn.y = mn.y.min(lo.y);
        mx.x = mx.x.max(hi.x); mx.y = mx.y.max(hi.y);
        any = true;
    }
    if !any {
        return (Vec2::new(0.0, 0.0), Vec2::new(1.0, 1.0));
    }
    (mn, mx)
}

struct Builder<'a> {
    doc:   &'a Document,
    table: &'a PlotStyleTable,
    cfg:   &'a PlotConfig,
    xform: PageXform,
    bbox_diag: f64,
    /// Window clip rectangle (world space), or None for Extents/Display.
    clip: Option<(Vec2, Vec2)>,
    /// The current entity's linetype dash pattern in PAPER mm (empty = solid).
    cur_dash: Vec<f32>,
    scene: Scene,
    fonts: Option<cad_text::FontManager>,
}

impl<'a> Builder<'a> {
    /// The effective ACI of a color, if it maps to one (None for truecolor).
    fn effective_aci(&self, color: Color, layer: u32) -> Option<u8> {
        match color {
            Color::Aci(i) => Some(i),
            Color::ByLayer | Color::ByBlock => match self.doc.layers.get(layer).map(|l| l.color) {
                Some(Color::Aci(i)) => Some(i),
                _ => None,
            },
            Color::TrueColorRef(_) => None,
        }
    }

    /// Resolve (rgb, aci) for a style, honouring a ByBlock substitution when
    /// inside a block instance.
    fn resolve_color_aci(
        &self,
        style: &Style,
        byblock: Option<((u8, u8, u8), Option<u8>)>,
    ) -> ((u8, u8, u8), Option<u8>) {
        if let (Color::ByBlock, Some(sub)) = (style.color, byblock) {
            return sub;
        }
        let rgb = resolve_color(style.color, style.layer, &self.doc.layers, &self.doc.truecolors);
        let aci = self.effective_aci(style.color, style.layer);
        (rgb, aci)
    }

    /// The physical print width (mm) for this style/aci — `Fixed` pen wins, else
    /// the object's own lineweight. A "0.00"/Default width (the UI shows Default /
    /// ByLayer / ByBlock as 0.00) plots as a thin **0.1 mm** line (owner rule) so
    /// it is distinct from an explicit 0.25 mm; explicit Custom widths print
    /// exactly. Multiplied by the global `lw_scale` only.
    fn width_mm(&self, style: &Style, aci: Option<u8>) -> f32 {
        let base = if let Some(a) = aci {
            match self.table.style(a).lineweight {
                PlotWidth::Fixed(w) => w,
                PlotWidth::UseObject => self.object_width_mm(style),
            }
        } else {
            // Truecolor → UseObject (never a silent hairline).
            self.object_width_mm(style)
        };
        let base = if base > 0.0 { base } else { DEFAULT_PLOT_MM };
        base * self.cfg.lw_scale
    }

    /// The object's own lineweight in mm through the ByLayer/ByBlock chain.
    /// Default / a non-Custom layer width return 0.0 (→ the 0.1 mm default above).
    fn object_width_mm(&self, style: &Style) -> f32 {
        match style.lineweight {
            Lineweight::Custom(mm) => mm,
            Lineweight::Default => 0.0,
            Lineweight::ByLayer | Lineweight::ByBlock => {
                match self.doc.layers.get(style.layer).map(|l| l.lineweight) {
                    Some(Lineweight::Custom(mm)) => mm,
                    _ => 0.0,
                }
            }
        }
    }

    /// The plot color, honouring the §1a subset: per-color plot_color override,
    /// then grayscale, then screening, then global monochrome.
    fn plot_rgb(&self, aci: Option<u8>, rgb0: (u8, u8, u8)) -> (u8, u8, u8) {
        // 1) per-color plot_color override (UseObject keeps the entity color).
        let mut rgb = rgb0;
        let mut style_gray = false;
        let mut screening = 100u8;
        if let Some(a) = aci {
            let st = self.table.style(a);
            rgb = match st.plot_color {
                PlotColor::UseObject => rgb0,
                PlotColor::Black => (0, 0, 0),
                PlotColor::Aci(i) => cad_kernel::color::aci_palette(i),
                PlotColor::Rgb(r, g, b) => (r, g, b),
            };
            style_gray = st.grayscale;
            screening = st.screening;
        }
        // 2) grayscale → luminance (Rec. 601).
        if style_gray {
            let l = (0.299 * rgb.0 as f32 + 0.587 * rgb.1 as f32 + 0.114 * rgb.2 as f32)
                .round()
                .clamp(0.0, 255.0) as u8;
            rgb = (l, l, l);
        }
        // 3) screening — tint toward white by (100 − s)%.
        if screening < 100 {
            let t = screening as f32 / 100.0;
            let mix = |c: u8| (255.0 - (255.0 - c as f32) * t).round().clamp(0.0, 255.0) as u8;
            rgb = (mix(rgb.0), mix(rgb.1), mix(rgb.2));
        }
        // 4) global monochrome wins last (plot-all-black option).
        if self.cfg.monochrome {
            return (0, 0, 0);
        }
        rgb
    }

    fn s(&self) -> f64 { self.xform.s }

    fn tf(&self, p: Vec2) -> (f64, f64) { self.xform.apply(p.x, p.y) }

    fn push_stroke(&mut self, world: &[Vec2], closed: bool, width_mm: f32, rgb: (u8, u8, u8)) {
        if world.len() < 2 {
            return;
        }
        let dash = self.cur_dash.clone();
        match self.clip {
            Some((mn, mx)) => {
                // Clip to the window; each inside run becomes its own open stroke.
                for run in clip_polyline_rect(world, closed, mn, mx) {
                    if run.len() >= 2 {
                        let pts: Vec<(f64, f64)> = run.iter().map(|&p| self.tf(p)).collect();
                        self.scene.prims.push(Prim::Stroke {
                            pts, closed: false, width_mm, rgb, dash_mm: dash.clone(),
                        });
                    }
                }
            }
            None => {
                let pts: Vec<(f64, f64)> = world.iter().map(|&p| self.tf(p)).collect();
                self.scene.prims.push(Prim::Stroke { pts, closed, width_mm, rgb, dash_mm: dash });
            }
        }
    }

    /// The entity's linetype dash pattern converted to PAPER millimetres:
    /// world dash/gap lengths × the plot scale × the object's linetype scale.
    /// Resolves the style's own linetype, falling back to the layer's. Empty =
    /// solid (continuous).
    fn linetype_dash_mm(&self, style: &Style) -> Vec<f32> {
        let lt = self.doc.linetypes.get(style.linetype).or_else(|| {
            self.doc.layers.get(style.layer).and_then(|l| self.doc.linetypes.get(l.linetype))
        });
        let Some(lt) = lt else { return Vec::new() };
        if lt.pattern.is_empty() {
            return Vec::new();
        }
        let sc = (style.linetype_scale.max(1e-4)) as f64 * self.xform.s;
        lt.pattern.iter().map(|&seg| ((seg.abs() as f64) * sc) as f32).collect()
    }

    /// Flatten + emit one entity. `byblock` supplies the ByBlock color substitute
    /// while recursing into a block; `depth` caps block nesting.
    fn emit_dobject(
        &mut self,
        g: &Geom,
        style: &Style,
        byblock: Option<((u8, u8, u8), Option<u8>)>,
        depth: u32,
    ) {
        let (rgb0, aci) = self.resolve_color_aci(style, byblock);
        let rgb = self.plot_rgb(aci, rgb0);
        let w = self.width_mm(style, aci);
        let s = self.s();
        // Resolve this entity's linetype dash once; push_stroke applies it.
        self.cur_dash = self.linetype_dash_mm(style);

        match g {
            Geom::Line(l) => self.push_stroke(&[l.a, l.b], false, w, rgb),

            Geom::Circle(c) => {
                let n = curve_segments(c.radius, std::f64::consts::TAU, s);
                let pts = sample_circle(c.center, c.radius, n);
                self.push_stroke(&pts, true, w, rgb);
            }

            Geom::Arc(a) => {
                let n = curve_segments(a.radius, a.sweep_angle.abs(), s);
                let pts = sample_arc(a.center, a.radius, a.start_angle, a.sweep_angle, n);
                self.push_stroke(&pts, false, w, rgb);
            }

            Geom::Ellipse(e) => {
                let n = curve_segments(e.semi_major(), std::f64::consts::TAU, s);
                let pts: Vec<Vec2> = (0..n)
                    .map(|i| e.point_at(i as f64 / n as f64 * std::f64::consts::TAU))
                    .collect();
                self.push_stroke(&pts, true, w, rgb);
            }

            Geom::EllipseArc(ea) => {
                let n = curve_segments(ea.ellipse.semi_major(), ea.sweep_param.abs(), s).max(4);
                let pts: Vec<Vec2> = (0..=n)
                    .map(|i| {
                        let t = ea.start_param + ea.sweep_param * (i as f64 / n as f64);
                        ea.ellipse.point_at(t)
                    })
                    .collect();
                self.push_stroke(&pts, false, w, rgb);
            }

            Geom::Point(p) => {
                // Small plus marker. PDSIZE>0 = absolute world half-size, else a
                // fraction of the drawing diagonal.
                let hs = if p.size > 0.0 { p.size as f64 } else { self.bbox_diag * 0.004 };
                let c = p.location;
                self.push_stroke(&[Vec2::new(c.x - hs, c.y), Vec2::new(c.x + hs, c.y)], false, w, rgb);
                self.push_stroke(&[Vec2::new(c.x, c.y - hs), Vec2::new(c.x, c.y + hs)], false, w, rgb);
            }

            Geom::Polyline(p) => {
                let pts = flatten_polyline(p, s);
                if pts.len() >= 2 {
                    self.push_stroke(&pts, p.closed, w, rgb);
                }
            }

            Geom::Spline(sp) => {
                let n = curve_segments(self.bbox_diag * 0.5, std::f64::consts::TAU, s).clamp(32, 512);
                let pts = sp.tessellate(n);
                self.push_stroke(&pts, false, w, rgb);
            }

            Geom::Wall(wl) => {
                if let Some((left, right)) = wl.face_polylines(24) {
                    self.push_stroke(&left, false, w, rgb);
                    self.push_stroke(&right, false, w, rgb);
                }
            }

            Geom::Hatch(h) => {
                let loops = cad_kernel::resolve_hatch_loops(h, self.doc);
                if loops.is_empty() {
                    return;
                }
                match h.pattern {
                    cad_kernel::geom::HatchPattern::Solid => {
                        let mapped: Vec<Vec<(f64, f64)>> = loops
                            .iter()
                            .filter_map(|lp| {
                                // Window clip → Sutherland-Hodgman against the rect.
                                let lp2 = match self.clip {
                                    Some((mn, mx)) => {
                                        let c = clip_polygon_rect(lp, mn, mx);
                                        if c.len() < 3 { return None; }
                                        c
                                    }
                                    None => lp.clone(),
                                };
                                Some(lp2.iter().map(|&p| self.tf(p)).collect())
                            })
                            .collect();
                        if !mapped.is_empty() {
                            self.scene.prims.push(Prim::Fill { loops: mapped, rgb });
                        }
                    }
                    // Pattern hatches: MVP strokes the boundary loops (no line-fill
                    // clipping yet — that's P2). Avoids a wrong solid blob.
                    cad_kernel::geom::HatchPattern::Pattern { .. } => {
                        for lp in &loops {
                            self.push_stroke(lp, true, w.max(0.0), rgb);
                        }
                    }
                }
            }

            Geom::Text(t) => self.emit_text(t, rgb),

            Geom::BlockRef(br) => {
                if depth < 8 {
                    self.emit_blockref(br, (rgb0, aci), depth + 1);
                }
            }

            // Dimensions need the app-layer DimStyle geometry generator; MVP
            // skips them (reported to the caller). P2 explodes dims to primitives.
            Geom::Dimension(_) => self.scene.skipped_dims += 1,
        }
    }

    fn emit_blockref(&mut self, br: &BlockRef, parent: ((u8, u8, u8), Option<u8>), depth: u32) {
        let Some(block) = self.doc.blocks.get(br.block) else { return };
        // Clone the child geoms + styles out so we don't hold a borrow of the
        // block table across the recursive &mut self calls.
        let base = block.base;
        let children: Vec<(Geom, Style)> = block
            .dobjects
            .iter()
            .map(|d| (br.transform_geom(&d.geom, base), d.style))
            .collect();
        for (g, style) in &children {
            // ByBlock children inherit the instance's resolved color.
            self.emit_dobject(g, style, Some(parent), depth);
        }
    }

    fn emit_text(&mut self, t: &cad_kernel::text::Text, rgb: (u8, u8, u8)) {
        // Lazily build the font manager on first text; skip text if fonts aren't
        // ready (e.g. headless with no system fonts).
        if self.fonts.is_none() {
            self.fonts = Some(cad_text::FontManager::new());
        }
        let ready = self.fonts.as_ref().map(|f| f.is_ready()).unwrap_or(false);
        if !ready {
            return;
        }
        // Resolve the font: entity override else the text style's font.
        let font_name: String = if !t.font_name.is_empty() {
            t.font_name.clone()
        } else {
            self.doc.text_styles.get(t.style).map(|s| s.font_name.clone()).unwrap_or_default()
        };
        let req = cad_text::TextRequest {
            text: &t.text,
            font_name: &font_name,
            position: t.position,
            height: t.height,
            angle: t.angle,
            h_align: t.h_align,
            v_align: t.v_align,
            fill_mode: cad_text::FillMode::Fill,
            slant: t.oblique,
            x_scale: t.width_factor,
        };
        let glyphs = self.fonts.as_mut().unwrap().render(&req);
        if glyphs.is_empty() {
            return;
        }
        let tris: Vec<[(f64, f64); 3]> = glyphs
            .fills
            .iter()
            // Window clip: keep glyph triangles fully inside the rect (approx).
            .filter(|tri| match self.clip {
                Some((mn, mx)) => tri.iter().all(|p| {
                    p.x >= mn.x && p.x <= mx.x && p.y >= mn.y && p.y <= mx.y
                }),
                None => true,
            })
            .map(|tri| [self.tf(tri[0]), self.tf(tri[1]), self.tf(tri[2])])
            .collect();
        if !tris.is_empty() {
            self.scene.prims.push(Prim::Tris { tris, rgb });
        }
    }
}

// ---- geometry samplers (world space) ----

fn sample_circle(center: Vec2, radius: f64, n: usize) -> Vec<Vec2> {
    (0..n)
        .map(|i| {
            let a = i as f64 / n as f64 * std::f64::consts::TAU;
            Vec2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
        })
        .collect()
}

fn sample_arc(center: Vec2, radius: f64, start: f64, sweep: f64, n: usize) -> Vec<Vec2> {
    let n = n.max(1);
    (0..=n)
        .map(|i| {
            let a = start + sweep * (i as f64 / n as f64);
            Vec2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
        })
        .collect()
}

// ---- window clipping (world space) ----

/// Clip a segment to an axis-aligned rect (Liang-Barsky). Returns the visible
/// sub-segment, or None if fully outside.
fn clip_seg(a: Vec2, b: Vec2, mn: Vec2, mx: Vec2) -> Option<(Vec2, Vec2)> {
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let p = [-dx, dx, -dy, dy];
    let q = [a.x - mn.x, mx.x - a.x, a.y - mn.y, mx.y - a.y];
    for i in 0..4 {
        if p[i].abs() < 1e-12 {
            if q[i] < 0.0 {
                return None; // parallel to this edge and outside it
            }
        } else {
            let r = q[i] / p[i];
            if p[i] < 0.0 {
                if r > t1 { return None; }
                if r > t0 { t0 = r; }
            } else {
                if r < t0 { return None; }
                if r < t1 { t1 = r; }
            }
        }
    }
    Some((
        Vec2::new(a.x + t0 * dx, a.y + t0 * dy),
        Vec2::new(a.x + t1 * dx, a.y + t1 * dy),
    ))
}

/// Clip a polyline to a rect, returning the visible runs (each an open polyline).
fn clip_polyline_rect(pts: &[Vec2], closed: bool, mn: Vec2, mx: Vec2) -> Vec<Vec<Vec2>> {
    let n = pts.len();
    if n < 2 {
        return Vec::new();
    }
    let mut segs: Vec<(Vec2, Vec2)> = Vec::with_capacity(n);
    for i in 0..n - 1 {
        segs.push((pts[i], pts[i + 1]));
    }
    if closed {
        segs.push((pts[n - 1], pts[0]));
    }
    let mut runs: Vec<Vec<Vec2>> = Vec::new();
    let mut cur: Vec<Vec2> = Vec::new();
    for (a, b) in segs {
        match clip_seg(a, b, mn, mx) {
            Some((ca, cb)) => {
                if cur.is_empty() {
                    cur.push(ca);
                    cur.push(cb);
                } else if (*cur.last().unwrap() - ca).len() < 1e-7 {
                    cur.push(cb); // contiguous → extend the run
                } else {
                    runs.push(std::mem::take(&mut cur));
                    cur.push(ca);
                    cur.push(cb);
                }
            }
            None => {
                if !cur.is_empty() {
                    runs.push(std::mem::take(&mut cur));
                }
            }
        }
    }
    if !cur.is_empty() {
        runs.push(cur);
    }
    runs
}

/// Clip a polygon to an axis-aligned rect (Sutherland-Hodgman).
fn clip_polygon_rect(poly: &[Vec2], mn: Vec2, mx: Vec2) -> Vec<Vec2> {
    if poly.len() < 3 {
        return Vec::new();
    }
    // (axis-kind, boundary value): 0 = x≥mn.x, 1 = x≤mx.x, 2 = y≥mn.y, 3 = y≤mx.y.
    let planes: [(u8, f64); 4] = [(0, mn.x), (1, mx.x), (2, mn.y), (3, mx.y)];
    let mut out = poly.to_vec();
    for (kind, val) in planes {
        if out.is_empty() {
            break;
        }
        let inp = std::mem::take(&mut out);
        let inside = |p: Vec2| match kind {
            0 => p.x >= val,
            1 => p.x <= val,
            2 => p.y >= val,
            _ => p.y <= val,
        };
        let intersect = |a: Vec2, b: Vec2| {
            let t = match kind {
                0 | 1 => {
                    let d = b.x - a.x;
                    if d.abs() < 1e-12 { 0.0 } else { (val - a.x) / d }
                }
                _ => {
                    let d = b.y - a.y;
                    if d.abs() < 1e-12 { 0.0 } else { (val - a.y) / d }
                }
            };
            Vec2::new(a.x + t * (b.x - a.x), a.y + t * (b.y - a.y))
        };
        let m = inp.len();
        for i in 0..m {
            let cur = inp[i];
            let prev = inp[(i + m - 1) % m];
            let (ci, pi) = (inside(cur), inside(prev));
            if ci {
                if !pi {
                    out.push(intersect(prev, cur));
                }
                out.push(cur);
            } else if pi {
                out.push(intersect(prev, cur));
            }
        }
    }
    out
}

/// Flatten a polyline (with DXF bulges) into a single world point list.
fn flatten_polyline(p: &cad_kernel::geom::Polyline, s: f64) -> Vec<Vec2> {
    let n = p.vertices.len();
    if n == 0 {
        return Vec::new();
    }
    let mut out: Vec<Vec2> = Vec::with_capacity(n + 1);
    out.push(p.vertices[0].pos);
    let seg_count = if p.closed { n } else { n - 1 };
    for i in 0..seg_count {
        let v0 = &p.vertices[i];
        let v1 = &p.vertices[(i + 1) % n];
        if v0.bulge.abs() < 1e-9 {
            out.push(v1.pos);
        } else if let Some((c, r, sa, sw)) = cad_kernel::bulge_arc(v0.pos, v1.pos, v0.bulge) {
            let segs = curve_segments(r, sw.abs(), s);
            // skip i=0 (already have v0.pos), include endpoint.
            for k in 1..=segs {
                let a = sa + sw * (k as f64 / segs as f64);
                out.push(Vec2::new(c.x + r * a.cos(), c.y + r * a.sin()));
            }
        } else {
            out.push(v1.pos);
        }
    }
    out
}
