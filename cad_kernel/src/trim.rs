//! trim.rs — TRIM command and trim-survivor re-joining.
//!
//! Split out of `geom.rs` verbatim (pure code-movement refactor). Contains
//! `Geom::trim_at`, the `join_trim_survivors` helper that re-merges the
//! touching fragments a trim leaves on a closed curve, and its private
//! support fn `same_ellipse`. (The angular-interval union `circular_union`
//! now lives in `math.rs`, shared with `join`.)

use crate::math::{Vec2, EPS};
use crate::geom::{Arc, Circle, Ellipse, EllipseArc, Geom, Line, PolyVertex, Polyline, Wall};
use crate::join::{bulge_from_arc, polyline_segments, JOIN_EPS};

/// AutoCAD-correct TRIM survivors. `bounds` = sorted parameters
/// [target_start, …intersection_ts…, target_end]. The clicked interval is the
/// one containing `pick_t`; ONLY that interval is removed. Everything to the
/// LEFT stays as ONE continuous piece, everything to the RIGHT as one piece —
/// intersections outside the clicked interval do NOT split. Net survivors 0/1/2.
/// (Was a nested fn in `trim_at`; hoisted so the polyline trim can share it.)
fn surviving_segments(bounds: &[f64], pick_t: f64, eps: f64) -> Vec<(f64, f64)> {
    let n = bounds.len();
    if n < 2 { return Vec::new(); }
    let mut clicked: Option<(f64, f64)> = None;
    for i in 0..n - 1 {
        let (t1, t2) = (bounds[i], bounds[i + 1]);
        if (t2 - t1) <= eps { continue; }
        if pick_t >= t1 - eps && pick_t <= t2 + eps { clicked = Some((t1, t2)); break; }
    }
    let Some((left, right)) = clicked else {
        return vec![(bounds[0], bounds[n - 1])];
    };
    let mut out = Vec::new();
    if left - bounds[0] > eps { out.push((bounds[0], left)); }
    if bounds[n - 1] - right > eps { out.push((right, bounds[n - 1])); }
    out
}

/// Whole-curve TRIM for an OPEN, STRAIGHT (no-bulge), width-less polyline: the
/// polyline is treated as ONE continuous path whose NODES are its vertices AND
/// every crossing (external cutters + self-intersections). A click removes only
/// the one sub-edge between the two nearest nodes; the rest survives as up to two
/// still-connected runs. So clicking one arm of a self-touching shape removes
/// just that arm (to the neighbouring vertex/crossing), never the neighbour arm.
///
/// Global parameter `gp = i + t` (segment index `i`, fraction `t∈[0,1]`).
/// Returns `None` (caller falls back to the per-segment path) when the polyline
/// has bulges/widths, or no cutter crosses it at all.
fn trim_polyline_whole(
    p: &Polyline, cutters: &[Geom], pick: Vec2, edge_mode: bool,
) -> Option<Vec<Geom>> {
    use crate::intersect::intersect;
    if p.closed || !p.widths.is_empty() { return None; }
    if p.vertices.iter().any(|v| v.bulge.abs() > 1e-12) { return None; } // straight only
    let vs: Vec<Vec2> = p.vertices.iter().map(|v| v.pos).collect();
    let n = vs.len();
    if n < 2 { return None; }
    let nseg = n - 1;
    // Local param of point `q` on segment i (v[i]→v[i+1]).
    let t_on = |i: usize, q: Vec2| -> f64 {
        let (a, b) = (vs[i], vs[i + 1]);
        let d = b - a;
        let l2 = d.len_sq();
        if l2 < EPS { 0.0 } else { ((q - a).dot(d) / l2).clamp(0.0, 1.0) }
    };
    let point_at = |gp: f64| -> Vec2 {
        let i = (gp.floor() as usize).min(nseg - 1);
        let t = (gp - i as f64).clamp(0.0, 1.0);
        vs[i] + (vs[i + 1] - vs[i]) * t
    };
    // Cut points along the path (global params): external cutter crossings…
    let mut cut_gp: Vec<f64> = Vec::new();
    for i in 0..nseg {
        let seg = Geom::Line(Line { a: vs[i], b: vs[i + 1] });
        for c in cutters {
            let c_eff = if edge_mode { c.extended_for_edgemode() } else { c.clone() };
            for h in intersect(&seg, &c_eff) {
                let t = t_on(i, h);
                if t > 1e-9 && t < 1.0 - 1e-9 { cut_gp.push(i as f64 + t); }
            }
        }
    }
    // …AND the polyline's OWN self-intersections — a self-crossing polyline
    // divides at its crossings ("read the pline to its smallest parts"), so
    // trimming catches the real edge, not the whole vertex-to-vertex segment.
    // Adjacent segments share a vertex → skipped; on an OPEN polyline the first
    // and last segments are NOT adjacent, so they DO count.
    for i in 0..nseg {
        let si = Geom::Line(Line { a: vs[i], b: vs[i + 1] });
        for j in (i + 2)..nseg {
            let sj = Geom::Line(Line { a: vs[j], b: vs[j + 1] });
            for h in intersect(&si, &sj) {
                let (ti, tj) = (t_on(i, h), t_on(j, h));
                if ti > 1e-9 && ti < 1.0 - 1e-9 { cut_gp.push(i as f64 + ti); }
                if tj > 1e-9 && tj < 1.0 - 1e-9 { cut_gp.push(j as f64 + tj); }
            }
        }
    }
    // Every interior VERTEX is also a node. A click then removes ONLY the
    // sub-edge between the two nearest nodes (vertex OR crossing) — "cut just the
    // clicked part", never carrying a neighbour arm across a plain vertex.
    for i in 1..nseg { cut_gp.push(i as f64); }
    if cut_gp.is_empty() { return None; }   // single segment, no crossing → fallback
    cut_gp.sort_by(|a, b| a.partial_cmp(b).unwrap());
    cut_gp.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    // Pick's global param (nearest segment).
    let pick_gp = {
        let mut best = (f64::INFINITY, 0.0_f64);
        for i in 0..nseg {
            let seg = Geom::Line(Line { a: vs[i], b: vs[i + 1] });
            let d = seg.distance_to_point(pick);
            if d < best.0 { best = (d, i as f64 + t_on(i, pick)); }
        }
        best.1
    };
    let mut bounds = vec![0.0_f64];
    bounds.extend(&cut_gp);
    bounds.push(nseg as f64);
    // Build a polyline for each surviving [lo, hi] global-param interval.
    let mut out = Vec::new();
    for (lo, hi) in surviving_segments(&bounds, pick_gp, 1e-9) {
        let mut verts: Vec<PolyVertex> = vec![PolyVertex { pos: point_at(lo), bulge: 0.0 }];
        let mut k = lo.floor() as usize + 1;
        while (k as f64) < hi - 1e-9 { verts.push(PolyVertex { pos: vs[k], bulge: 0.0 }); k += 1; }
        let endp = point_at(hi);
        if verts.last().map_or(true, |v| (v.pos - endp).len() > 1e-9) {
            verts.push(PolyVertex { pos: endp, bulge: 0.0 });
        }
        if verts.len() >= 2 {
            out.push(Geom::Polyline(Polyline { vertices: verts, closed: false, widths: Vec::new() }));
        }
    }
    Some(out)
}

