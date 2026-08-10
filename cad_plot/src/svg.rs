// SVG export — render a plot Scene to SVG XML.
//
// Reuses the existing `build_scene` pipeline for color/width/CTB/transform
// resolution, then converts Scene primitives to SVG elements. SVG uses
// top-left origin (Y-down), so coordinates are Y-flipped from the Scene's
// bottom-left convention.
//
// Output units: mm with explicit viewBox matching the page size.

use crate::scene::{Prim, Scene};

/// Convert a plot Scene to an SVG string.
pub fn scene_to_svg(scene: &Scene, title: &str) -> String {
    let mut s = String::with_capacity(16 * 1024);
    let w = scene.page_w_mm;
    let h = scene.page_h_mm;

    s.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 {:.3} {:.3}" width="{:.3}mm" height="{:.3}mm">"#,
        w, h, w, h
    ));
    s.push('\n');
    if !title.is_empty() {
        s.push_str("  <title>");
        s.push_str(&xml_escape(title));
        s.push_str("</title>\n");
    }
    s.push_str(&format!(
        r#"  <rect x="0" y="0" width="{:.3}" height="{:.3}" fill="white" />"#,
        w, h
    ));
    s.push('\n');
    s.push_str(r#"  <g shape-rendering="geometricPrecision">"#);
    s.push('\n');

    for prim in &scene.prims {
        match prim {
            Prim::Stroke { pts, closed, width_mm, rgb, dash_mm } => {
                if pts.len() < 2 {
                    continue;
                }
                let (r, g, b) = *rgb;
                s.push_str(&format!(
                    r##"    <path d="{}" stroke="rgb({},{},{})" stroke-width="{:.3}" fill="none" stroke-linecap="round" stroke-linejoin="round""##,
                    svg_path_d(pts, *closed, h),
                    r, g, b,
                    width_mm.max(0.01),
                ));
                if !dash_mm.is_empty() {
                    let dashes: Vec<String> = dash_mm.iter()
                        .map(|v| format!("{:.3}", v))
                        .collect();
                    s.push_str(&format!(" stroke-dasharray=\"{}\"", dashes.join(", ")));
                }
                s.push_str(" />\n");
            }

            Prim::Fill { loops, rgb } => {
                let (r, g, b) = *rgb;
                for lp in loops {
                    if lp.len() < 3 {
                        continue;
                    }
                    s.push_str(&format!(
                        r##"    <path d="{}" fill="rgb({},{},{})" fill-rule="evenodd" stroke="none" />"##,
                        svg_path_d(lp, true, h),
                        r, g, b,
                    ));
                    s.push('\n');
                }
            }

            Prim::Tris { tris, rgb } => {
                let (r, g, b) = *rgb;
                for tri in tris {
                    let y0 = h - tri[0].1;
                    let y1 = h - tri[1].1;
                    let y2 = h - tri[2].1;
                    s.push_str(&format!(
                        r##"    <polygon points="{:.3},{:.3} {:.3},{:.3} {:.3},{:.3}" fill="rgb({},{},{})" stroke="none" />"##,
                        tri[0].0, y0, tri[1].0, y1, tri[2].0, y2,
                        r, g, b,
                    ));
                    s.push('\n');
                }
            }
        }
    }

    s.push_str("  </g>\n</svg>\n");
    s
}

/// Build an SVG path `d` attribute from points (bottom-left mm coords),
/// Y-flipped to SVG's top-left convention.
fn svg_path_d(pts: &[(f64, f64)], closed: bool, page_h_mm: f64) -> String {
    use std::fmt::Write;
    let mut d = String::with_capacity(pts.len() * 20);
    let _ = write!(d, "M {:.3} {:.3}", pts[0].0, page_h_mm - pts[0].1);
    for pt in &pts[1..] {
        let _ = write!(d, " L {:.3} {:.3}", pt.0, page_h_mm - pt.1);
    }
    if closed {
        d.push_str(" Z");
    }
    d
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
     .replace('<', "&lt;")
     .replace('>', "&gt;")
     .replace('"', "&quot;")
     .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Scene;

    #[test]
    fn empty_scene_produces_valid_svg() {
        let scene = Scene {
            page_w_mm: 297.0, page_h_mm: 210.0,
            prims: Vec::new(), skipped_dims: 0,
        };
        let svg = scene_to_svg(&scene, "test");
        assert!(svg.starts_with("<svg"));
        assert!(svg.contains("</svg>"));
        assert!(svg.contains("viewBox=\"0 0 297.000 210.000\""));
    }

    #[test]
    fn stroke_becomes_path() {
        let scene = Scene {
            page_w_mm: 100.0, page_h_mm: 100.0,
            prims: vec![Prim::Stroke {
                pts: vec![(10.0, 10.0), (90.0, 50.0)],
                closed: false, width_mm: 0.25,
                rgb: (255, 0, 0), dash_mm: Vec::new(),
            }],
            skipped_dims: 0,
        };
        let svg = scene_to_svg(&scene, "test");
        assert!(svg.contains("<path"));
        assert!(svg.contains("stroke=\"rgb(255,0,0)\""));
        assert!(svg.contains("stroke-width=\"0.250\""));
        assert!(svg.contains("fill=\"none\""));
    }

    #[test]
    fn closed_path_has_z() {
        let scene = Scene {
            page_w_mm: 100.0, page_h_mm: 100.0,
            prims: vec![Prim::Stroke {
                pts: vec![(10.0, 10.0), (90.0, 10.0), (90.0, 90.0)],
                closed: true, width_mm: 0.5,
                rgb: (0, 0, 255), dash_mm: vec![5.0, 2.0],
            }],
            skipped_dims: 0,
        };
        let svg = scene_to_svg(&scene, "test");
        assert!(svg.contains(" Z\""));
        assert!(svg.contains("stroke-dasharray=\"5.000, 2.000\""));
    }

    #[test]
    fn y_coordinates_are_flipped() {
        // In Scene (bottom-left), a point at y=10 is near the bottom.
        // In SVG (top-left), it should be near the bottom: y_svg = page_h - 10.
        let scene = Scene {
            page_w_mm: 100.0, page_h_mm: 100.0,
            prims: vec![Prim::Stroke {
                pts: vec![(50.0, 10.0), (50.0, 90.0)],
                closed: false, width_mm: 0.1,
                rgb: (0, 0, 0), dash_mm: Vec::new(),
            }],
            skipped_dims: 0,
        };
        let svg = scene_to_svg(&scene, "test");
        // y=10 → svg y = 90.0; y=90 → svg y = 10.0
        assert!(svg.contains("M 50.000 90.000 L 50.000 10.000"));
    }
}
