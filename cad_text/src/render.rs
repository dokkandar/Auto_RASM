//! Per-font renderer: shape a string, tessellate its glyphs, and lay them out
//! into WORLD-space fill triangles + outline segments.
//!
//! Coordinates are y-up throughout (font units are y-up, and our CAD world is
//! y-up), so no vertical flip is needed — the app's world→screen transform
//! handles that downstream.

use std::collections::HashMap;

use cad_kernel::text::{HAlign, VAlign};
use cad_kernel::Vec2;
use lyon::math::point as lpoint;
use lyon::path::{Path as LPath, PathEvent};
use lyon::tessellation::{
    BuffersBuilder, FillOptions, FillRule, FillTessellator, FillVertex, VertexBuffers,
};

use crate::{FillMode, RenderedGlyphs, TextRequest};

/// Tessellated geometry for ONE glyph, in font units, glyph-local (origin at the
/// glyph's baseline pen point). Cached so each glyph is tessellated once ever.
struct GlyphGeom {
    fills: Vec<[Vec2; 3]>,
    /// Closed perimeter contours (font units, glyph-local).
    outlines: Vec<Vec<Vec2>>,
}

/// A loaded font + its glyph cache.
pub(crate) struct TextRenderer {
    // `_data` is leaked to `'static` so `shaper`/`face` can borrow it for the
    // program lifetime (fonts are loaded once and never freed — small, fixed).
    _data: &'static [u8],
    shaper: rustybuzz::Face<'static>,
    face: ttf_parser::Face<'static>,
    upm: f64,
    ascender: f64,
    descender: f64,
    line_gap: f64,
    cache: HashMap<u16, GlyphGeom>,
}

impl TextRenderer {
    /// Parse font bytes into a renderer. `None` if the bytes aren't a usable
    /// font. The bytes are leaked to `'static` (one-time, program-lifetime).
    pub fn from_bytes(bytes: Vec<u8>) -> Option<Self> {
        let data: &'static [u8] = Box::leak(bytes.into_boxed_slice());
        let shaper = rustybuzz::Face::from_slice(data, 0)?;
        let face = ttf_parser::Face::parse(data, 0).ok()?;
        let upm = face.units_per_em() as f64;
        if upm <= 0.0 {
            return None;
        }
        let ascender = face.ascender() as f64;
        let descender = face.descender() as f64;
        let line_gap = face.line_gap() as f64;
        Some(TextRenderer {
            _data: data,
            shaper,
            face,
            upm,
            ascender,
            descender,
            line_gap,
            cache: HashMap::new(),
        })
    }

    /// Render a request to world-space geometry. Empty result for empty text.
    pub fn render(&mut self, req: &TextRequest<'_>) -> RenderedGlyphs {
        let mut out = RenderedGlyphs::default();
        if req.text.is_empty() {
            return out;
        }
        let s = req.height / self.upm; // font units → world units
        let line_h = self.ascender - self.descender + self.line_gap; // font units

        // Lay out each line; collect (glyph_id, pen_x, base_y) in font units,
        // remembering each line's advance width for horizontal alignment.
        struct Placed {
            gid: u16,
            x: f64,
            y: f64,
        }
        let mut placed: Vec<Placed> = Vec::new();
        let mut line_of: Vec<usize> = Vec::new(); // index into line_widths per placed
        let mut line_widths: Vec<f64> = Vec::new();

        for (li, line) in req.text.split('\n').enumerate() {
            let base_y = -(li as f64) * line_h;
            let (glyphs, width) = self.shape_line(line);
            line_widths.push(width);
            for g in glyphs {
                line_of.push(li);
                placed.push(Placed {
                    gid: g.0,
                    x: g.1,
                    y: base_y + g.2,
                });
            }
        }

        // Vertical block offset (font units) — v1 aligns off the FIRST line's
        // baseline metrics; multi-line block centering is refined later.
        let v_off = match req.v_align {
            VAlign::Baseline => 0.0,
            VAlign::Top => -self.ascender,
            VAlign::Middle => -(self.ascender + self.descender) * 0.5,
            VAlign::Bottom => -self.descender,
        };

        let (sin, cos) = req.angle.sin_cos();
        let pos = req.position;
        let slant_tan = req.slant.tan();
        let x_scale = if req.x_scale.abs() < 1e-6 { 1.0 } else { req.x_scale };
        // font-unit layout point → world point: width-scale + italic shear, then
        // uniform scale, rotate, translate.
        let to_world = |lx: f64, ly: f64| -> Vec2 {
            let sheared_x = lx * x_scale + ly * slant_tan;
            let qx = sheared_x * s;
            let qy = ly * s;
            Vec2::new(
                pos.x + qx * cos - qy * sin,
                pos.y + qx * sin + qy * cos,
            )
        };

        let mut min = Vec2::new(f64::INFINITY, f64::INFINITY);
        let mut max = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);