/// Whole-curve TRIM for a CLOSED, STRAIGHT (no-bulge), width-less polyline —
/// the closed counterpart of `trim_polyline_whole`. The ring's NODES are its
/// vertices AND every crossing (external cutters + self-intersections); ONLY the
/// clicked sub-arc — the span between the two nearest nodes bracketing the click
/// around the ring — is removed. The rest of the loop survives as ONE open
/// polyline (the complementary arc, wrapping through the closing segment). This
/// is what lets a self-overlapping closed polyline trim edge-by-edge instead of
/// exploding into raw vertex-to-vertex segments on the first click.
///
/// Global parameter `gp = i + t` on a ring of `n` segments (segment `n-1` is the
/// closing segment `v[n-1]→v[0]`); `gp` wraps in `[0, n)`.
/// Returns `None` (caller falls back to the explode path) for bulge/width
/// polylines, `< 3` vertices, or fewer than 2 distinct crossings (nothing to
/// bracket a sub-arc on a closed loop).
fn trim_polyline_whole_closed(
    p: &Polyline, cutters: &[Geom], pick: Vec2, edge_mode: bool,
) -> Option<Vec<Geom>> {
    use crate::intersect::intersect;
    if !p.closed || !p.widths.is_empty() { return None; }
    if p.vertices.iter().any(|v| v.bulge.abs() > 1e-12) { return None; } // straight only
    let vs: Vec<Vec2> = p.vertices.iter().map(|v| v.pos).collect();
    let n = vs.len();
    if n < 3 { return None; }
    let nseg = n;                       // includes the closing segment (n-1 → 0)
    let seg_a = |i: usize| vs[i];
    let seg_b = |i: usize| vs[(i + 1) % n];
    let t_on = |i: usize, q: Vec2| -> f64 {
        let (a, b) = (seg_a(i), seg_b(i));
        let d = b - a;
        let l2 = d.len_sq();
        if l2 < EPS { 0.0 } else { ((q - a).dot(d) / l2).clamp(0.0, 1.0) }
    };
    let point_at = |gp: f64| -> Vec2 {
        let g = gp.rem_euclid(nseg as f64);
        let i = (g.floor() as usize) % n;
        let t = g - g.floor();
        seg_a(i) + (seg_b(i) - seg_a(i)) * t
    };
    // Cut points along the ring (global params): external cutter crossings…
    let mut cut_gp: Vec<f64> = Vec::new();
    for i in 0..nseg {
        let seg = Geom::Line(Line { a: seg_a(i), b: seg_b(i) });
        for c in cutters {
            let c_eff = if edge_mode { c.extended_for_edgemode() } else { c.clone() };
            for h in intersect(&seg, &c_eff) {
                let t = t_on(i, h);
                if t > 1e-9 && t < 1.0 - 1e-9 { cut_gp.push(i as f64 + t); }
            }
        }
    }
    // …AND the loop's OWN self-intersections. Segments i and j are adjacent
    // (share a vertex, never a real crossing) when j == i+1 OR the wrap pair
    // {0, n-1}; those are skipped. A crossing lands on BOTH segments, so both
    // global params are recorded (the loop passes that world point twice).
    for i in 0..nseg {
        let si = Geom::Line(Line { a: seg_a(i), b: seg_b(i) });
        for j in (i + 1)..nseg {
            if j == i + 1 || (i == 0 && j == nseg - 1) { continue; } // adjacent
            let sj = Geom::Line(Line { a: seg_a(j), b: seg_b(j) });
            for h in intersect(&si, &sj) {
                let (ti, tj) = (t_on(i, h), t_on(j, h));
                if ti > 1e-9 && ti < 1.0 - 1e-9 { cut_gp.push(i as f64 + ti); }
                if tj > 1e-9 && tj < 1.0 - 1e-9 { cut_gp.push(j as f64 + tj); }
            }
        }
    }
    // Every VERTEX is also a node (ring params 0..nseg), so a click removes ONLY
    // the sub-arc between the two nearest nodes (vertex OR crossing) — never a
    // neighbour arm across a plain vertex.
    for i in 0..nseg { cut_gp.push(i as f64); }
    cut_gp.sort_by(|a, b| a.partial_cmp(b).unwrap());
    cut_gp.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    if cut_gp.len() < 2 { return None; }    // can't bracket a sub-arc → explode path
    // Pick's global param (nearest segment around the ring).
    let pick_gp = {
        let mut best = (f64::INFINITY, 0.0_f64);
        for i in 0..nseg {
            let seg = Geom::Line(Line { a: seg_a(i), b: seg_b(i) });
            let d = seg.distance_to_point(pick);
            if d < best.0 { best = (d, i as f64 + t_on(i, pick)); }
        }
        best.1
    };
    // Circular bracket: `hi` = first cut ≥ pick, `lo` = the cut just before it.
    // Both wrap. The removed arc is (lo → hi) containing the click; the survivor
    // is the complementary arc hi → (wrap) → lo, emitted as one open polyline.
    let k = cut_gp.len();
    let (lo, hi) = match cut_gp.iter().position(|&c| c >= pick_gp - 1e-9) {
        Some(0)   => (cut_gp[k - 1], cut_gp[0]),
        Some(idx) => (cut_gp[idx - 1], cut_gp[idx]),
        None      => (cut_gp[k - 1], cut_gp[0]),   // pick past last cut → wrap
    };
    // Walk the survivor forward from `hi` around to `lo` (wrapping past the seam).
    let end = if lo > hi { lo } else { lo + nseg as f64 };
    let span = end - hi;
    let mut verts: Vec<PolyVertex> = vec![PolyVertex { pos: point_at(hi), bulge: 0.0 }];
    let mut kk = hi.floor() as usize + 1;               // next integer vertex after hi
    while (kk as f64) - hi < span - 1e-9 {
        let pos = vs[kk % n];
        if verts.last().map_or(true, |v| (v.pos - pos).len() > 1e-9) {
            verts.push(PolyVertex { pos, bulge: 0.0 });
        }
        kk += 1;
    }
    let endp = point_at(end);
    if verts.last().map_or(true, |v| (v.pos - endp).len() > 1e-9) {
        verts.push(PolyVertex { pos: endp, bulge: 0.0 });
    }
    if verts.len() < 2 { return Some(Vec::new()); }
    Some(vec![Geom::Polyline(Polyline { vertices: verts, closed: false, widths: Vec::new() })])
}

