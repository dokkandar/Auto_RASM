// PNG export — CPU rasterise a plot Scene to a PNG image.
//
// Reuses the existing `build_scene` pipeline for color/width/CTB/transform
// resolution, then rasterises Scene primitives to a pixel buffer and
// encodes as PNG via the `image` crate.

use crate::scene::{Prim, Scene};
use image::{ImageEncoder, Rgba, RgbaImage};
use std::io::Cursor;

/// Rasterise a plot Scene to PNG bytes at the given DPI (e.g. 300).
pub fn scene_to_png_bytes(scene: &Scene, dpi: f32) -> Result<Vec<u8>, String> {
    let scale = dpi as f64 / 25.4;
    let iw = (scene.page_w_mm * scale).ceil() as u32;
    let ih = (scene.page_h_mm * scale).ceil() as u32;
    let w = iw.max(1);
    let h = ih.max(1);

    let mut img = RgbaImage::from_pixel(w, h, Rgba([255, 255, 255, 255]));

    // Fills first, strokes on top.
    for prim in &scene.prims {
        if let Prim::Fill { loops, rgb } = prim {
            for lp in loops {
                draw_filled_polygon(&mut img, lp, *rgb, scale, h);
            }
        }
    }
    for prim in &scene.prims {
        match prim {
            Prim::Stroke { pts, closed, width_mm, rgb, .. } => {
                draw_stroke(&mut img, pts, *closed, *width_mm, *rgb, scale, h);
            }
            Prim::Tris { tris, rgb } => {
                for tri in tris {
                    let pts_mm: Vec<(f64, f64)> = tri.iter().copied().collect();
                    draw_filled_polygon(&mut img, &pts_mm, *rgb, scale, h);
                }
            }
            _ => {}
        }
    }

    let raw = img.into_raw();
    let mut buf = Cursor::new(Vec::new());
    let encoder = image::codecs::png::PngEncoder::new(&mut buf);
    encoder.write_image(&raw, w, h, image::ExtendedColorType::Rgba8)
        .map_err(|e| format!("PNG encode: {e}"))?;
    Ok(buf.into_inner())
}

// ---------------------------------------------------------------------------
// Coordinate helpers
// ---------------------------------------------------------------------------

#[inline]
fn to_px(x: f64, y: f64, scale: f64, img_h: u32) -> (f32, f32) {
    ((x * scale) as f32, (img_h as f64 - y * scale) as f32)
}

// ---------------------------------------------------------------------------
// Stroke rasterisation
// ---------------------------------------------------------------------------

