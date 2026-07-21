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
use lyon::path::Path as LPath;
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
                let geom = Self::tessellate_glyph(&self.face, g.gid);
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

    /// Tessellate one glyph's outline into fill triangles + outline segments,
    /// in font units, glyph-local. Beziers are flattened for the outline and
    /// handed to lyon (NonZero) for the fill.
    fn tessellate_glyph(face: &ttf_parser::Face, gid: u16) -> GlyphGeom {
        let mut collector = OutlineCollector::new();
        face.outline_glyph(ttf_parser::GlyphId(gid), &mut collector);
        let (path, contours) = collector.finish();

        // Fill: lyon NonZero (the TrueType winding rule).
        let mut fills: Vec<[Vec2; 3]> = Vec::new();
        let mut buffers: VertexBuffers<[f32; 2], u32> = VertexBuffers::new();
        let mut tess = FillTessellator::new();
        let opts = FillOptions::default().with_fill_rule(FillRule::NonZero);
        let ok = tess
            .tessellate_path(
                &path,
                &opts,
                &mut BuffersBuilder::new(&mut buffers, |v: FillVertex| {
                    let p = v.position();
                    [p.x, p.y]
                }),
            )
            .is_ok();
        if ok {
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

        // Outline: keep each contour as a closed polyline (the caller closes
        // it), so strokes get proper joins.
        let outlines: Vec<Vec<Vec2>> = contours.into_iter().filter(|c| c.len() >= 2).collect();

        GlyphGeom { fills, outlines }
    }
}

/// Collects a glyph outline into BOTH a lyon path (for fill) and flattened
/// polyline contours (for the outline stroke), in font units.
struct OutlineCollector {
    builder: lyon::path::path::Builder,
    open: bool,
    contours: Vec<Vec<Vec2>>,
    cur: Vec<Vec2>,
    last: Vec2,
}

impl OutlineCollector {
    fn new() -> Self {
        OutlineCollector {
            builder: LPath::builder(),
            open: false,
            contours: Vec::new(),
            cur: Vec::new(),
            last: Vec2::ZERO,
        }
    }

    fn flush_contour(&mut self) {
        if self.open {
            self.builder.end(true);
            self.open = false;
        }
        if self.cur.len() > 1 {
            self.contours.push(std::mem::take(&mut self.cur));
        } else {
            self.cur.clear();
        }
    }

    fn finish(mut self) -> (LPath, Vec<Vec<Vec2>>) {
        self.flush_contour();
        (self.builder.build(), self.contours)
    }
}

impl ttf_parser::OutlineBuilder for OutlineCollector {
    fn move_to(&mut self, x: f32, y: f32) {
        self.flush_contour();
        self.builder.begin(lpoint(x, y));
        self.open = true;
        let p = Vec2::new(x as f64, y as f64);
        self.cur.push(p);
        self.last = p;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.builder.line_to(lpoint(x, y));
        let p = Vec2::new(x as f64, y as f64);
        self.cur.push(p);
        self.last = p;
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.builder
            .quadratic_bezier_to(lpoint(x1, y1), lpoint(x, y));
        let p0 = self.last;
        let c = Vec2::new(x1 as f64, y1 as f64);
        let p1 = Vec2::new(x as f64, y as f64);
        const N: usize = 8;
        for i in 1..=N {
            let t = i as f64 / N as f64;
            let it = 1.0 - t;
            let pt = p0 * (it * it) + c * (2.0 * it * t) + p1 * (t * t);
            self.cur.push(pt);
        }
        self.last = p1;
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.builder
            .cubic_bezier_to(lpoint(x1, y1), lpoint(x2, y2), lpoint(x, y));
        let p0 = self.last;
        let c1 = Vec2::new(x1 as f64, y1 as f64);
        let c2 = Vec2::new(x2 as f64, y2 as f64);
        let p1 = Vec2::new(x as f64, y as f64);
        const N: usize = 12;
        for i in 1..=N {
            let t = i as f64 / N as f64;
            let it = 1.0 - t;
            let pt = p0 * (it * it * it)
                + c1 * (3.0 * it * it * t)
                + c2 * (3.0 * it * t * t)
                + p1 * (t * t * t);
            self.cur.push(pt);
        }
        self.last = p1;
    }

    fn close(&mut self) {
        if self.open {
            self.builder.end(true);
            self.open = false;
        }
        if self.cur.len() > 1 {
            self.contours.push(std::mem::take(&mut self.cur));
        } else {
            self.cur.clear();
        }
    }
}