/// Trim an OPEN, width-carrying polyline while keeping CONNECTED runs (so
/// mitred corners and per-segment widths survive). The clicked segment is
/// trimmed; the polyline splits into a "before" run (vertices up to the clicked
/// segment + its surviving start piece) and an "after" run (its surviving end
/// piece + the remaining vertices). Either run with ≥ 2 vertices is emitted.
fn trim_polyline_connected(
    p: &Polyline,
    segs: &[Geom],
    best_i: usize,
    cutters: &[Geom],
    pick: Vec2,
    edge_mode: bool,
) -> Vec<Geom> {
    let n = p.vertices.len();
    let a_pt = p.vertices[best_i].pos;        // start of clicked segment
    let b_pt = p.vertices[best_i + 1].pos;    // end of clicked segment
    let w_clicked = p.widths.get(best_i).copied().unwrap_or((0.0, 0.0));
    // Intersects a cutter → trim normally. No intersection → REMOVE the whole
    // clicked segment (empty pieces): the polyline splits into a "before" run
    // ending at v[best_i] and an "after" run starting at v[best_i+1].
    let pieces = match segs[best_i].trim_at(cutters, pick, edge_mode) {
        Ok(ps) => ps,
        Err(_) => Vec::new(),
    };
    let near = |x: Vec2, y: Vec2| (x - y).len() < 1e-6;
    let ep = |g: &Geom| -> (Vec2, Vec2) {
        match g {
            Geom::Line(l) => (l.a, l.b),
            Geom::Arc(ar) => ar.endpoints(),
            _ => (Vec2::new(0.0, 0.0), Vec2::new(0.0, 0.0)),
        }
    };
    let bulge_of = |g: &Geom, from: Vec2, to: Vec2| match g {
        Geom::Arc(ar) => bulge_from_arc(from, to, ar.center, ar.sweep_angle),
        _ => 0.0,
    };
    // Classify the surviving pieces of the clicked segment by which original
    // endpoint they still touch.
    let mut start_piece: Option<&Geom> = None;   // touches a_pt
    let mut end_piece: Option<&Geom> = None;      // touches b_pt
    for pc in &pieces {
        let (pa, pb) = ep(pc);
        if near(pa, a_pt) || near(pb, a_pt) { start_piece = Some(pc); }
        else if near(pa, b_pt) || near(pb, b_pt) { end_piece = Some(pc); }
    }
    // Non-width polylines keep EMPTY widths in their runs (so they stay plain).
    let has_w = !p.widths.is_empty();
    let mut out: Vec<Geom> = Vec::new();
    // --- before run: v[0..=best_i] (+ start piece's far end) ---
    {
        let mut vb: Vec<PolyVertex> = (0..=best_i).map(|i| p.vertices[i]).collect();
        let mut wb: Vec<(f64, f64)> =
            (0..best_i).map(|i| p.widths.get(i).copied().unwrap_or((0.0, 0.0))).collect();
        if let Some(pc) = start_piece {
            let (pa, pb) = ep(pc);
            let far = if near(pa, a_pt) { pb } else { pa };
            let bl = bulge_of(pc, a_pt, far);
            if let Some(last) = vb.last_mut() { last.bulge = bl; }
            vb.push(PolyVertex { pos: far, bulge: 0.0 });
            wb.push(w_clicked);
        }
        if vb.len() >= 2 {
            out.push(Geom::Polyline(Polyline {
                vertices: vb, closed: false,
                widths: if has_w { wb } else { Vec::new() },
            }));
        }
    }
    // --- after run: (end piece's cut end +) v[best_i+1..] ---
    {
        let mut va: Vec<PolyVertex> = Vec::new();
        let mut wa: Vec<(f64, f64)> = Vec::new();
        if let Some(pc) = end_piece {
            let (pa, pb) = ep(pc);
            let cut = if near(pa, b_pt) { pb } else { pa };   // the new free start
            let bl = bulge_of(pc, cut, b_pt);
            va.push(PolyVertex { pos: cut, bulge: bl });
            wa.push(w_clicked);
        }
        for i in (best_i + 1)..n {
            va.push(p.vertices[i]);
            if i < n - 1 { wa.push(p.widths.get(i).copied().unwrap_or((0.0, 0.0))); }
        }
        if va.len() >= 2 {
            out.push(Geom::Polyline(Polyline {
                vertices: va, closed: false,
                widths: if has_w { wa } else { Vec::new() },
            }));
        }
    }
    // Fallback: nothing chained into a run (e.g. a 2-vertex polyline) — keep the
    // surviving pieces individually so width isn't lost.
    if out.is_empty() {
        for pc in pieces { out.push(wrap_with_width(pc, w_clicked)); }
    }
    out
}

/// Wrap a single trimmed Line/Arc segment back into a 1-segment Polyline that
/// carries the segment's `(start,end)` width — so trimming a WIDE polyline
/// keeps its width (bare Line/Arc have no width field). Other geoms pass
/// through unchanged.
fn wrap_with_width(g: Geom, w: (f64, f64)) -> Geom {
    match g {
        Geom::Line(l) => Geom::Polyline(Polyline {
            vertices: vec![
                PolyVertex { pos: l.a, bulge: 0.0 },
                PolyVertex { pos: l.b, bulge: 0.0 }],
            closed: false,
            widths: vec![w],
        }),
        Geom::Arc(a) => {
            let (s, e) = a.endpoints();
            let bulge = bulge_from_arc(s, e, a.center, a.sweep_angle);
            Geom::Polyline(Polyline {
                vertices: vec![
                    PolyVertex { pos: s, bulge },
                    PolyVertex { pos: e, bulge: 0.0 }],
                closed: false,
                widths: vec![w],
            })
        }
        other => other,
    }
}

impl Geom {
    /// Trim this geometry by the given cutting edges.
    ///
    /// **Semantics (matches AutoCAD's TRIM):** the target is broken at
    /// EVERY intersection with the cutters into `N+1` separate segments;
    /// the segment containing the click is REMOVED; every other segment
    /// is returned as its OWN piece. The caller wraps each piece in a
    /// fresh `DObject` with the target's preserved style.
    ///
    /// Returns `Vec<Geom>` of the surviving sub-segments. For a target
    /// with N cuts, the user clicks one segment; you get back exactly N
    /// surviving pieces.
    ///
    /// `edge_mode` ON treats cutters as their infinite extensions for
    /// the intersection step (see `extended_for_edgemode`).
    ///
    /// Supported targets in v1: Line, Arc, EllipseArc. Other variants
    /// return an `Err` so the caller can leave them untouched.
    pub fn trim_at(
        &self,
        cutters: &[Geom],
        pick: Vec2,
        edge_mode: bool,
    ) -> Result<Vec<Geom>, &'static str> {
        use crate::intersect::intersect;

        // Gather intersection points with every cutter.
        let mut hits: Vec<Vec2> = Vec::new();
        for c in cutters {
            let c_eff = if edge_mode { c.extended_for_edgemode() } else { c.clone() };
            hits.extend(intersect(self, &c_eff));
        }
        // A POLYLINE is handled per-segment below: a clicked segment that meets
        // no cutter is REMOVED, so an all-miss polyline is still valid (it just
        // deletes that segment). Only non-polyline targets need a real hit.
        if hits.is_empty() && !matches!(self, Geom::Polyline(_)) {
            return Err("trim: target has no intersection with the cutting edges");
        }