fn draw_stroke(
    img: &mut RgbaImage,
    pts: &[(f64, f64)],
    closed: bool,
    width_mm: f32,
    rgb: (u8, u8, u8),
    scale: f64,
    img_h: u32,
) {
    if pts.len() < 2 || width_mm <= 0.0 {
        return;
    }
    let (rr, gg, bb) = rgb;
    let color = |a: f32| -> Rgba<u8> {
        Rgba([rr, gg, bb, (a.clamp(0.0, 1.0) * 255.0).round() as u8])
    };
    let width_px = (width_mm as f64 * scale).max(0.5);

    if width_px <= 1.2 {
        // Thin anti-aliased line.
        for i in 0..pts.len() - 1 {
            let (x0, y0) = to_px(pts[i].0, pts[i].1, scale, img_h);
            let (x1, y1) = to_px(pts[i + 1].0, pts[i + 1].1, scale, img_h);
            draw_wu_line(img, x0, y0, x1, y1, &color);
        }
        if closed {
            let (x0, y0) = to_px(pts[pts.len() - 1].0, pts[pts.len() - 1].1, scale, img_h);
            let (x1, y1) = to_px(pts[0].0, pts[0].1, scale, img_h);
            draw_wu_line(img, x0, y0, x1, y1, &color);
        }
    } else {
        let half = width_px * 0.5;
        let n = pts.len();
        let seg_count = if closed { n } else { n - 1 };
        for i in 0..seg_count {
            let p0 = &pts[i];
            let p1 = &pts[(i + 1) % n];
            let dx = p1.0 - p0.0;
            let dy = p1.1 - p0.1;
            let len = (dx * dx + dy * dy).sqrt();
            if len < 1e-6 {
                continue;
            }
            let nx = -dy / len;
            let ny = dx / len;
            let quad = [
                (p0.0 + nx * half, p0.1 + ny * half),
                (p1.0 + nx * half, p1.1 + ny * half),
                (p1.0 - nx * half, p1.1 - ny * half),
                (p0.0 - nx * half, p0.1 - ny * half),
            ];
            draw_filled_polygon(img, &quad, rgb, scale, img_h);
            let (cx0, cy0) = to_px(p0.0, p0.1, scale, img_h);
            let (cx1, cy1) = to_px(p1.0, p1.1, scale, img_h);
            let r = half as i32;
            if r > 0 {
                draw_filled_circle(img, cx0, cy0, r, color(1.0));
                draw_filled_circle(img, cx1, cy1, r, color(1.0));
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Xiaolin Wu anti-aliased line (all f32 arithmetic)
// ---------------------------------------------------------------------------

fn draw_wu_line(
    img: &mut RgbaImage,
    x0: f32, y0: f32,
    x1: f32, y1: f32,
    color: &dyn Fn(f32) -> Rgba<u8>,
) {
    let mut x0 = x0;
    let mut y0 = y0;
    let mut x1 = x1;
    let mut y1 = y1;
    let steep = (y1 - y0).abs() > (x1 - x0).abs();
    if steep {
        std::mem::swap(&mut x0, &mut y0);
        std::mem::swap(&mut x1, &mut y1);
    }
    if x0 > x1 {
        std::mem::swap(&mut x0, &mut x1);
        std::mem::swap(&mut y0, &mut y1);
    }
    let dx = x1 - x0;
    let dy = y1 - y0;
    let gradient = if dx.abs() < 1e-6 { 1.0 } else { dy / dx };
    let w = img.width() as i32;
    let h = img.height() as i32;

    let mut plot = |x: i32, y: i32, alpha: f32| {
        if x >= 0 && x < w && y >= 0 && y < h {
            blend_pixel(img, x as u32, y as u32, color(alpha));
        }
    };

    // First endpoint
    let xend = x0.round();
    let yend = y0 + gradient * (xend - x0);
    let xgap = 1.0 - x0.fract();
    let xpxl1 = xend as i32;
    let ypxl1 = yend.floor() as i32;
    let fy = (1.0 - yend.fract()) * xgap;
    if steep {
        plot(ypxl1, xpxl1, fy);
        plot(ypxl1 + 1, xpxl1, yend.fract() * xgap);
    } else {
        plot(xpxl1, ypxl1, fy);
        plot(xpxl1, ypxl1 + 1, yend.fract() * xgap);
    }
    let mut intery = yend + gradient;

    // Second endpoint
    let xend = x1.round();
    let yend = y1 + gradient * (xend - x1);
    let xgap = x1.fract();
    let xpxl2 = xend as i32;
    let ypxl2 = yend.floor() as i32;
    let fy = (1.0 - yend.fract()) * xgap;
    if steep {
        plot(ypxl2, xpxl2, fy);
        plot(ypxl2 + 1, xpxl2, yend.fract() * xgap);
    } else {
        plot(xpxl2, ypxl2, fy);
        plot(xpxl2, ypxl2 + 1, yend.fract() * xgap);
    }

    // Main loop
    if steep {
        for x in (xpxl1 + 1)..xpxl2 {
            let yf = intery.fract();
            plot(intery.floor() as i32, x, 1.0 - yf);
            plot(intery.floor() as i32 + 1, x, yf);
            intery += gradient;
        }
    } else {
        for x in (xpxl1 + 1)..xpxl2 {
            let yf = intery.fract();
            plot(x, intery.floor() as i32, 1.0 - yf);
            plot(x, intery.floor() as i32 + 1, yf);
            intery += gradient;
        }
    }
}

// ---------------------------------------------------------------------------
// Filled polygon — integer scanline even-odd
// ---------------------------------------------------------------------------

fn draw_filled_polygon(
    img: &mut RgbaImage,
    pts: &[(f64, f64)],
    rgb: (u8, u8, u8),
    scale: f64,
    img_h: u32,
) {
    if pts.len() < 3 {
        return;
    }
    let (rr, gg, bb) = rgb;
    let color = Rgba([rr, gg, bb, 255]);

    let pxs: Vec<(f32, f32)> = pts.iter()
        .map(|&(x, y)| to_px(x, y, scale, img_h))
        .collect();

    let mut ymin = f32::INFINITY;
    let mut ymax = f32::NEG_INFINITY;
    for &(_, y) in &pxs {
        ymin = ymin.min(y);
        ymax = ymax.max(y);
    }
    let y0 = ymin.floor() as i32;
    let y1 = ymax.ceil() as i32;
    let w = img.width() as i32;
    let hm1 = img.height() as i32 - 1;

    for y in y0..=y1 {
        let mut xs: Vec<f32> = Vec::new();
        let n = pxs.len();
        let fy = y as f32;
        for i in 0..n {
            let (x0, py0) = pxs[i];
            let (x1, py1) = pxs[(i + 1) % n];
            if (py0 <= fy && py1 > fy) || (py1 <= fy && py0 > fy) {
                let t = (fy - py0) / (py1 - py0);
                xs.push(x0 + t * (x1 - x0));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for k in (0..xs.len()).step_by(2) {
            if k + 1 >= xs.len() {
                break;
            }
            let xa = xs[k].round() as i32;
            let xb = xs[k + 1].round() as i32;
            let x_start = xa.max(0);
            let x_end = xb.min(w - 1);
            for x in x_start..=x_end {
                if y >= 0 && y <= hm1 {
                    img.put_pixel(x as u32, y as u32, color);
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Filled circle
// ---------------------------------------------------------------------------

fn draw_filled_circle(img: &mut RgbaImage, cx: f32, cy: f32, r: i32, color: Rgba<u8>) {
    if r < 1 {
        return;
    }
    let w = img.width() as i32;
    let hm1 = img.height() as i32 - 1;
    let cx_i = cx.round() as i32;
    let cy_i = cy.round() as i32;
    for dy in -r..=r {
        let y = cy_i + dy;
        if y < 0 || y > hm1 {
            continue;
        }
        let dx_max = ((r * r - dy * dy) as f32).sqrt().round() as i32;
        for dx in -dx_max..=dx_max {
            let x = cx_i + dx;
            if x >= 0 && x < w {
                img.put_pixel(x as u32, y as u32, color);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Alpha-blend onto a pixel
// ---------------------------------------------------------------------------

fn blend_pixel(img: &mut RgbaImage, x: u32, y: u32, src: Rgba<u8>) {
    let dst = img.get_pixel(x, y);
    let sa = src[3] as f32 / 255.0;
    if sa >= 1.0 {
        img.put_pixel(x, y, src);
        return;
    }
    let da = dst[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a < 1.0 / 255.0 {
        return;
    }
    let r = (src[0] as f32 * sa + dst[0] as f32 * da * (1.0 - sa)) / out_a;
    let g = (src[1] as f32 * sa + dst[1] as f32 * da * (1.0 - sa)) / out_a;
    let b = (src[2] as f32 * sa + dst[2] as f32 * da * (1.0 - sa)) / out_a;
    img.put_pixel(x, y, Rgba([
        r.round() as u8,
        g.round() as u8,
        b.round() as u8,
        (out_a * 255.0).round() as u8,
    ]));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Scene;

    #[test]
    fn empty_scene_produces_png() {
        let scene = Scene {
            page_w_mm: 50.0, page_h_mm: 50.0,
            prims: Vec::new(), skipped_dims: 0,
        };
        let bytes = scene_to_png_bytes(&scene, 72.0).unwrap();
        assert!(bytes.len() > 100);
        // PNG magic bytes
        assert_eq!(&bytes[1..4], b"PNG");
    }

    #[test]
    fn stroke_produces_nonempty_png() {
        let scene = Scene {
            page_w_mm: 100.0, page_h_mm: 100.0,
            prims: vec![Prim::Stroke {
                pts: vec![(10.0, 10.0), (90.0, 50.0)],
                closed: false, width_mm: 0.5,
                rgb: (255, 0, 0), dash_mm: Vec::new(),
            }],
            skipped_dims: 0,
        };
        let bytes = scene_to_png_bytes(&scene, 300.0).unwrap();
        assert!(bytes.len() > 200);
        assert_eq!(&bytes[1..4], b"PNG");
    }
}