        for (idx, g) in placed.iter().enumerate() {
            // Ensure the glyph is tessellated + cached (disjoint-borrow safe).
            if !self.cache.contains_key(&g.gid) {
                let geom = Self::tessellate_glyph(&self.face, g.gid, self.upm);
                self.cache.insert(g.gid, geom);
            }
            let geom = &self.cache[&g.gid];

            let li = line_of[idx];
            let w = line_widths[li];
            let h_off = match req.h_align {
                HAlign::Left => 0.0,
                HAlign::Center => -w * 0.5,
                HAlign::Right => -w,
            };
            let ox = g.x + h_off;
            let oy = g.y + v_off;

            // Fill mode emits triangles AND the perimeter (the app strokes the
            // perimeter with a thin anti-aliased line to smooth the hard fill
            // edge). Outline mode emits the perimeter only.
            if matches!(req.fill_mode, FillMode::Fill) {
                for tri in &geom.fills {
                    let a = to_world(ox + tri[0].x, oy + tri[0].y);
                    let b = to_world(ox + tri[1].x, oy + tri[1].y);
                    let c = to_world(ox + tri[2].x, oy + tri[2].y);
                    for p in [a, b, c] {
                        min = Vec2::new(min.x.min(p.x), min.y.min(p.y));
                        max = Vec2::new(max.x.max(p.x), max.y.max(p.y));
                    }
                    out.fills.push([a, b, c]);
                }
            }
            for contour in &geom.outlines {
                let mut wc: Vec<Vec2> = Vec::with_capacity(contour.len());
                for p in contour {
                    let w = to_world(ox + p.x, oy + p.y);
                    min = Vec2::new(min.x.min(w.x), min.y.min(w.y));
                    max = Vec2::new(max.x.max(w.x), max.y.max(w.y));
                    wc.push(w);
                }
                out.outlines.push(wc);
            }
        }