        match self {
            Geom::Line(l) => {
                let d = l.b - l.a;
                let len_sq = d.len_sq();
                if len_sq < EPS { return Err("trim: zero-length line"); }
                let to_t = |p: Vec2| -> f64 { (p - l.a).dot(d) / len_sq };
                let pick_t = to_t(pick).clamp(0.0, 1.0);
                let mut params: Vec<f64> = hits.iter().map(|&p| to_t(p))
                    .filter(|&t| t > 1e-9 && t < 1.0 - 1e-9).collect();
                params.sort_by(|a, b| a.partial_cmp(b).unwrap());
                params.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
                // Endpoint-only hits → this is a stray fragment between two
                // cutters; the user wants it removed entirely. See memo
                // `feedback_rust_cad_trim_fragment_endpoint_only_deletes`.
                if params.is_empty() {
                    return Ok(Vec::new());
                }
                let mut bounds = vec![0.0_f64];
                bounds.extend(&params);
                bounds.push(1.0);
                Ok(surviving_segments(&bounds, pick_t, 1e-9).into_iter()
                    .map(|(t1, t2)| Geom::Line(Line {
                        a: l.a + d * t1,
                        b: l.a + d * t2,
                    })).collect())
            }
            Geom::Arc(arc) => {
                if arc.radius < EPS { return Err("trim: zero-radius arc"); }
                let to_local = |p: Vec2| -> f64 {
                    ((p - arc.center).angle() - arc.start_angle)
                        .rem_euclid(std::f64::consts::TAU)
                };
                let pick_t = to_local(pick).clamp(0.0, arc.sweep_angle);
                let mut params: Vec<f64> = hits.iter().map(|&p| to_local(p))
                    .filter(|&t| t > EPS && t < arc.sweep_angle - EPS).collect();
                params.sort_by(|a, b| a.partial_cmp(b).unwrap());
                params.dedup_by(|a, b| (*a - *b).abs() < EPS);
                if params.is_empty() {
                    return Ok(Vec::new());
                }
                let mut bounds = vec![0.0_f64];
                bounds.extend(&params);
                bounds.push(arc.sweep_angle);
                Ok(surviving_segments(&bounds, pick_t, EPS).into_iter()
                    .map(|(t1, t2)| Geom::Arc(Arc {
                        center: arc.center,
                        radius: arc.radius,
                        start_angle: (arc.start_angle + t1).rem_euclid(std::f64::consts::TAU),
                        sweep_angle: t2 - t1,
                    })).collect())
            }
            Geom::EllipseArc(ea) => {
                let to_local = |p: Vec2| -> f64 {
                    (ea.ellipse.nearest_param(p) - ea.start_param)
                        .rem_euclid(std::f64::consts::TAU)
                };
                let pick_t = to_local(pick).clamp(0.0, ea.sweep_param);
                let mut params: Vec<f64> = hits.iter().map(|&p| to_local(p))
                    .filter(|&t| t > EPS && t < ea.sweep_param - EPS).collect();
                params.sort_by(|a, b| a.partial_cmp(b).unwrap());
                params.dedup_by(|a, b| (*a - *b).abs() < EPS);
                if params.is_empty() {
                    return Ok(Vec::new());
                }
                let mut bounds = vec![0.0_f64];
                bounds.extend(&params);
                bounds.push(ea.sweep_param);
                Ok(surviving_segments(&bounds, pick_t, EPS).into_iter()
                    .map(|(t1, t2)| Geom::EllipseArc(EllipseArc {
                        ellipse: ea.ellipse,
                        start_param: (ea.start_param + t1).rem_euclid(std::f64::consts::TAU),
                        sweep_param: t2 - t1,
                    })).collect())
            }
            Geom::Circle(c) => {
                // Closed loop: 2+ cuts break it into N arcs.
                // Find all intersection angles (relative to angle 0); sort;
                // build segments; drop the one containing pick_angle.
                if c.radius < EPS { return Err("trim: zero-radius circle"); }
                let to_ang = |p: Vec2| (p - c.center).angle().rem_euclid(std::f64::consts::TAU);
                let pick_t = to_ang(pick);
                let mut params: Vec<f64> = hits.iter().map(|&p| to_ang(p)).collect();
                params.sort_by(|a, b| a.partial_cmp(b).unwrap());
                params.dedup_by(|a, b| (*a - *b).abs() < EPS);
                if params.len() < 2 {
                    return Err("trim: circle needs at least 2 intersections to break");
                }
                // Wrap segments end-to-end around the circle.
                let mut out = Vec::new();
                let n = params.len();
                for i in 0..n {
                    let t1 = params[i];
                    let t2 = params[(i + 1) % n];
                    let sweep = (t2 - t1).rem_euclid(std::f64::consts::TAU);
                    // Pick-angle in this arc iff (t1 → pick_t → t2) in CCW order.
                    let pick_offset = (pick_t - t1).rem_euclid(std::f64::consts::TAU);
                    let click_inside = pick_offset > EPS && pick_offset < sweep - EPS;
                    if click_inside { continue; }
                    out.push(Geom::Arc(Arc {
                        center: c.center, radius: c.radius,
                        start_angle: t1, sweep_angle: sweep,
                    }));
                }
                Ok(out)
            }
            Geom::Ellipse(el) => {
                // Closed loop, same shape as the Circle case but in ellipse
                // parameter space. Each intersection point maps to its t via
                // `nearest_param` (exact for points on the curve).
                if el.semi_major() < EPS {
                    return Err("trim: degenerate ellipse");
                }
                let to_t = |p: Vec2| el.nearest_param(p).rem_euclid(std::f64::consts::TAU);
                let pick_t = to_t(pick);
                let mut params: Vec<f64> = hits.iter().map(|&p| to_t(p)).collect();
                params.sort_by(|a, b| a.partial_cmp(b).unwrap());
                params.dedup_by(|a, b| (*a - *b).abs() < EPS);
                if params.len() < 2 {
                    return Err("trim: ellipse needs at least 2 intersections to break");
                }
                let mut out = Vec::new();
                let n = params.len();
                for i in 0..n {
                    let t1 = params[i];
                    let t2 = params[(i + 1) % n];
                    let sweep = (t2 - t1).rem_euclid(std::f64::consts::TAU);
                    let pick_offset = (pick_t - t1).rem_euclid(std::f64::consts::TAU);
                    let click_inside = pick_offset > EPS && pick_offset < sweep - EPS;
                    if click_inside { continue; }
                    out.push(Geom::EllipseArc(EllipseArc {
                        ellipse:     *el,
                        start_param: t1,
                        sweep_param: sweep,
                    }));
                }
                Ok(out)
            }
            Geom::Polyline(p) => {
                // v1 semantic: EXPLODE the polyline into independent Line
                // / Arc segments, trim the one nearest the click, leave
                // every other segment intact. The polyline structure
                // dissolves — user can `join` them back if needed.
                let segs = polyline_segments(p);
                if segs.is_empty() {
                    return Err("trim: polyline has no segments");
                }
                // Nearest-segment-to-pick.
                let mut best_i = 0usize;
                let mut best_d = f64::INFINITY;
                for (i, s) in segs.iter().enumerate() {
                    let d = s.distance_to_point(pick);
                    if d < best_d { best_d = d; best_i = i; }
                }
                let has_w = !p.widths.is_empty();
                // OPEN polyline: keep CONNECTED runs so the rest stays a single
                // polyline (mitred corners + widths preserved). Trimming the
                // clicked segment splits it into a "before" run and an "after"
                // run at the cut; a segment that meets no cutter is removed.
                if !p.closed {
                    // Straight, width-less open polyline: trim the WHOLE path at
                    // the cutter crossings (a cutting edge cuts it like any other
                    // dobject). Bulge/width polylines fall back to per-segment.
                    if let Some(pieces) = trim_polyline_whole(p, cutters, pick, edge_mode) {
                        return Ok(pieces);
                    }
                    return Ok(trim_polyline_connected(p, &segs, best_i, cutters, pick, edge_mode));
                }
                // CLOSED polyline: straight + width-less → whole-ring trim that
                // removes only the clicked sub-arc (bracketed by the nearest
                // crossings — cutter OR self-intersection) and keeps the rest as
                // one open polyline. Bulge/width closed polylines fall back to
                // the v1 explode below.
                if !has_w {
                    if let Some(pieces) =
                        trim_polyline_whole_closed(p, cutters, pick, edge_mode)
                    {
                        return Ok(pieces);
                    }
                }
                // CLOSED polyline: EXPLODE into independent Line/Arc segments (v1).
                let mut out = Vec::new();
                for (i, s) in segs.into_iter().enumerate() {
                    let w = p.widths.get(i).copied().unwrap_or((0.0, 0.0));
                    if i == best_i {
                        match s.trim_at(cutters, pick, edge_mode) {
                            // Intersects a cutter → normal trim (keep the pieces).
                            Ok(pieces) => {
                                for piece in pieces {
                                    out.push(if has_w { wrap_with_width(piece, w) } else { piece });
                                }
                            }
                            // No intersection with any boundary → REMOVE the
                            // whole clicked segment (push nothing).
                            Err(_) => {}
                        }
                    } else {
                        out.push(if has_w { wrap_with_width(s, w) } else { s });
                    }
                }
                Ok(out)
            }
            Geom::Point(_) =>
                Err("trim: Point has nothing to trim"),
            Geom::Hatch(_) =>
                Err("trim: hatch entities cannot be trimmed"),
            Geom::Spline(_) =>
                Err("trim: spline entities cannot be trimmed in v1 (knot insertion + split + reparametrise pending)"),
            Geom::Wall(w) => {
                // Trim the centerline; wrap each surviving sub-segment
                // as a new Wall with the same thickness. Side lines
                // re-derive on render.
                let line = Geom::Line(w.centerline());
                let pieces = line.trim_at(cutters, pick, edge_mode)?;
                Ok(pieces.into_iter().filter_map(|g| {
                    if let Geom::Line(seg) = g {
                        Some(Geom::Wall(Wall {
                            start: seg.a, end: seg.b, thickness: w.thickness,
                            style: w.style, bulge: 0.0,
                        }))
                    } else { None }
                }).collect())
            }
            Geom::Text(_) =>
                Err("trim: text entities have no curve to cut"),
            Geom::Dimension(_) =>
                Err("trim: dimensions have no curve to cut"),
            Geom::BlockRef(_) =>
                Err("trim: explode the block first"),
            Geom::Viewport(_) =>
                Err("trim: viewport is a paper-space entity"),
        }
    }

    /// Extend this geometry toward the nearest boundary intersection on the
    /// side indicated by `pick`. Symmetric to `trim_at`. Supported targets
    /// in v1: Line and Arc (extend at whichever endpoint the click is closer to).
    pub fn extend_to(
        &self,
        boundaries: &[Geom],
        pick: Vec2,
        edge_mode: bool,
    ) -> Result<Geom, &'static str> {
        use crate::intersect::intersect;
        // Polyline: extend the END SEGMENT nearest the pick toward the boundary
        // and move that free endpoint — handled here BEFORE the whole-target
        // intersection test (a polyline doesn't itself reach the boundary).
        if let Geom::Polyline(p) = self {
            let n = p.vertices.len();
            if n < 2 { return Err("extend: polyline has no segments"); }
            let segs = polyline_segments(p);
            if segs.is_empty() { return Err("extend: polyline has no segments"); }
            let start_pt = p.vertices[0].pos;
            let end_pt = p.vertices[n - 1].pos;
            let at_end = pick.dist(end_pt) <= pick.dist(start_pt);
            let seg_i = if at_end { segs.len() - 1 } else { 0 };
            // The vertex that STAYS put (the inner end of the extended segment).
            let fixed_pt = if at_end { p.vertices[n - 2].pos } else { p.vertices[1].pos };
            let extended = segs[seg_i].extend_to(boundaries, pick, edge_mode)?;
            let (ea, eb) = match &extended {
                Geom::Line(l) => (l.a, l.b),
                Geom::Arc(a)  => a.endpoints(),
                _ => return Err("extend: unsupported polyline end segment"),
            };
            // The free end is whichever extended endpoint is farther from the
            // fixed vertex.
            let new_free = if ea.dist(fixed_pt) > eb.dist(fixed_pt) { ea } else { eb };
            let mut verts = p.vertices.clone();
            let free_idx  = if at_end { n - 1 } else { 0 };
            let bulge_idx = if at_end { n - 2 } else { 0 };
            verts[free_idx].pos = new_free;
            // Recompute the affected segment's bulge if it's an arc.
            verts[bulge_idx].bulge = match &extended {
                Geom::Arc(a) => bulge_from_arc(
                    verts[bulge_idx].pos, verts[bulge_idx + 1].pos, a.center, a.sweep_angle),
                _ => 0.0,
            };
            return Ok(Geom::Polyline(Polyline {
                vertices: verts, closed: p.closed, widths: p.widths.clone(),
            }));
        }
        // Build intersections of the target's INFINITE form with each
        // (possibly extended) boundary — extension is the whole point.
        let target_infinite = self.extended_for_edgemode();
        let mut hits: Vec<Vec2> = Vec::new();
        for b in boundaries {
            let b_eff = if edge_mode { b.extended_for_edgemode() } else { b.clone() };
            hits.extend(intersect(&target_infinite, &b_eff));
        }
        if hits.is_empty() {
            return Err("extend: target has no intersection with the boundary");
        }
        match self {
            Geom::Line(l) => {
                let d = l.b - l.a;
                let len_sq = d.len_sq();
                if len_sq < EPS { return Err("extend: zero-length line"); }
                let to_t = |p: Vec2| -> f64 { (p - l.a).dot(d) / len_sq };
                let at_b = pick.dist(l.b) < pick.dist(l.a);
                if at_b {
                    // Extend forward: smallest t > 1
                    let candidate = hits.iter().map(|&p| to_t(p))
                        .filter(|&t| t > 1.0 + EPS).fold(f64::INFINITY, f64::min);
                    if candidate.is_infinite() {
                        return Err("extend: no boundary intersection past the end of the line");
                    }
                    Ok(Geom::Line(Line { a: l.a, b: l.a + d * candidate }))
                } else {
                    // Extend backward: largest t < 0
                    let candidate = hits.iter().map(|&p| to_t(p))
                        .filter(|&t| t < -EPS).fold(f64::NEG_INFINITY, f64::max);
                    if candidate.is_infinite() {
                        return Err("extend: no boundary intersection before the start of the line");
                    }
                    Ok(Geom::Line(Line { a: l.a + d * candidate, b: l.b }))
                }
            }
            Geom::Arc(arc) => {
                if arc.radius < EPS { return Err("extend: zero-radius arc"); }
                let to_local = |p: Vec2| -> f64 {
                    ((p - arc.center).angle() - arc.start_angle)
                        .rem_euclid(std::f64::consts::TAU)
                };
                let (e1, e2) = arc.endpoints();
                let at_end = pick.dist(e2) < pick.dist(e1);
                if at_end {
                    // Extend sweep: smallest t > sweep_angle
                    let candidate = hits.iter().map(|&p| to_local(p))
                        .filter(|&t| t > arc.sweep_angle + EPS).fold(f64::INFINITY, f64::min);
                    if candidate.is_infinite() || candidate >= std::f64::consts::TAU {
                        return Err("extend: no boundary intersection past the arc end");
                    }
                    Ok(Geom::Arc(Arc {
                        center: arc.center, radius: arc.radius,
                        start_angle: arc.start_angle, sweep_angle: candidate,
                    }))
                } else {
                    // Extend start backward: largest t < 0 (or equivalently t > sweep going CCW past TAU)
                    let candidate = hits.iter().map(|&p| {
                        let raw = to_local(p);
                        if raw > arc.sweep_angle + EPS { raw - std::f64::consts::TAU } else { raw }
                    }).filter(|&t| t < -EPS).fold(f64::NEG_INFINITY, f64::max);
                    if candidate.is_infinite() {
                        return Err("extend: no boundary intersection before the arc start");
                    }
                    let new_start = (arc.start_angle + candidate)
                        .rem_euclid(std::f64::consts::TAU);
                    Ok(Geom::Arc(Arc {
                        center: arc.center, radius: arc.radius,
                        start_angle: new_start,
                        sweep_angle: arc.sweep_angle - candidate,
                    }))
                }
            }
            Geom::Wall(w) => {
                let line = Geom::Line(w.centerline());
                let g = line.extend_to(boundaries, pick, edge_mode)?;
                if let Geom::Line(new_line) = g {
                    Ok(Geom::Wall(Wall {
                        start: new_line.a, end: new_line.b,
                        thickness: w.thickness,
                        style: w.style, bulge: 0.0,
                    }))
                } else { Err("extend wall: unexpected non-Line result") }
            }
            // FIX 1: elliptical arc — the elliptical analogue of the Arc arm, but
            // worked in PARAMETER space (start_param/sweep_param), not geometric
            // angle. `target_infinite` is the full underlying ellipse (see
            // `extended_for_edgemode`), so `hits` are points on that ellipse; map
            // each to its ellipse parameter to grow the swept range to the nearest
            // boundary past the picked end. All ellipse∩{line,arc,circle,ellipse}
            // intersections already exist, so no new intersection code is needed.
            Geom::EllipseArc(ea) => {
                if ea.ellipse.semi_major() < EPS { return Err("extend: degenerate ellipse arc"); }
                let tau = std::f64::consts::TAU;
                // Parameter of a hit (a point ON the ellipse), relative to the
                // arc's start_param, wrapped to [0, TAU).
                let to_local = |p: Vec2| -> f64 {
                    (ea.ellipse.nearest_param(p) - ea.start_param).rem_euclid(tau)
                };
                let (e1, e2) = ea.endpoints();
                let at_end = pick.dist(e2) < pick.dist(e1);
                if at_end {
                    // Grow the sweep forward: smallest param past the current end.
                    let candidate = hits.iter().map(|&p| to_local(p))
                        .filter(|&t| t > ea.sweep_param + EPS).fold(f64::INFINITY, f64::min);
                    if candidate.is_infinite() || candidate >= tau {
                        return Err("extend: no boundary intersection past the ellipse-arc end");
                    }
                    Ok(Geom::EllipseArc(EllipseArc {
                        ellipse: ea.ellipse,
                        start_param: ea.start_param,
                        sweep_param: candidate,
                    }))
                } else {
                    // Grow the start backward: largest param < 0 (wrap the far side).
                    let candidate = hits.iter().map(|&p| {
                        let raw = to_local(p);
                        if raw > ea.sweep_param + EPS { raw - tau } else { raw }
                    }).filter(|&t| t < -EPS).fold(f64::NEG_INFINITY, f64::max);
                    if candidate.is_infinite() {
                        return Err("extend: no boundary intersection before the ellipse-arc start");
                    }
                    let new_start = (ea.start_param + candidate).rem_euclid(tau);
                    Ok(Geom::EllipseArc(EllipseArc {
                        ellipse: ea.ellipse,
                        start_param: new_start,
                        sweep_param: ea.sweep_param - candidate,
                    }))
                }
            }
            // FIX 2: closed curves are genuinely unextendable — say so precisely
            // instead of the old generic "only Line/Arc/Wall" message.
            Geom::Circle(_)  => Err("extend: can't extend a closed circle"),
            Geom::Ellipse(_) => Err("extend: can't extend a closed ellipse"),
            _ => Err("extend: unsupported target type (spline/hatch extend not yet supported)"),
        }
    }

    /// Split into two pieces at the projection of `at` onto the curve.
    /// Both pieces inherit nothing from style — the caller wraps them in
    /// DObjects with the original's style.
    /// Returns Err for Circle (single click can't define which side to keep)
    /// and Point (nothing to split). Closed polylines split into two open
    /// polylines.
    pub fn split_at(&self, at: Vec2) -> Result<(Geom, Geom), &'static str> {
        match self {
            Geom::Line(l) => {
                let d = l.b - l.a;
                let len_sq = d.len_sq();
                if len_sq < EPS { return Err("split: zero-length line"); }
                let t = ((at - l.a).dot(d) / len_sq).clamp(EPS, 1.0 - EPS);
                let mid = l.a + d * t;
                Ok((Geom::Line(Line { a: l.a, b: mid }),
                    Geom::Line(Line { a: mid, b: l.b })))
            }
            Geom::Arc(a) => {
                if a.radius < EPS { return Err("split: zero-radius arc"); }
                let ang = ((at - a.center).angle() - a.start_angle)
                    .rem_euclid(std::f64::consts::TAU);
                // G3: `f64::clamp` PANICS when min > max. For a near-zero sweep,
                // `sweep_angle - EPS < EPS`, so bail before clamping.
                if a.sweep_angle < 2.0 * EPS { return Err("split: arc too small to split"); }
                let split = ang.clamp(EPS, a.sweep_angle - EPS);
                Ok((Geom::Arc(Arc {
                    center: a.center, radius: a.radius,
                    start_angle: a.start_angle, sweep_angle: split,
                }), Geom::Arc(Arc {
                    center: a.center, radius: a.radius,
                    start_angle: (a.start_angle + split).rem_euclid(std::f64::consts::TAU),
                    sweep_angle: a.sweep_angle - split,
                })))
            }
            Geom::EllipseArc(ea) => {
                let t = ea.ellipse.nearest_param(at);
                let local = (t - ea.start_param).rem_euclid(std::f64::consts::TAU);
                // G3: same near-zero-sweep clamp panic as the Arc arm.
                if ea.sweep_param < 2.0 * EPS { return Err("split: ellipse-arc too small to split"); }
                let split = local.clamp(EPS, ea.sweep_param - EPS);
                Ok((Geom::EllipseArc(EllipseArc {
                    ellipse: ea.ellipse,
                    start_param: ea.start_param, sweep_param: split,
                }), Geom::EllipseArc(EllipseArc {
                    ellipse: ea.ellipse,
                    start_param: (ea.start_param + split).rem_euclid(std::f64::consts::TAU),
                    sweep_param: ea.sweep_param - split,
                })))
            }
            Geom::Polyline(p) => {
                if p.vertices.len() < 2 { return Err("split: polyline needs 2+ vertices"); }
                // Find the segment closest to `at`; split that one.
                let n = p.vertices.len();
                let pairs = if p.closed { n } else { n - 1 };
                let mut best: Option<(usize, f64, Vec2)> = None;
                for i in 0..pairs {
                    let a = p.vertices[i].pos;
                    let b = p.vertices[(i + 1) % n].pos;
                    let d = b - a;
                    let len_sq = d.len_sq();
                    if len_sq < EPS { continue; }
                    let t = ((at - a).dot(d) / len_sq).clamp(0.0, 1.0);
                    let foot = a + d * t;
                    let dist = foot.dist(at);
                    if best.map_or(true, |(_, bd, _)| dist < bd) {
                        best = Some((i, dist, foot));
                    }
                }
                let (seg, _, foot) = best.ok_or("split: degenerate polyline")?;
                // Build first piece: vertices[0..=seg] + foot
                let mut first: Vec<PolyVertex> = p.vertices[..=seg].iter().cloned().collect();
                first.push(PolyVertex { pos: foot, bulge: 0.0 });
                // Build second piece: foot + vertices[seg+1..] (or wrap for closed)
                let mut second: Vec<PolyVertex> =
                    vec![PolyVertex { pos: foot, bulge: 0.0 }];
                if p.closed {
                    for i in 0..n {
                        let idx = (seg + 1 + i) % n;
                        second.push(p.vertices[idx].clone());
                        if idx == seg { break; }
                    }
                } else {
                    for v in &p.vertices[seg + 1..] {
                        second.push(v.clone());
                    }
                }
                Ok((Geom::Polyline(Polyline { vertices: first,  closed: false, widths: Vec::new() }),
                    Geom::Polyline(Polyline { vertices: second, closed: false, widths: Vec::new() })))
            }
            Geom::Circle(_) =>
                Err("split: circle needs TWO break points (1-click break not allowed)"),
            Geom::Ellipse(_) =>
                Err("split: closed ellipse needs TWO break points"),
            Geom::Point(_) =>
                Err("split: cannot split a point"),
            Geom::Hatch(_) =>
                Err("split: hatch entities cannot be split"),
            Geom::Spline(_) =>
                Err("split: spline entities cannot be split in v1 (knot insertion pending)"),
            Geom::Wall(w) => {
                // Split the centerline at `at`; wrap each piece as a
                // Wall with the same thickness.
                let line = Geom::Line(w.centerline());
                let (g1, g2) = line.split_at(at)?;
                match (g1, g2) {
                    (Geom::Line(l1), Geom::Line(l2)) => Ok((
                        Geom::Wall(Wall { start: l1.a, end: l1.b, thickness: w.thickness, style: w.style, bulge: 0.0 }),
                        Geom::Wall(Wall { start: l2.a, end: l2.b, thickness: w.thickness, style: w.style, bulge: 0.0 }),
                    )),
                    _ => Err("split wall: unexpected non-Line result"),
                }
            }
            Geom::Text(_) =>
                Err("split: cannot split a text entity"),
            Geom::Dimension(_) =>
                Err("split: cannot split a dimension entity"),
            Geom::BlockRef(_) =>
                Err("split: explode the block first"),
            Geom::Viewport(_) =>
                Err("split: viewport is a paper-space entity"),
        }
    }
}

