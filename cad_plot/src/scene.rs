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
use cad_kernel::lineweight::resolve_lineweight;
use cad_kernel::math::Vec2;
use cad_kernel::plotstyle::{plot_width_mm, PlotColor, PlotConfig, PlotStyleTable};
use cad_kernel::{Document, Style};

use crate::xform::PageXform;

/// A single paper-space drawing primitive (coordinates already in page mm).
#[derive(Clone, Debug, PartialEq)]
pub enum Prim {
    /// A stroked polyline. `width_mm` is physical paper width (scale-independent).
    Stroke { pts: Vec<(f64, f64)>, closed: bool, width_mm: f32, rgb: (u8, u8, u8) },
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

/// Chord-error tolerance on paper (mm) for curve flattening.
const CHORD_TOL_MM: f64 = 0.1;

/// Number of straight segments to approximate an arc of `sweep_abs` radians at
/// world radius `r_world`, so the chord error on paper stays under CHORD_TOL_MM.
fn curve_segments(r_world: f64, sweep_abs: f64, s: f64) -> usize {
    let r_paper = (r_world * s).abs();
    if r_paper <= 1e-6 || sweep_abs <= 1e-9 {
        return 2;
    }
    let ratio = (1.0 - CHORD_TOL_MM / r_paper).clamp(-1.0, 1.0);
    let theta_max = 2.0 * ratio.acos(); // max radians per segment
    if theta_max <= 1e-6 {
        return 512;
    }
    ((sweep_abs / theta_max).ceil() as usize).clamp(4, 512)
}

/// Build the paper-space scene from a document, plot table and config.
///
/// READ-ONLY on `doc`. Never mutates, never snapshots.
pub fn build_scene(doc: &Document, table: &PlotStyleTable, cfg: &PlotConfig) -> Scene {
    let (mn, mx) = resolve_extents(doc, cfg);
    let xform = PageXform::build(cfg, mn, mx);
    let bbox_diag = ((mx.x - mn.x).powi(2) + (mx.y - mn.y).powi(2)).sqrt().max(1.0);

    let mut b = Builder {
        doc,
        table,
        cfg,
        xform,
        bbox_diag,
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
    /// the object's own lineweight. Multiplied by the global `lw_scale` only.
    fn width_mm(&self, style: &Style, aci: Option<u8>) -> f32 {
        let base = match aci {
            Some(a) => plot_width_mm(self.table, a, style.lineweight, style.layer, &self.doc.layers),
            // Truecolor → UseObject (never a silent hairline).
            None => resolve_lineweight(style.lineweight, style.layer, &self.doc.layers),
        };
        base * self.cfg.lw_scale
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
        let pts: Vec<(f64, f64)> = world.iter().map(|&p| self.tf(p)).collect();
        self.scene.prims.push(Prim::Stroke { pts, closed, width_mm, rgb });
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
                            .map(|lp| lp.iter().map(|&p| self.tf(p)).collect())
                            .collect();
                        self.scene.prims.push(Prim::Fill { loops: mapped, rgb });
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