        if out.is_empty() {
            out.bbox = (Vec2::ZERO, Vec2::ZERO);
        } else {
            out.bbox = (min, max);
        }
        // Widest line's pen advance in world units (font units × scale). Unlike
        // bbox this includes trailing-space advance, so callers can position
        // following content (e.g. trim an underline past a list marker).
        out.advance = line_widths.iter().cloned().fold(0.0_f64, f64::max) * s;
        out
    }

    /// Shape one line (bidi-aware) → `(glyph_id, pen_x, y_offset)` in font units,
    /// plus the total advance width. Runs are placed in visual (left→right)
    /// order, so Arabic/Hebrew inside Latin lands correctly.
    fn shape_line(&self, line: &str) -> (Vec<(u16, f64, f64)>, f64) {
        let mut glyphs: Vec<(u16, f64, f64)> = Vec::new();
        let mut pen_x = 0.0_f64;
        if line.is_empty() {
            return (glyphs, 0.0);
        }

        let bidi = unicode_bidi::BidiInfo::new(line, None);
        let para = match bidi.paragraphs.first() {
            Some(p) => p,
            None => return (glyphs, 0.0),
        };
        let (levels, runs) = bidi.visual_runs(para, para.range.clone());

        for run in runs {
            let run_text = &line[run.clone()];
            let rtl = levels[run.start].is_rtl();
            let mut buf = rustybuzz::UnicodeBuffer::new();
            buf.push_str(run_text);
            buf.set_direction(if rtl {
                rustybuzz::Direction::RightToLeft
            } else {
                rustybuzz::Direction::LeftToRight
            });
            let shaped = rustybuzz::shape(&self.shaper, &[], buf);
            let infos = shaped.glyph_infos();
            let positions = shaped.glyph_positions();
            for (info, position) in infos.iter().zip(positions.iter()) {
                let gx = pen_x + position.x_offset as f64;
                let gy = position.y_offset as f64;
                glyphs.push((info.glyph_id as u16, gx, gy));
                pen_x += position.x_advance as f64;
            }
        }
        (glyphs, pen_x)
    }

    /// Tessellate one glyph into fill triangles + smooth outline contours, in
    /// font units, glyph-local. BOTH derive from the SAME flattened contours:
    /// the beziers are flattened once (fine tolerance), consecutive duplicate
    /// points are dropped, and the fill is a NonZero tessellation of those
    /// LINE-ONLY contours — far more robust than tessellating raw beziers (some
    /// fonts' curve/self-intersecting glyphs made lyon drop the fill, leaving
    /// only a broken-looking outline), and guaranteed consistent with the stroke.
    fn tessellate_glyph(face: &ttf_parser::Face, gid: u16, upm: f64) -> GlyphGeom {
        let mut collector = OutlineCollector::new();
        face.outline_glyph(ttf_parser::GlyphId(gid), &mut collector);
        let path = collector.finish();

        // 1) Flatten → deduped closed contours. Fine tolerance (~0.015% em) so
        // curves stay smooth even on large / zoomed text; `eps` only removes
        // genuinely coincident points (degenerate edges break the tessellator),
        // never real curve detail.
        let tol = (upm / 6000.0).max(0.15) as f32;
        let eps = 0.05_f64;
        let mut outlines: Vec<Vec<Vec2>> = Vec::new();
        let mut cur: Vec<Vec2> = Vec::new();
        // Iterate the RAW events and flatten each curve segment EXPLICITLY with
        // lyon's per-segment flattener — so curves can never be silently dropped
        // (which produced the faceting).
        let mut add = |cur: &mut Vec<Vec2>, x: f32, y: f32| {
            // Reject non-finite coords (a degenerate curve can flatten to
            // NaN/∞) — those drew as long stray lines shooting off the glyph.
            if !x.is_finite() || !y.is_finite() {
                return;
            }
            let p = Vec2::new(x as f64, y as f64);
            if cur.last().map_or(true, |q: &Vec2| (q.x - p.x).abs() > eps
                || (q.y - p.y).abs() > eps) {
                cur.push(p);
            }
        };
        for evt in path.iter() {
            match evt {
                PathEvent::Begin { at } => {
                    cur = Vec::new();
                    add(&mut cur, at.x, at.y);
                }
                PathEvent::Line { to, .. } => add(&mut cur, to.x, to.y),
                PathEvent::Quadratic { from, ctrl, to } => {
                    let seg = lyon::geom::QuadraticBezierSegment { from, ctrl, to };
                    seg.for_each_flattened(tol, &mut |l: &lyon::geom::LineSegment<f32>| {
                        add(&mut cur, l.to.x, l.to.y);
                    });
                }
                PathEvent::Cubic { from, ctrl1, ctrl2, to } => {
                    let seg = lyon::geom::CubicBezierSegment { from, ctrl1, ctrl2, to };
                    seg.for_each_flattened(tol, &mut |l: &lyon::geom::LineSegment<f32>| {
                        add(&mut cur, l.to.x, l.to.y);
                    });
                }
                PathEvent::End { .. } => {
                    // Drop a trailing point coincident with the start (the
                    // closing edge is implicit).
                    if cur.len() >= 2 && cur[0].dist(cur[cur.len() - 1]) < eps {
                        cur.pop();
                    }
                    if cur.len() >= 3 {
                        outlines.push(std::mem::take(&mut cur));
                    } else {
                        cur.clear();
                    }
                }
            }
        }

        // 2) Fill: NonZero tessellation of the flattened contours as a line-only
        //    lyon path.
        let mut fills: Vec<[Vec2; 3]> = Vec::new();
        if !outlines.is_empty() {
            let mut fb = LPath::builder();
            for c in &outlines {
                fb.begin(lpoint(c[0].x as f32, c[0].y as f32));
                for p in &c[1..] {
                    fb.line_to(lpoint(p.x as f32, p.y as f32));
                }
                fb.end(true);
            }
            let fill_path = fb.build();
            let mut buffers: VertexBuffers<[f32; 2], u32> = VertexBuffers::new();
            let mut tess = FillTessellator::new();
            let opts = FillOptions::default().with_fill_rule(FillRule::NonZero);
            if tess.tessellate_path(
                &fill_path, &opts,
                &mut BuffersBuilder::new(&mut buffers, |v: FillVertex| {
                    let p = v.position();
                    [p.x, p.y]
                }),
            ).is_ok() {
                let idx = &buffers.indices;
                let vtx = &buffers.vertices;
                let mut i = 0;
                while i + 3 <= idx.len() {
                    let a = vtx[idx[i] as usize];
                    let b = vtx[idx[i + 1] as usize];
                    let c = vtx[idx[i + 2] as usize];
                    fills.push([
                        Vec2::new(a[0] as f64, a[1] as f64),
                        Vec2::new(b[0] as f64, b[1] as f64),
                        Vec2::new(c[0] as f64, c[1] as f64),
                    ]);
                    i += 3;
                }
            }
        }

        GlyphGeom { fills, outlines }
    }
}

/// Feeds a glyph outline into a lyon path (fill + flattening both derive from
/// it). Font units.
struct OutlineCollector {
    builder: lyon::path::path::Builder,
    open: bool,
}

impl OutlineCollector {
    fn new() -> Self {
        OutlineCollector { builder: LPath::builder(), open: false }
    }

    fn finish(mut self) -> LPath {
        if self.open {
            self.builder.end(true);
        }
        self.builder.build()
    }
}

impl ttf_parser::OutlineBuilder for OutlineCollector {
    fn move_to(&mut self, x: f32, y: f32) {
        if self.open {
            self.builder.end(true);
        }
        self.builder.begin(lpoint(x, y));
        self.open = true;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.builder.line_to(lpoint(x, y));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.builder.quadratic_bezier_to(lpoint(x1, y1), lpoint(x, y));
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.builder.cubic_bezier_to(lpoint(x1, y1), lpoint(x2, y2), lpoint(x, y));
    }

    fn close(&mut self) {
        if self.open {
            self.builder.end(true);
            self.open = false;
        }
    }
}