/// Re-join the TOUCHING fragments a trim leaves on a CLOSED curve. The trim
/// over-splits a circle / ellipse at EVERY cut point; after the clicked arc is
/// removed, the remaining consecutive arcs share their cut points and should
/// merge back into the natural run(s). Only fragments that actually TOUCH are
/// merged — the removed gap is preserved (so removing a middle arc still leaves
/// two parts). Lines and everything else pass through untouched (no collinear-
/// across-a-gap merge, which would undo the trim). Used right after a trim pick.
pub fn join_trim_survivors(pieces: Vec<Geom>) -> Vec<Geom> {
    let mut out: Vec<Geom> = Vec::new();
    let mut arcs:  Vec<Arc> = Vec::new();
    let mut earcs: Vec<EllipseArc> = Vec::new();
    for g in pieces {
        match g {
            Geom::Arc(a)        => arcs.push(a),
            Geom::EllipseArc(e) => earcs.push(e),
            other               => out.push(other),
        }
    }
    // Arcs grouped by (center, radius).
    while let Some(first) = arcs.first().copied() {
        let same = |a: &Arc| (a.center - first.center).len() < JOIN_EPS
            && (a.radius - first.radius).abs() < JOIN_EPS;
        let group: Vec<Arc> = arcs.iter().copied().filter(|a| same(a)).collect();
        arcs.retain(|a| !same(a));
        let ivs: Vec<(f64, f64)> = group.iter().map(|a| (a.start_angle, a.sweep_angle)).collect();
        let (merged, full) = crate::math::circular_union(&ivs);
        if full {
            out.push(Geom::Circle(Circle { center: first.center, radius: first.radius }));
        } else {
            for (s, sw) in merged {
                out.push(Geom::Arc(Arc {
                    center: first.center, radius: first.radius,
                    start_angle: s, sweep_angle: sw }));
            }
        }
    }
    // Ellipse arcs grouped by underlying ellipse.
    while let Some(first) = earcs.first().copied() {
        let same = |e: &EllipseArc| same_ellipse(&e.ellipse, &first.ellipse);
        let group: Vec<EllipseArc> = earcs.iter().copied().filter(|e| same(e)).collect();
        earcs.retain(|e| !same(e));
        let ivs: Vec<(f64, f64)> = group.iter().map(|e| (e.start_param, e.sweep_param)).collect();
        let (merged, full) = crate::math::circular_union(&ivs);
        if full {
            out.push(Geom::Ellipse(first.ellipse));
        } else {
            for (s, sw) in merged {
                out.push(Geom::EllipseArc(EllipseArc {
                    ellipse: first.ellipse, start_param: s, sweep_param: sw }));
            }
        }
    }
    out
}

