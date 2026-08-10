// VectorPrimitive — shape-agnostic intermediate representation for export.
//
// Every Geom variant converts to one or more VectorPrimitive items via
// `Geom::to_vector_primitives()`. Exporters (PDF, SVG, DXF, PNG) consume
// these generically — no per-shape-type dispatch.
//
// Primitives are GEOMETRY ONLY. Color, lineweight, dash, and CTB overrides
// are resolved separately by the caller and applied at emit time.

use crate::Document;
use crate::geom::{Geom, HatchPattern};
use crate::math::Vec2;

/// A single drawing primitive — geometry only, no style.
#[derive(Clone, Debug, PartialEq)]
pub enum VectorPrimitive {
    /// A straight line segment from p0 to p1.
    Segment { p0: Vec2, p1: Vec2 },
    /// A circular arc. `sweep_angle` is CCW in radians.
    Arc { center: Vec2, radius: f64, start_angle: f64, sweep_angle: f64 },
    /// A full circle.
    Circle { center: Vec2, radius: f64 },
    /// An elliptical arc. `major` is the semi-major axis vector.
    EllipseArc { center: Vec2, major: Vec2, ratio: f64, start_param: f64, sweep_param: f64 },
    /// A NURBS spline curve.
    Spline { degree: usize, control_points: Vec<Vec2>, closed: bool },
    /// Single-line text entity.
    Text { position: Vec2, content: String, height: f64, rotation: f64 },
    /// A point marker.
    Point { position: Vec2, size: f64 },
    /// A filled polygon region. `outer` is the boundary; `holes` are cutouts.
    FilledPolygon { outer: Vec<Vec2>, holes: Vec<Vec<Vec2>> },
    /// A viewport frame rectangle on paper.
    ViewportRect { center: Vec2, width: f64, height: f64 },
}