fn same_ellipse(a: &Ellipse, b: &Ellipse) -> bool {
    (a.center - b.center).len() < JOIN_EPS
        && (a.major - b.major).len() < JOIN_EPS
        && (a.ratio - b.ratio).abs() < JOIN_EPS
}

// `circular_union` moved to `math.rs` (`crate::math::circular_union`) so `join`
// can share it without depending on trim internals (B16b/G6). Same gap-rotation
// algorithm; the disjoint-only `total >= TAU` shortcut was dropped there (it
// falsely reports "full" for join's overlapping inputs; disjoint trim inputs are
// unaffected — no gap ⟺ full either way).

#[cfg(test)]
mod split_at_g3_tests {
    use super::*;

    // G3: `f64::clamp` panics when min > max. A near-zero-sweep arc / ellipse-arc
    // must return Err, not panic (reachable by splitting a degenerate curve).
    #[test]
    fn tiny_arc_split_errs_no_panic() {
        let g = Geom::Arc(Arc {
            center: Vec2::new(0.0, 0.0), radius: 5.0,
            start_angle: 0.0, sweep_angle: 1e-10,
        });
        assert!(g.split_at(Vec2::new(5.0, 0.0)).is_err());
    }

    #[test]
    fn tiny_ellipse_arc_split_errs_no_panic() {
        let g = Geom::EllipseArc(EllipseArc {
            ellipse: Ellipse {
                center: Vec2::new(0.0, 0.0), major: Vec2::new(5.0, 0.0), ratio: 0.5,
            },
            start_param: 0.0, sweep_param: 1e-10,
        });
        assert!(g.split_at(Vec2::new(5.0, 0.0)).is_err());
    }