impl Geom {
    /// Decompose this geometry into zero or more VectorPrimitive items.
    ///
    /// Curves (arcs, ellipses, splines) are kept INTACT — the caller decides
    /// when to tessellate (PDF uses line segments at a chord tolerance; SVG
    /// can emit native arc commands).
    ///
    /// Takes `doc` for resolving hatches (boundary handles → geometry) and
    /// block references (recursive expansion).
    pub fn to_vector_primitives(&self, doc: &Document) -> Vec<VectorPrimitive> {
        use VectorPrimitive::*;
        match self {
            Geom::Line(l) => vec![Segment { p0: l.a, p1: l.b }],

            Geom::Circle(c) => vec![Circle { center: c.center, radius: c.radius }],

            Geom::Arc(a) => vec![Arc {
                center: a.center, radius: a.radius,
                start_angle: a.start_angle, sweep_angle: a.sweep_angle,
            }],

            Geom::Ellipse(e) => {
                // A full ellipse = elliptical arc spanning 0..2π.
                vec![EllipseArc {
                    center: e.center, major: e.major, ratio: e.ratio,
                    start_param: 0.0,
                    sweep_param: std::f64::consts::TAU,
                }]
            }

            Geom::EllipseArc(ea) => vec![EllipseArc {
                center: ea.ellipse.center,
                major: ea.ellipse.major,
                ratio: ea.ellipse.ratio,
                start_param: ea.start_param,
                sweep_param: ea.sweep_param,
            }],

            Geom::Point(p) => vec![Point { position: p.location, size: p.size as f64 }],

            Geom::Polyline(p) => {
                let n = p.vertices.len();
                if n < 2 {
                    return Vec::new();
                }
                let seg_count = if p.closed { n } else { n - 1 };
                let mut out: Vec<VectorPrimitive> = Vec::with_capacity(seg_count);
                for i in 0..seg_count {
                    let v0 = &p.vertices[i];
                    let v1 = &p.vertices[(i + 1) % n];
                    if v0.bulge.abs() < 1e-9 {
                        out.push(Segment { p0: v0.pos, p1: v1.pos });
                    } else if let Some((center, radius, start_angle, sweep)) =
                        crate::join::bulge_arc(v0.pos, v1.pos, v0.bulge)
                    {
                        out.push(Arc { center, radius, start_angle, sweep_angle: sweep });
                    } else {
                        out.push(Segment { p0: v0.pos, p1: v1.pos });
                    }
                }
                out
            }

            Geom::Hatch(h) => {
                let loops = crate::hatch_resolve::resolve_hatch_loops(h, doc);
                if loops.is_empty() {
                    return Vec::new();
                }
                match h.pattern {
                    HatchPattern::Solid => {
                        if loops.is_empty() {
                            return Vec::new();
                        }
                        let outer = loops[0].clone();
                        let holes = if loops.len() > 1 { loops[1..].to_vec() } else { Vec::new() };
                        vec![FilledPolygon { outer, holes }]
                    }
                    HatchPattern::Pattern { .. } => {
                        let mut out = Vec::with_capacity(loops.len());
                        for lp in &loops {
                            out.push(FilledPolygon {
                                outer: lp.clone(),
                                holes: Vec::new(),
                            });
                        }
                        out
                    }
                }
            }

            Geom::Spline(s) => vec![Spline {
                degree: s.degree,
                control_points: s.control_points.clone(),
                closed: false,
            }],

            Geom::Wall(w) => {
                let Some((left, right)) = w.face_polylines(24) else {
                    return Vec::new();
                };
                let mut out = Vec::new();
                let n = left.len();
                if n >= 2 {
                    for i in 0..n - 1 {
                        out.push(Segment { p0: left[i], p1: left[i + 1] });
                    }
                }
                let n = right.len();
                if n >= 2 {
                    for i in 0..n - 1 {
                        out.push(Segment { p0: right[i], p1: right[i + 1] });
                    }
                }
                out
            }

            Geom::Text(t) => vec![Text {
                position: t.position,
                content: t.text.clone(),
                height: t.height,
                rotation: t.angle,
            }],

            Geom::Dimension(_) => Vec::new(),

            Geom::BlockRef(br) => {
                let Some(block) = doc.blocks.get(br.block) else {
                    return Vec::new();
                };
                let mut out = Vec::new();
                for child in &block.dobjects {
                    let transformed_geom = br.transform_geom(&child.geom, block.base);
                    let prims = transformed_geom.to_vector_primitives(doc);
                    out.extend(prims);
                }
                out
            }

            Geom::Viewport(vp) => vec![ViewportRect {
                center: vp.center,
                width: vp.width,
                height: vp.height,
            }],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::{Circle, Line, Polyline, PolyVertex};
    use crate::dobject::DObject;

    #[test]
    fn line_to_segment() {
        let g = Geom::Line(Line { a: Vec2::new(0.0, 0.0), b: Vec2::new(10.0, 5.0) });
        let doc = Document::default();
        let prims = g.to_vector_primitives(&doc);
        assert_eq!(prims.len(), 1);
        match &prims[0] {
            VectorPrimitive::Segment { p0, p1 } => {
                assert!((p0.x - 0.0).abs() < 1e-9);
                assert!((p1.x - 10.0).abs() < 1e-9);
            }
            _ => panic!("expected Segment"),
        }
    }

    #[test]
    fn circle_is_intact() {
        let g = Geom::Circle(Circle { center: Vec2::new(5.0, 5.0), radius: 3.0 });
        let doc = Document::default();
        let prims = g.to_vector_primitives(&doc);
        assert_eq!(prims.len(), 1);
        match &prims[0] {
            VectorPrimitive::Circle { center, radius } => {
                assert!((center.x - 5.0).abs() < 1e-9);
                assert!((radius - 3.0).abs() < 1e-9);
            }
            _ => panic!("expected Circle"),
        }
    }

    #[test]
    fn polyline_bulge_becomes_arc() {
        let pl = Polyline {
            vertices: vec![
                PolyVertex { pos: Vec2::new(0.0, 0.0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(10.0, 0.0), bulge: 1.0 },
                PolyVertex { pos: Vec2::new(10.0, 10.0), bulge: 0.0 },
            ],
            closed: false,
            widths: Vec::new(),
        };
        let g = Geom::Polyline(pl);
        let doc = Document::default();
        let prims = g.to_vector_primitives(&doc);
        assert_eq!(prims.len(), 2);
        // First segment is a Line (bulge=0)
        assert!(matches!(&prims[0], VectorPrimitive::Segment { .. }));
        // Second segment is an Arc (bulge=1)
        assert!(matches!(&prims[1], VectorPrimitive::Arc { .. }));
    }

    #[test]
    fn dimension_is_empty() {
        let g = Geom::Dimension(crate::dim::Dim {
            kind: crate::dim::DimKind::Linear {
                p1: Vec2::ZERO, p2: Vec2::new(10.0, 0.0),
                dimline_pos: Vec2::new(5.0, 1.0),
                ortho: crate::dim::LinearOrtho::Aligned,
            },
            style: 0,
            text_override: None,
        });
        let doc = Document::default();
        let prims = g.to_vector_primitives(&doc);
        assert!(prims.is_empty());
    }
}