    #[test]
    fn normal_arc_still_splits_into_two_summing_to_original() {
        use std::f64::consts::PI;
        let g = Geom::Arc(Arc {
            center: Vec2::new(0.0, 0.0), radius: 5.0,
            start_angle: 0.0, sweep_angle: PI,
        });
        let (a, b) = g.split_at(Vec2::new(0.0, 5.0)).expect("a PI arc must split");
        let (sa, sb) = match (a, b) {
            (Geom::Arc(a), Geom::Arc(b)) => (a.sweep_angle, b.sweep_angle),
            _ => panic!("expected two arcs"),
        };
        assert!(sa > EPS && sb > EPS, "both halves must be non-degenerate");
        assert!((sa + sb - PI).abs() < 1e-6, "sweeps must sum to the original");
    }
}


/// Regression tests for the WHOLE-PATH polyline trim (`trim_polyline_whole` /
/// `trim_polyline_whole_closed`) — the node-based model where a polyline's
/// NODES are its vertices AND every crossing (external cutters + the
/// polyline's own self-intersections), and a click removes ONLY the sub-edge
/// between the two nearest nodes.
///
/// Origin bug this pins: trimming a SELF-CROSSING polyline against itself used
/// to delete a whole vertex-to-vertex segment (the target was filtered out of
/// its own cutter list, so nothing cut it), instead of cutting at the crossing.
#[cfg(test)]
mod polyline_whole_trim_tests {
    use super::*;

    fn pv(x: f64, y: f64) -> PolyVertex { PolyVertex { pos: Vec2::new(x, y), bulge: 0.0 } }
    fn open_pl(v: Vec<PolyVertex>) -> Geom {
        Geom::Polyline(Polyline { vertices: v, closed: false, widths: Vec::new() })
    }
    fn verts_of(g: &Geom) -> Vec<Vec2> {
        match g { Geom::Polyline(p) => p.vertices.iter().map(|v| v.pos).collect(),
                  _ => Vec::new() }
    }
    fn near(a: Vec2, b: Vec2) -> bool { (a - b).len() < 1e-6 }

    /// A self-crossing OPEN polyline: (0,0)→(10,10)→(10,0)→(0,10). The first
    /// and last segments cross at (5,5). Clicking the stub BEFORE the crossing
    /// removes only (0,0)→(5,5); everything from the crossing onward survives
    /// as ONE still-connected run. NO external cutters — it cuts itself.
    #[test]
    fn self_crossing_open_pline_removes_only_the_clicked_arm() {
        let poly = open_pl(vec![pv(0.0,0.0), pv(10.0,10.0), pv(10.0,0.0), pv(0.0,10.0)]);
        let pieces = poly.trim_at(&[], Vec2::new(2.0, 2.0), false).expect("trims");
        assert_eq!(pieces.len(), 1, "one connected run survives; got {}", pieces.len());
        let v = verts_of(&pieces[0]);
        assert!(near(v[0], Vec2::new(5.0, 5.0)),
            "survivor must START at the self-crossing (5,5); got {:?}", v[0]);
        assert!(!v.iter().any(|p| near(*p, Vec2::new(0.0, 0.0))),
            "the clicked stub's free end (0,0) must be gone; got {v:?}");
        assert!(v.iter().any(|p| near(*p, Vec2::new(0.0, 10.0))),
            "the far end (0,10) must survive — only the clicked arm is removed");
    }

    /// Same shape, clicked BETWEEN the crossing (gp 0.5) and the vertex
    /// (gp 1.0): only that sub-edge goes, leaving TWO runs. This is what
    /// distinguishes the node-based model from removing a whole segment.
    #[test]
    fn click_between_crossing_and_vertex_removes_only_that_subedge() {
        let poly = open_pl(vec![pv(0.0,0.0), pv(10.0,10.0), pv(10.0,0.0), pv(0.0,10.0)]);
        let pieces = poly.trim_at(&[], Vec2::new(7.0, 7.0), false).expect("trims");
        assert_eq!(pieces.len(), 2, "crossing→vertex sub-edge removed ⇒ 2 runs; got {}", pieces.len());
        let a = verts_of(&pieces[0]);
        assert!(near(a[0], Vec2::new(0.0, 0.0)) && near(a[1], Vec2::new(5.0, 5.0)),
            "first run is (0,0)→(5,5); got {a:?}");
        let b = verts_of(&pieces[1]);
        assert!(near(b[0], Vec2::new(10.0, 10.0)),
            "second run restarts at the vertex (10,10); got {:?}", b[0]);
    }

    /// A CLOSED square, no cutters: clicking one edge removes just that edge
    /// and the ring survives as ONE open polyline (the complementary arc),
    /// rather than exploding into independent segments.
    #[test]
    fn closed_ring_click_removes_only_that_edge_and_stays_one_run() {
        let sq = Geom::Polyline(Polyline {
            vertices: vec![pv(0.0,0.0), pv(10.0,0.0), pv(10.0,10.0), pv(0.0,10.0)],
            closed: true, widths: Vec::new(),
        });
        let pieces = sq.trim_at(&[], Vec2::new(5.0, 0.0), false).expect("trims");
        assert_eq!(pieces.len(), 1, "ring survives as ONE open run; got {}", pieces.len());
        match &pieces[0] {
            Geom::Polyline(p) => {
                assert!(!p.closed, "the survivor must be OPEN (a gap was cut)");
                let v: Vec<Vec2> = p.vertices.iter().map(|x| x.pos).collect();
                assert!(near(v[0], Vec2::new(10.0, 0.0)),
                    "survivor starts at the far node of the removed edge; got {:?}", v[0]);
                assert!(near(*v.last().unwrap(), Vec2::new(0.0, 0.0)),
                    "…and wraps round to the other node; got {:?}", v.last().unwrap());
            }
            other => panic!("expected a Polyline, got {other:?}"),
        }
    }

    /// Guard: the whole-path model is STRAIGHT-only. A polyline carrying a
    /// bulge must fall back (None) to the per-segment path, or curved
    /// polylines would be silently flattened.
    #[test]
    fn bulged_polyline_falls_back_to_per_segment() {
        let curved = Polyline {
            vertices: vec![
                PolyVertex { pos: Vec2::new(0.0, 0.0), bulge: 0.5 },   // arc segment
                PolyVertex { pos: Vec2::new(10.0, 0.0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(20.0, 0.0), bulge: 0.0 }],
            closed: false, widths: Vec::new(),
        };
        assert!(trim_polyline_whole(&curved, &[], Vec2::new(5.0, 1.0), false).is_none(),
            "bulge ⇒ fall back to the per-segment trim, never flatten the arc");
    }

    /// Guard: width-carrying polylines also fall back, so per-segment widths
    /// aren't dropped by the width-less whole-path builder.
    #[test]
    fn width_polyline_falls_back_to_per_segment() {
        let wide = Polyline {
            vertices: vec![pv(0.0,0.0), pv(10.0,0.0), pv(20.0,0.0)],
            closed: false, widths: vec![(1.0, 1.0), (1.0, 1.0)],
        };
        assert!(trim_polyline_whole(&wide, &[], Vec2::new(5.0, 0.0), false).is_none(),
            "widths ⇒ fall back so the taper survives");
    }
}
