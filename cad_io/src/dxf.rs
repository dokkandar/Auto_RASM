// DXF ASCII reader + writer.
//
// DXF format: alternating lines of (group code, value). Group codes are
// integers; values are strings/ints/floats depending on the code's type.
// Files are organized into SECTIONs (HEADER / TABLES / BLOCKS / ENTITIES
// / OBJECTS), each delimited by `0\nSECTION` ... `0\nENDSEC`.
//
// We implement a minimal subset sufficient to round-trip RUST_CAD's seven
// Geom variants plus layer + linetype tables. AutoCAD-specific niceties
// (handles, extrusion vectors, true-color, lineweight enum, dimstyles,
// blocks) are skipped on read (silently) and emitted on write only when
// the data exists. Files written by RUST_CAD open cleanly in LibreCAD
// and AutoCAD.

use cad_kernel::{
    Arc, Block, BlockRef, Circle, Color, DObject, Document, Ellipse, EllipseArc,
    Geom, Layer, Line, Lineweight, Linetype, LinetypeTable, Point, PolyVertex,
    Polyline, Vec2,
};

// ============================================================================
//   READER
// ============================================================================

/// Parse DXF ASCII text into a fresh `Document`. Errors only on
/// fundamentally unreadable input (broken line pairs); unknown entities
/// and unknown group codes are silently skipped.
pub fn read_dxf(text: &str) -> Result<Document, String> {
    let pairs = parse_pairs(text)?;
    let mut doc = Document::default();
    let mut i = 0;
    while i < pairs.len() {
        let (code, value) = &pairs[i];
        if *code == 0 && value == "SECTION" && i + 1 < pairs.len() {
            let (c2, name) = &pairs[i + 1];
            if *c2 == 2 {
                match name.as_str() {
                    // HEADER was skipped entirely until units existed. It carries
                    // $INSUNITS, which is how an imported plan states its own scale —
                    // the difference between a 3 m wall and a 3000 m one.
                    "HEADER"   => i = read_header(&pairs, i + 2, &mut doc),
                    "TABLES"   => i = read_tables(&pairs, i + 2, &mut doc),
                    // BLOCKS precedes ENTITIES in the file, so block defs land
                    // in the table before any INSERT in ENTITIES resolves them.
                    "BLOCKS"   => i = read_blocks(&pairs, i + 2, &mut doc),
                    "ENTITIES" => i = read_entities(&pairs, i + 2, &mut doc),
                    _ => i = skip_to_endsec(&pairs, i + 2),
                }
                continue;
            }
        }
        i += 1;
    }
    Ok(doc)
}

/// Tokenize the source into (code, value) pairs. DXF files use CRLF or
/// LF; we tolerate either. The line *after* the code line is the value;
/// trailing whitespace is trimmed.
fn parse_pairs(text: &str) -> Result<Vec<(i32, String)>, String> {
    let mut lines = text.lines();
    let mut out = Vec::new();
    while let Some(code_line) = lines.next() {
        let code_str = code_line.trim();
        if code_str.is_empty() { continue; }
        let value_line = lines.next()
            .ok_or_else(|| "DXF: code line without value line".to_string())?;
        let code: i32 = code_str.parse()
            .map_err(|_| format!("DXF: bad group code '{}'", code_str))?;
        out.push((code, value_line.trim().to_string()));
    }
    Ok(out)
}

/// DXF `$INSUNITS` code → metres per drawing unit.
///
/// Only the codes a real architectural file uses are mapped; anything else
/// (miles, microinches, astronomical units…) is treated as "not stated", which
/// is the honest answer — better an assumed 1.0 than a silently wrong scale.
/// Code 0 is *unitless*, which is precisely "nobody said".
pub fn insunits_to_metres(code: i32) -> Option<f64> {
    match code {
        1 => Some(cad_kernel::DocUnits::INCH),
        2 => Some(cad_kernel::DocUnits::FOOT),
        4 => Some(cad_kernel::DocUnits::MM),
        5 => Some(cad_kernel::DocUnits::CM),
        6 => Some(cad_kernel::DocUnits::M),
        _ => None,   // 0 = unitless, and every exotic unit
    }
}

/// Metres per unit → DXF `$INSUNITS` code. `0` (unitless) for anything with no
/// exact DXF spelling, so we never assert a unit the file cannot express.
pub fn metres_to_insunits(mpu: f64) -> i32 {
    const EPS: f64 = 1e-9;
    if (mpu - cad_kernel::DocUnits::MM).abs()   < EPS { 4 }
    else if (mpu - cad_kernel::DocUnits::CM).abs()   < EPS { 5 }
    else if (mpu - cad_kernel::DocUnits::M).abs()    < EPS { 6 }
    else if (mpu - cad_kernel::DocUnits::INCH).abs() < EPS { 1 }
    else if (mpu - cad_kernel::DocUnits::FOOT).abs() < EPS { 2 }
    else { 0 }
}

/// Read the HEADER section, taking only what we understand — today `$INSUNITS`.
///
/// A DXF header variable is `9 $NAME` followed by the value pair; for
/// `$INSUNITS` that value is code 70 (int). When the file states a unit we
/// record it as **Declared**, so the app knows the scale was asserted by the
/// file rather than assumed by us. Geometry is NEVER rescaled here — the
/// numbers stay exactly as authored; only their MEANING is now known.
fn read_header(pairs: &[(i32, String)], start: usize, doc: &mut Document) -> usize {
    let mut i = start;
    while i < pairs.len() {
        let (c, v) = &pairs[i];
        if *c == 0 && v == "ENDSEC" { return i + 1; }
        if *c == 9 && v == "$INSUNITS" {
            if let Some((70, val)) = pairs.get(i + 1).map(|(c, v)| (*c, v)) {
                if let Some(mpu) = val.trim().parse::<i32>().ok().and_then(insunits_to_metres) {
                    doc.units = cad_kernel::DocUnits::new(mpu, cad_kernel::UnitSource::Declared);
                }
            }
        }
        i += 1;
    }
    pairs.len()
}

fn skip_to_endsec(pairs: &[(i32, String)], start: usize) -> usize {
    let mut i = start;
    while i < pairs.len() {
        let (c, v) = &pairs[i];
        if *c == 0 && v == "ENDSEC" { return i + 1; }
        i += 1;
    }
    pairs.len()
}

fn read_tables(pairs: &[(i32, String)], start: usize, doc: &mut Document) -> usize {
    let mut i = start;
    while i < pairs.len() {
        let (c, v) = &pairs[i];
        if *c == 0 && v == "ENDSEC" { return i + 1; }
        if *c == 0 && v == "TABLE" && i + 1 < pairs.len() {
            let (c2, name) = &pairs[i + 1];
            if *c2 == 2 {
                match name.as_str() {
                    "LAYER" => i = read_layer_table(pairs, i + 2, doc),
                    "LTYPE" => i = read_ltype_table(pairs, i + 2, doc),
                    _       => i = skip_to_endtab(pairs, i + 2),
                }
                continue;
            }
        }
        i += 1;
    }
    pairs.len()
}

fn skip_to_endtab(pairs: &[(i32, String)], start: usize) -> usize {
    let mut i = start;
    while i < pairs.len() {
        let (c, v) = &pairs[i];
        if *c == 0 && v == "ENDTAB" { return i + 1; }
        i += 1;
    }
    pairs.len()
}

fn read_layer_table(pairs: &[(i32, String)], start: usize, doc: &mut Document) -> usize {
    let mut i = start;
    while i < pairs.len() {
        let (c, v) = &pairs[i];
        if *c == 0 && v == "ENDTAB" { return i + 1; }
        if *c == 0 && v == "LAYER" {
            // Accumulate this layer's fields until the next 0-group.
            let mut name = String::new();
            let mut color = Color::Aci(7);   // ACI 7 = white default
            let mut lt_name = String::from("Continuous");
            let mut flags: i32 = 0;
            i += 1;
            while i < pairs.len() && pairs[i].0 != 0 {
                match pairs[i].0 {
                    2  => name    = pairs[i].1.clone(),
                    62 => {
                        let aci: i32 = pairs[i].1.parse().unwrap_or(7);
                        // Negative ACI = layer off; magnitude = the color.
                        let off = aci < 0;
                        let abs = aci.unsigned_abs() as u8;
                        color = Color::Aci(abs);
                        if off { flags |= 0x01; }   // mark hidden
                    }
                    6  => lt_name = pairs[i].1.clone(),
                    70 => flags |= pairs[i].1.parse::<i32>().unwrap_or(0),
                    _ => {}
                }
                i += 1;
            }
            if !name.is_empty() {
                // "0" already exists at id 0; reuse it instead of duplicating.
                let lt_id = doc.linetypes.find(&lt_name)
                    .unwrap_or(LinetypeTable::CONTINUOUS);
                if let Some(existing) = doc.layers.find(&name) {
                    if let Some(l) = doc.layers.get_mut(existing) {
                        l.color    = color;
                        l.linetype = lt_id;
                        l.visible  = (flags & 0x01) == 0;
                        l.frozen   = (flags & 0x01) != 0;
                        l.locked   = (flags & 0x04) != 0;
                    }
                } else {
                    doc.layers.add(Layer {
                        name,
                        color,
                        linetype:   lt_id,
                        lineweight: Lineweight::Default,
                        visible:    (flags & 0x01) == 0,
                        locked:     (flags & 0x04) != 0,
                        frozen:     (flags & 0x01) != 0,
                        plottable:  true,
                    });
                }
            }
            continue;
        }
        i += 1;
    }
    pairs.len()
}

fn read_ltype_table(pairs: &[(i32, String)], start: usize, doc: &mut Document) -> usize {
    let mut i = start;
    while i < pairs.len() {
        let (c, v) = &pairs[i];
        if *c == 0 && v == "ENDTAB" { return i + 1; }
        if *c == 0 && v == "LTYPE" {
            let mut name = String::new();
            let mut desc = String::new();
            let mut pattern: Vec<f32> = Vec::new();
            i += 1;
            while i < pairs.len() && pairs[i].0 != 0 {
                match pairs[i].0 {
                    2  => name = pairs[i].1.clone(),
                    3  => desc = pairs[i].1.clone(),
                    49 => {
                        // dash length (positive) or gap (negative) — convert to
                        // alternating positive lengths for our pattern repr
                        if let Ok(v) = pairs[i].1.parse::<f32>() {
                            pattern.push(v.abs());
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            // ByBlock / ByLayer are DXF sentinels, not real linetypes — never
            // add them as table entries (our writer emits them for AutoCAD; the
            // model represents them as Color/Linetype sentinels, not rows).
            let is_sentinel = name.eq_ignore_ascii_case("ByBlock")
                || name.eq_ignore_ascii_case("ByLayer");
            if !name.is_empty() && !is_sentinel && doc.linetypes.find(&name).is_none() {
                doc.linetypes.add(Linetype { name, description: desc, pattern });
            }
            continue;
        }
        i += 1;
    }
    pairs.len()
}

fn read_entities(pairs: &[(i32, String)], start: usize, doc: &mut Document) -> usize {
    let mut i = start;
    while i < pairs.len() {
        let (c, v) = &pairs[i];
        if *c == 0 && v == "ENDSEC" { return i + 1; }
        if *c == 0 {
            let entity_kind = v.clone();
            // Collect this entity's fields until the next 0-group.
            let mut fields: Vec<(i32, String)> = Vec::new();
            i += 1;
            while i < pairs.len() && pairs[i].0 != 0 {
                fields.push(pairs[i].clone());
                i += 1;
            }
            if let Some(d) = build_entity(&entity_kind, &fields, doc) {
                doc.push(d);
            }
            continue;
        }
        i += 1;
    }
    pairs.len()
}

/// Read the BLOCKS section into `doc.blocks`. Each `BLOCK … ENDBLK` becomes a
/// `Block` (name + base point + contained entities, parsed with `build_entity`,
/// so nested INSERTs and every supported geom work). Special/anonymous records
/// (names starting with `*` — *Model_Space, *Paper_Space, *U### hatch/dim
/// blocks) are skipped: their geometry already lives in ENTITIES, and importing
/// them would duplicate it. INSERTs in ENTITIES resolve to these by name.
fn read_blocks(pairs: &[(i32, String)], start: usize, doc: &mut Document) -> usize {
    // TWO passes so nested INSERTs resolve regardless of definition order:
    //   pass 1 registers every real block name (empty placeholder, fixes ids);
    //   pass 2 fills each block's base + entities (build_entity now resolves
    //   nested INSERTs by name — forward references included).
    // ---- pass 1: register names -----------------------------------------
    let end;
    let mut i = start;
    loop {
        if i >= pairs.len() { end = pairs.len(); break; }
        let (c, v) = &pairs[i];
        if *c == 0 && v == "ENDSEC" { end = i + 1; break; }
        if *c == 0 && v == "BLOCK" {
            let name = block_name(pairs, i + 1);
            if is_real_block(&name) && doc.blocks.find(&name).is_none() {
                doc.blocks.add(Block {
                    name, base: Vec2::new(0.0, 0.0), dobjects: Vec::new(),
                    smart: false, params: Vec::new(), cut_edges: Vec::new(),
                });
            }
            i = skip_to_endblk(pairs, i + 1);
            continue;
        }
        i += 1;
    }
    // ---- pass 2: fill base point + contained entities -------------------
    let mut i = start;
    while i < end {
        let (c, v) = &pairs[i];
        if *c == 0 && v == "BLOCK" {
            i += 1;
            let mut name = String::new();
            let mut base = Vec2::new(0.0, 0.0);
            while i < pairs.len() && pairs[i].0 != 0 {
                match pairs[i].0 {
                    2  => name   = pairs[i].1.clone(),
                    10 => base.x = pairs[i].1.parse().unwrap_or(0.0),
                    20 => base.y = pairs[i].1.parse().unwrap_or(0.0),
                    _  => {}
                }
                i += 1;
            }
            let mut dobjects: Vec<DObject> = Vec::new();
            while i < pairs.len() {
                let (c2, v2) = &pairs[i];
                if *c2 == 0 && (v2 == "ENDBLK" || v2 == "ENDSEC") {
                    if v2 == "ENDBLK" { i += 1; }
                    break;
                }
                if *c2 == 0 {
                    let kind = v2.clone();
                    i += 1;
                    let mut fields: Vec<(i32, String)> = Vec::new();
                    while i < pairs.len() && pairs[i].0 != 0 {
                        fields.push(pairs[i].clone());
                        i += 1;
                    }
                    // build_entity resolves nested INSERTs via doc.blocks (all
                    // names are registered now, so order doesn't matter).
                    if let Some(d) = build_entity(&kind, &fields, doc) { dobjects.push(d); }
                    continue;
                }
                i += 1;
            }
            if let Some(id) = doc.blocks.find(&name) {
                doc.blocks.blocks[id as usize].base = base;
                doc.blocks.blocks[id as usize].dobjects = dobjects;
            }
            continue;
        }
        i += 1;
    }
    end
}

/// First `2` (name) group of a BLOCK header, scanning until the next 0-group.
fn block_name(pairs: &[(i32, String)], start: usize) -> String {
    let mut i = start;
    while i < pairs.len() && pairs[i].0 != 0 {
        if pairs[i].0 == 2 { return pairs[i].1.clone(); }
        i += 1;
    }
    String::new()
}

fn skip_to_endblk(pairs: &[(i32, String)], start: usize) -> usize {
    let mut i = start;
    while i < pairs.len() {
        let (c, v) = &pairs[i];
        if *c == 0 && v == "ENDBLK" { return i + 1; }
        if *c == 0 && v == "ENDSEC" { return i; }
        i += 1;
    }
    pairs.len()
}

/// Whether to import a block's geometry. Skip ONLY the model/paper-space layout
/// records (their entities live in the ENTITIES section — importing them would
/// duplicate). Anonymous blocks (`*U##`/`*D##`/`*X##`, used by hatches, dynamic
/// blocks and groups) hold REAL geometry referenced by nested INSERTs, so they
/// MUST be kept — skipping them scatters fixtures into missing parts.
fn is_real_block(name: &str) -> bool {
    if name.is_empty() { return false; }
    let u = name.to_ascii_uppercase();
    !(u.starts_with("*MODEL_SPACE") || u.starts_with("*PAPER_SPACE"))
}

fn build_entity(kind: &str, fields: &[(i32, String)], doc: &Document) -> Option<DObject> {
    let mut layer_name = String::new();
    let mut color: Option<Color> = None;
    let mut linetype_name: Option<String> = None;
    let mut visible = true;
    // helpers — return None when the field is missing or unparseable
    let get_f = |code: i32| -> Option<f64> {
        fields.iter().find(|(c, _)| *c == code).and_then(|(_, v)| v.parse().ok())
    };
    let get_i = |code: i32| -> Option<i32> {
        fields.iter().find(|(c, _)| *c == code).and_then(|(_, v)| v.parse().ok())
    };

    for (c, v) in fields {
        match *c {
            8  => layer_name = v.clone(),
            62 => {
                if let Ok(aci) = v.parse::<i32>() {
                    color = Some(if aci == 256 { Color::ByLayer }
                                 else if aci == 0 { Color::ByBlock }
                                 else { Color::Aci(aci.unsigned_abs() as u8) });
                }
            }
            6  => linetype_name = Some(v.clone()),
            60 => visible = v.parse::<i32>().unwrap_or(0) == 0,
            _  => {}
        }
    }

    let geom = match kind {
        "LINE" => Geom::Line(Line {
            a: Vec2::new(get_f(10)?, get_f(20)?),
            b: Vec2::new(get_f(11)?, get_f(21)?),
        }),
        "CIRCLE" => Geom::Circle(Circle {
            center: Vec2::new(get_f(10)?, get_f(20)?),
            radius: get_f(40)?,
        }),
        "ARC" => {
            let sa = get_f(50)?.to_radians();
            let ea = get_f(51)?.to_radians();
            // `start == end` is ambiguous: the RAW (un-wrapped) difference tells
            // them apart. raw≈0 is a DEGENERATE zero-length arc — AutoCAD emits
            // these from spline-fit / explode and renders nothing, so DROP it.
            // raw≈±360 is a true full circle written as an arc → TAU. The old
            // `sweep<1e-9 → TAU` collapsed BOTH to a full circle, so a degenerate
            // arc imported as a spurious CIRCLE (bug: unwanted circle on block insert).
            let raw = ea - sa;
            let sweep = raw.rem_euclid(std::f64::consts::TAU);
            let sweep = if sweep < 1e-9 {
                if raw.abs() < 1e-6 { return None; }   // degenerate → skip
                std::f64::consts::TAU                    // genuine full circle
            } else { sweep };
            Geom::Arc(Arc {
                center: Vec2::new(get_f(10)?, get_f(20)?),
                radius: get_f(40)?,
                start_angle: sa.rem_euclid(std::f64::consts::TAU),
                sweep_angle: sweep,
            })
        }
        "ELLIPSE" => {
            // 10/20 = center, 11/21 = major-axis vector (relative to center),
            // 40 = ratio, 41 = start param, 42 = end param.
            let center = Vec2::new(get_f(10)?, get_f(20)?);
            let major  = Vec2::new(get_f(11)?, get_f(21)?);
            let ratio  = get_f(40)?;
            let el = Ellipse { center, major, ratio };
            let sp = get_f(41).unwrap_or(0.0);
            let ep = get_f(42).unwrap_or(std::f64::consts::TAU);
            // Full ellipse <-> partial: if start ~= 0 and end ~= TAU, treat as full.
            if (sp.abs() < 1e-9) && ((ep - std::f64::consts::TAU).abs() < 1e-9) {
                Geom::Ellipse(el)
            } else {
                let sweep = (ep - sp).rem_euclid(std::f64::consts::TAU);
                let sweep = if sweep < 1e-9 { std::f64::consts::TAU } else { sweep };
                Geom::EllipseArc(EllipseArc {
                    ellipse: el,
                    start_param: sp.rem_euclid(std::f64::consts::TAU),
                    sweep_param: sweep,
                })
            }
        }
        "POINT" => Geom::Point(Point {
            location: Vec2::new(get_f(10)?, get_f(20)?),
            style: 0, size: 0.0,
        }),
        "TEXT" => {
            // Mirror the TEXT writer (~write side): 10/20 = insertion point,
            // 40 = height, 1 = the string, 50 = rotation DEGREES, 72 = HAlign
            // (0/1/2 = Left/Center/Right). Code 1 is textual, so read it straight
            // off `fields` (get_f/get_i are numeric-only). Text style (code 7) and
            // vertical alignment aren't emitted by the writer → default STANDARD /
            // Baseline. NOTE: an exported DIMENSION is written as a TEXT entity, so
            // it round-trips back here as a Text dobject carrying its label — the
            // intended v1 behaviour (no Dimension reconstruction in this slice).
            let text = fields.iter().find(|(c, _)| *c == 1)
                .map(|(_, v)| v.clone()).unwrap_or_default();
            let h_align = match get_i(72).unwrap_or(0) {
                1 => cad_kernel::TextHAlign::Center,
                2 => cad_kernel::TextHAlign::Right,
                _ => cad_kernel::TextHAlign::Left,
            };
            // Standard 51/41 + AutoRASM XDATA (1070 flags / 1040 width / 1000 font).
            let flags = get_i(1070).unwrap_or(0);
            let font_name = fields.iter().find(|(c, _)| *c == 1000)
                .map(|(_, v)| v.clone()).unwrap_or_default();
            Geom::Text(cad_kernel::Text {
                position: Vec2::new(get_f(10)?, get_f(20)?),
                height:   get_f(40)?,
                angle:    get_f(50).unwrap_or(0.0).to_radians(),
                text,
                h_align,
                v_align:  cad_kernel::TextVAlign::Baseline,
                style:    cad_kernel::TextStyleTable::STANDARD,
                oblique:       get_f(51).unwrap_or(0.0).to_radians(),
                width_factor:  get_f(41).unwrap_or(1.0),
                bold:          flags & 1 != 0,
                outline_only:  flags & 2 != 0,
                outline_width: get_f(1040).unwrap_or(0.0),
                underline:     flags & 4 != 0,
                font_name,
                // A DXF TEXT is a single line — paragraphs export as stacked
                // TEXT records, so imports come back as single-line, no list.
                list_mode:     cad_kernel::TextListKind::None,
                line_spacing:  1.5,
            })
        }
        "SPLINE" => {
            // Round-trip mirror of the writer. Walk fields in order (like
            // LWPOLYLINE): 71 = degree, 10/20 = control points (paired, in order),
            // 41 = weights (in control-point order). Code 40 (knots) is IGNORED —
            // the Spline constructor rebuilds a clamped-uniform knot vector, so a
            // foreign non-uniform spline re-fits to clamped-uniform (v1 interop
            // debt). Defensive: the constructors PANIC on degenerate input.
            let Some(degree) = get_i(71) else { return None; };   // degree missing
            let degree = degree as usize;
            let mut ctrl: Vec<Vec2> = Vec::new();
            let mut weights: Vec<f64> = Vec::new();
            let mut cur: Option<Vec2> = None;
            for (c, v) in fields {
                match *c {
                    10 => {
                        if let Some(p) = cur.take() { ctrl.push(p); }
                        cur = Some(Vec2 { x: v.parse().unwrap_or(0.0), y: 0.0 });
                    }
                    20 => { if let Some(p) = cur.as_mut() { p.y = v.parse().unwrap_or(0.0); } }
                    41 => weights.push(v.parse().unwrap_or(1.0)),
                    _  => {}   // 40 (knots) and everything else ignored
                }
            }
            if let Some(p) = cur.take() { ctrl.push(p); }
            // Guard the panicking constructors: need ctrl.len() > degree (and
            // non-empty). A negative/huge degree fails this too.
            if ctrl.is_empty() || ctrl.len() <= degree { return None; }
            let spline = if weights.len() == ctrl.len() {
                cad_kernel::Spline::new(degree, ctrl, weights)          // rational
            } else {
                cad_kernel::Spline::new_bspline(degree, ctrl)           // non-rational
            };
            Geom::Spline(spline)
        }
        "LWPOLYLINE" => {
            let count = get_i(90).unwrap_or(0) as usize;
            let flags = get_i(70).unwrap_or(0);
            let closed = (flags & 0x01) != 0;
            // For LWPOLYLINE, vertex coords are interleaved 10/20 group codes
            // (and 42 for bulge per vertex). We walk fields in order and pair them.
            let mut vertices: Vec<PolyVertex> = Vec::with_capacity(count);
            let mut vwidths: Vec<(f64, f64)> = Vec::with_capacity(count);
            let mut cur: Option<Vec2> = None;
            let mut cur_bulge = 0.0_f64;
            let mut cur_sw = 0.0_f64;   // 40 = start width of segment at this vertex
            let mut cur_ew = 0.0_f64;   // 41 = end width
            let mut const_w = 0.0_f64;  // 43 = constant width for the whole pline
            for (c, v) in fields {
                match *c {
                    10 => {
                        if let Some(p) = cur.take() {
                            vertices.push(PolyVertex { pos: p, bulge: cur_bulge });
                            vwidths.push((cur_sw, cur_ew));
                            cur_bulge = 0.0; cur_sw = 0.0; cur_ew = 0.0;
                        }
                        cur = Some(Vec2 { x: v.parse().unwrap_or(0.0), y: 0.0 });
                    }
                    20 => {
                        if let Some(p) = cur.as_mut() {
                            p.y = v.parse().unwrap_or(0.0);
                        }
                    }
                    40 => cur_sw = v.parse().unwrap_or(0.0),
                    41 => cur_ew = v.parse().unwrap_or(0.0),
                    42 => cur_bulge = v.parse().unwrap_or(0.0),
                    43 => const_w = v.parse().unwrap_or(0.0),
                    _ => {}
                }
            }
            if let Some(p) = cur.take() {
                vertices.push(PolyVertex { pos: p, bulge: cur_bulge });
                vwidths.push((cur_sw, cur_ew));
            }
            if vertices.is_empty() { return None; }
            // Map to per-SEGMENT widths (n-1 open, n closed). Prefer per-vertex
            // 40/41; fall back to constant width 43; empty when all zero.
            let seg_count = if closed { vertices.len() } else { vertices.len().saturating_sub(1) };
            vwidths.truncate(seg_count);
            let widths = if vwidths.iter().any(|&(a, b)| a.abs() > 1e-12 || b.abs() > 1e-12) {
                vwidths
            } else if const_w.abs() > 1e-12 {
                vec![(const_w, const_w); seg_count]
            } else {
                Vec::new()
            };
            Geom::Polyline(Polyline { vertices, closed, widths })
        }
        "INSERT" => {
            // Block reference: 2 = block name, 10/20 = insertion point,
            // 41/42 = x/y scale, 50 = rotation (degrees). MINSERT arrays
            // (70/71) ignored. A negative axis scale = a MIRROR — encode it as
            // a positive magnitude + mirror_x + a rotation adjustment so the
            // |sx|==|sy| (similarity) case (the common furniture mirror) is
            // exact. Non-uniform |sx|≠|sy| isn't modelled (uses |41|).
            let bname = fields.iter().find(|(c, _)| *c == 2).map(|(_, v)| v.clone())?;
            let block = doc.blocks.find(&bname)?;   // unknown/skipped block → drop
            let sx = get_f(41).unwrap_or(1.0);
            let sy = get_f(42).unwrap_or(1.0);
            // Factor signs out into mirror_x + a π rotation; the per-axis
            // MAGNITUDES go to scale / scale_y (non-uniform → ellipses).
            let mirror_x = (sx < 0.0) != (sy < 0.0);
            let extra = if sy < 0.0 { std::f64::consts::PI } else { 0.0 };
            Geom::BlockRef(BlockRef {
                block,
                insert:   Vec2::new(get_f(10)?, get_f(20)?),
                scale:    sx.abs().max(1e-9),
                scale_y:  sy.abs().max(1e-9),
                rotation: get_f(50).unwrap_or(0.0).to_radians() + extra,
                mirror_x,
                param_values: [0.0; cad_kernel::MAX_BLOCK_PARAMS],
            })
        }
        _ => return None,   // unknown entity type — silently skip
    };

    // Build the DObject with the proper style.
    let mut style = cad_kernel::Style::default();
    if let Some(c) = color { style.color = c; }
    if !layer_name.is_empty() {
        if let Some(lid) = doc.layers.find(&layer_name) {
            style.layer = lid;
        }
        // If the layer wasn't seen in TABLES we'd have to create it here.
        // For now we silently fall back to layer "0" — TODO when needed.
    }
    if let Some(lt) = linetype_name {
        if let Some(ltid) = doc.linetypes.find(&lt) {
            style.linetype = ltid;
        }
    }
    style.visible = visible;

    Some(DObject::with_style(geom, style))
}

// ============================================================================
//   WRITER
// ============================================================================

/// Serialize a `Document` to AC1015 (AutoCAD 2000) DXF. Emits the structure
/// AutoCAD's DXFIN needs to OPEN the file: a HEADER with `$ACADVER`/`$HANDSEED`,
/// the required symbol TABLES (VPORT / LTYPE / LAYER / STYLE / VIEW / UCS /
/// APPID / DIMSTYLE / BLOCK_RECORD), the mandatory `*Model_Space`/`*Paper_Space`
/// BLOCK defs plus one per real block, then ENTITIES — every record / block /
/// entity carrying a synthesized hex handle (`5`), an owner back-pointer (`330`)
/// and `100` subclass markers.
///
/// Handles are synthesized at WRITE TIME (a monotonic counter) and NOT persisted
/// on the `Document` — our own `read_dxf` ignores handles / `100` markers / the
/// extra tables, so the DXF still round-trips through the reader unchanged.
///
/// Scope = openability. Real `HATCH` / `DIMENSION` fidelity is out of scope
/// (D2/D3) — those arms are unchanged. A minimal OBJECTS section (root
/// dictionary + `ACAD_PLOTSTYLENAME` → a `Normal` plot-style placeholder) is
/// emitted so AC1015 LAYER records can carry the mandatory `390` plot-style
/// pointer AutoCAD demands ("Did not receive PlotStyleName").
pub fn write_dxf(doc: &Document) -> String {
    // Build the body (TABLES → BLOCKS → ENTITIES → OBJECTS) FIRST so every handle
    // is allocated before we emit `$HANDSEED = max+1` in the HEADER.
    let mut h = HandleGen::new();
    // The plot-style placeholder is referenced by every LAYER (`390`) in TABLES
    // yet defined in OBJECTS (written last), so its handle set is reserved up
    // front. Reserving them first just makes them the lowest handles — order in
    // the file doesn't matter, only uniqueness + coherent back-pointers.
    let obj = ObjectHandles::alloc(&mut h);
    let mut body = String::with_capacity(64 * 1024);
    let brt = write_tables(&mut body, doc, &mut h, &obj);
    write_blocks(&mut body, doc, &mut h, &brt);   // MUST precede ENTITIES —
                                                  // read_dxf dispatches sections
                                                  // in file order; an INSERT
                                                  // resolves its block by name.
    write_entities(&mut body, doc, &mut h, &brt);
    write_objects(&mut body, &obj);               // after ENTITIES (standard order)

    let mut s = String::with_capacity(body.len() + 512);
    write_header(&mut s, &h, doc);
    s.push_str(&body);
    s.push_str("0\nEOF\n");
    s
}

fn pair(s: &mut String, code: i32, value: &str) {
    s.push_str(&format!("{}\n{}\n", code, value));
}
fn pair_f(s: &mut String, code: i32, v: f64) {
    s.push_str(&format!("{}\n{}\n", code, v));
}
fn pair_i(s: &mut String, code: i32, v: i32) {
    s.push_str(&format!("{}\n{}\n", code, v));
}

/// Write-time DXF handle allocator. Every table record, BLOCK and entity needs
/// a unique hex handle (group `5`), and `$HANDSEED` must exceed them all.
/// Synthesized here and never persisted (the reader ignores handles), so they
/// need not be stable across round-trips.
struct HandleGen { next: u64 }
impl HandleGen {
    fn new() -> Self { HandleGen { next: 0x100 } }
    /// Next unique handle — uppercase hex, no `0x`.
    fn alloc(&mut self) -> String { let n = self.next; self.next += 1; format!("{:X}", n) }
    /// `$HANDSEED` value — one past the highest handle handed out so far.
    fn seed(&self) -> String { format!("{:X}", self.next) }
}

/// BLOCK_RECORD handles, so entity / BLOCK ownership (`330`) is coherent within
/// the file: model-space entities are owned by `*Model_Space`, a block's own
/// entities by that block's record.
struct BlockRecords {
    model_space: String,
    paper_space: String,
    real:        Vec<(String, String)>,   // (block name, BLOCK_RECORD handle)
}
impl BlockRecords {
    /// Owning BLOCK_RECORD handle for a block name (falls back to model space).
    fn owner_for(&self, name: &str) -> &str {
        self.real.iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, hh)| hh.as_str())
            .unwrap_or(&self.model_space)
    }
}

/// Handles for the minimal OBJECTS graph AC1015 needs so LAYER records can
/// reference a plot style (`390`): the root named-object dictionary, the empty
/// `ACAD_GROUP` dictionary, the `ACAD_PLOTSTYLENAME` dictionary, and the single
/// `Normal` plot-style placeholder every layer points at.
struct ObjectHandles {
    root:        String,
    group:       String,
    psns:        String,
    placeholder: String,
}
impl ObjectHandles {
    fn alloc(h: &mut HandleGen) -> Self {
        ObjectHandles {
            root:        h.alloc(),
            group:       h.alloc(),
            psns:        h.alloc(),
            placeholder: h.alloc(),
        }
    }
}

/// OBJECTS section: the root named-object dictionary, an empty `ACAD_GROUP`, and
/// the `ACAD_PLOTSTYLENAME` dictionary whose default + `Normal` entry point at a
/// single `ACDBPLACEHOLDER`. LAYER records reference this placeholder via `390`.
/// (The reader skips the whole section via `skip_to_endsec`.)
fn write_objects(s: &mut String, o: &ObjectHandles) {
    pair(s, 0, "SECTION");
    pair(s, 2, "OBJECTS");

    // Root (named object) dictionary.
    pair(s, 0, "DICTIONARY");
    pair(s, 5, &o.root);
    pair(s, 330, "0");
    pair(s, 100, "AcDbDictionary");
    pair_i(s, 281, 1);
    pair(s, 3, "ACAD_GROUP");         pair(s, 350, &o.group);
    pair(s, 3, "ACAD_PLOTSTYLENAME"); pair(s, 350, &o.psns);

    // ACAD_GROUP — empty dictionary.
    pair(s, 0, "DICTIONARY");
    pair(s, 5, &o.group);
    pair(s, 330, &o.root);
    pair(s, 100, "AcDbDictionary");
    pair_i(s, 281, 1);

    // ACAD_PLOTSTYLENAME — dictionary WITH DEFAULT → the Normal placeholder.
    pair(s, 0, "ACDBDICTIONARYWITHDEFAULT");
    pair(s, 5, &o.psns);
    pair(s, 330, &o.root);
    pair(s, 100, "AcDbDictionary");
    pair_i(s, 281, 1);
    pair(s, 3, "Normal"); pair(s, 350, &o.placeholder);
    pair(s, 100, "AcDbDictionaryWithDefault");
    pair(s, 340, &o.placeholder);

    // The single Normal plot-style placeholder.
    pair(s, 0, "ACDBPLACEHOLDER");
    pair(s, 5, &o.placeholder);
    pair(s, 330, &o.psns);

    pair(s, 0, "ENDSEC");
}

fn write_header(s: &mut String, h: &HandleGen, doc: &Document) {
    pair(s, 0, "SECTION");
    pair(s, 2, "HEADER");
    pair(s, 9, "$ACADVER");     pair(s, 1, "AC1015");   // AutoCAD 2000 ASCII level
    pair(s, 9, "$HANDSEED");    pair(s, 5, &h.seed());  // > every handle in the file
    // $INSUNITS — the drawing's own scale, so an exported plan carries its unit
    // instead of the importer guessing. An ASSUMED unit is written as 0
    // (unitless), which is exactly what omitting the variable always meant: we
    // never assert a unit nobody chose.
    let insunits = if doc.units.source == cad_kernel::UnitSource::Assumed {
        0
    } else {
        metres_to_insunits(doc.units.metres_per_unit)
    };
    pair(s, 9, "$INSUNITS");    pair_i(s, 70, insunits);
    pair(s, 9, "$DWGCODEPAGE"); pair(s, 3, "ANSI_1252");
    pair(s, 9, "$PSTYLEMODE");  pair_i(s, 290, 1);      // color-dependent plot styles
    pair(s, 0, "ENDSEC");
}

/// Open a symbol TABLE (`0 TABLE … 100 AcDbSymbolTable / 70 count`). Returns the
/// table's own handle; its records point back to it via `330`.
fn begin_table(s: &mut String, h: &mut HandleGen, name: &str, count: i32) -> String {
    let th = h.alloc();
    pair(s, 0, "TABLE");
    pair(s, 2, name);
    pair(s, 5, &th);
    pair(s, 330, "0");                       // owned by the implicit root
    pair(s, 100, "AcDbSymbolTable");
    pair_i(s, 70, count);
    th
}

/// Open a table RECORD with handle + owner + subclass markers. `handle_code` is
/// `5` for every table EXCEPT DIMSTYLE (historically `105`). Returns the record
/// handle. The caller emits the record's `2 name` / `70 flags` / type fields.
fn begin_record(s: &mut String, h: &mut HandleGen, kind: &str, owner: &str,
                subclass: &str, handle_code: i32) -> String {
    let rh = h.alloc();
    pair(s, 0, kind);
    pair(s, handle_code, &rh);
    pair(s, 330, owner);
    pair(s, 100, "AcDbSymbolTableRecord");
    pair(s, 100, subclass);
    rh
}

/// The real (TrueType) font a text should render with in DXF: the entity's own
/// `font_name`, else its style's font. `None` for the egui built-ins
/// ("standard"/"monospace"/empty) → those fall back to the STANDARD style.
fn effective_text_font(t: &cad_kernel::Text, doc: &Document) -> Option<String> {
    let f = if !t.font_name.is_empty() {
        t.font_name.clone()
    } else {
        doc.text_styles.get(t.style).map(|s| s.font_name.clone()).unwrap_or_default()
    };
    let fl = f.to_lowercase();
    if f.is_empty() || fl == "standard" || fl == "monospace" {
        None
    } else {
        Some(f)
    }
}

fn write_tables(s: &mut String, doc: &Document, h: &mut HandleGen, obj: &ObjectHandles) -> BlockRecords {
    pair(s, 0, "SECTION");
    pair(s, 2, "TABLES");

    // ---- VPORT (AutoCAD needs the *Active viewport) ----
    let vt = begin_table(s, h, "VPORT", 1);
    begin_record(s, h, "VPORT", &vt, "AcDbViewportTableRecord", 5);
    pair(s, 2, "*Active"); pair_i(s, 70, 0);
    pair_f(s, 10, 0.0); pair_f(s, 20, 0.0);       // lower-left corner
    pair_f(s, 11, 1.0); pair_f(s, 21, 1.0);       // upper-right corner
    pair_f(s, 12, 0.0); pair_f(s, 22, 0.0);       // view center
    pair_f(s, 13, 0.0); pair_f(s, 23, 0.0);       // snap base
    pair_f(s, 14, 10.0); pair_f(s, 24, 10.0);     // snap spacing
    pair_f(s, 15, 10.0); pair_f(s, 25, 10.0);     // grid spacing
    pair_f(s, 16, 0.0); pair_f(s, 26, 0.0); pair_f(s, 36, 1.0);   // view direction
    pair_f(s, 17, 0.0); pair_f(s, 27, 0.0); pair_f(s, 37, 0.0);   // view target
    pair_f(s, 40, 297.0); pair_f(s, 41, 1.5); pair_f(s, 42, 50.0);
    pair_f(s, 43, 0.0); pair_f(s, 44, 0.0);
    pair_f(s, 50, 0.0); pair_f(s, 51, 0.0);
    pair_i(s, 71, 0); pair_i(s, 72, 100); pair_i(s, 73, 1); pair_i(s, 74, 3);
    pair_i(s, 75, 0); pair_i(s, 76, 1); pair_i(s, 77, 0); pair_i(s, 78, 0);
    pair(s, 0, "ENDTAB");

    // ---- LTYPE (ByBlock + ByLayer are mandatory; then our named linetypes) ----
    let lt_tbl = begin_table(s, h, "LTYPE", 2 + doc.linetypes.len() as i32);
    for special in ["ByBlock", "ByLayer"] {
        begin_record(s, h, "LTYPE", &lt_tbl, "AcDbLinetypeTableRecord", 5);
        pair(s, 2, special); pair_i(s, 70, 0);
        pair(s, 3, ""); pair_i(s, 72, 65); pair_i(s, 73, 0); pair_f(s, 40, 0.0);
    }
    for lt in &doc.linetypes.linetypes {
        begin_record(s, h, "LTYPE", &lt_tbl, "AcDbLinetypeTableRecord", 5);
        pair(s, 2, &lt.name); pair_i(s, 70, 0);
        pair(s, 3, &lt.description); pair_i(s, 72, 65);   // alignment code 'A'
        pair_i(s, 73, lt.pattern.len() as i32);
        let total: f32 = lt.pattern.iter().sum();
        pair_f(s, 40, total as f64);
        for (i, p) in lt.pattern.iter().enumerate() {
            // dash = positive, gap = negative; 74 = simple element (no shape/text).
            let sign = if i % 2 == 0 { 1.0 } else { -1.0 };
            pair_f(s, 49, (*p as f64) * sign);
            pair_i(s, 74, 0);
        }
    }
    pair(s, 0, "ENDTAB");

    // ---- LAYER (AutoCAD REQUIRES the default layer "0") ----
    // This codebase's default layer is NOT named "0" (e.g. "LAYER B"), and a
    // user can rename/remove "0", so synthesize a canonical "0" whenever the
    // document lacks one — else AutoCAD aborts: "Missing Default entry 0 in
    // SymbolTable:LAYER".
    let has_zero = doc.layers.layers.iter().any(|l| l.name == "0");
    let layer_count = doc.layers.len() as i32 + if has_zero { 0 } else { 1 };
    let ly_tbl = begin_table(s, h, "LAYER", layer_count);
    if !has_zero {
        begin_record(s, h, "LAYER", &ly_tbl, "AcDbLayerTableRecord", 5);
        pair(s, 2, "0");                 // white / Continuous / thawed / unlocked
        pair_i(s, 70, 0);
        pair_i(s, 62, 7);
        pair(s, 6, "Continuous");
        pair_i(s, 370, -3);
        pair(s, 390, &obj.placeholder);
    }
    for layer in &doc.layers.layers {
        begin_record(s, h, "LAYER", &ly_tbl, "AcDbLayerTableRecord", 5);
        pair(s, 2, &layer.name);
        // Flags: bit 0 = frozen, bit 2 = locked.
        let mut flags = 0_i32;
        if layer.frozen { flags |= 0x01; }
        if layer.locked { flags |= 0x04; }
        pair_i(s, 70, flags);
        // Color: ACI index (negative = layer off). TrueColor → 7 fallback.
        let aci = match layer.color { Color::Aci(i) => i as i32, _ => 7 };
        let aci_signed = if layer.visible { aci } else { -aci.abs().max(1) };
        pair_i(s, 62, aci_signed);
        let lt_name = doc.linetypes.get(layer.linetype)
            .map(|l| l.name.clone()).unwrap_or_else(|| "Continuous".into());
        pair(s, 6, &lt_name);
        pair_i(s, 370, -3);           // lineweight = default
        // 390 = hard-pointer to this layer's plot-style name object. AutoCAD's
        // AC1015 LAYER reader REQUIRES it ("Did not receive PlotStyleName") — it
        // points at the single Normal placeholder in the OBJECTS section.
        pair(s, 390, &obj.placeholder);
    }
    pair(s, 0, "ENDTAB");

    // ---- STYLE table: STANDARD + one record per unique TEXT font, so AutoCAD
    //      renders the chosen TrueType family (font in DXF comes from the TEXT's
    //      style, code 7 → STYLE → typeface). ----
    let mut fonts: Vec<String> = Vec::new();
    for d in &doc.dobjects {
        if let Geom::Text(t) = &d.geom {
            if let Some(f) = effective_text_font(t, doc) {
                if !fonts.iter().any(|x| x.eq_ignore_ascii_case(&f)) {
                    fonts.push(f);
                }
            }
        }
    }
    let st_tbl = begin_table(s, h, "STYLE", (1 + fonts.len()) as i32);
    begin_record(s, h, "STYLE", &st_tbl, "AcDbTextStyleTableRecord", 5);
    pair(s, 2, "STANDARD"); pair_i(s, 70, 0);
    pair_f(s, 40, 0.0); pair_f(s, 41, 1.0); pair_f(s, 50, 0.0);
    pair_i(s, 71, 0); pair_f(s, 42, 2.5);
    pair(s, 3, "txt"); pair(s, 4, "");
    for f in &fonts {
        begin_record(s, h, "STYLE", &st_tbl, "AcDbTextStyleTableRecord", 5);
        pair(s, 2, f); pair_i(s, 70, 0);
        pair_f(s, 40, 0.0); pair_f(s, 41, 1.0); pair_f(s, 50, 0.0);
        pair_i(s, 71, 0); pair_f(s, 42, 2.5);
        // TrueType: empty SHX file (3/4) + the typeface via the ACAD XDATA.
        pair(s, 3, ""); pair(s, 4, "");
        pair(s, 1001, "ACAD");
        pair(s, 1000, f);
        pair_i(s, 1071, 34);
    }
    pair(s, 0, "ENDTAB");

    // ---- VIEW / UCS (empty, but the tables must be present) ----
    begin_table(s, h, "VIEW", 0); pair(s, 0, "ENDTAB");
    begin_table(s, h, "UCS",  0); pair(s, 0, "ENDTAB");

    // ---- APPID (ACAD + our XDATA app for per-entity text specs) ----
    let ap_tbl = begin_table(s, h, "APPID", 2);
    begin_record(s, h, "APPID", &ap_tbl, "AcDbRegAppTableRecord", 5);
    pair(s, 2, "ACAD"); pair_i(s, 70, 0);
    begin_record(s, h, "APPID", &ap_tbl, "AcDbRegAppTableRecord", 5);
    pair(s, 2, "AutoRASM"); pair_i(s, 70, 0);
    pair(s, 0, "ENDTAB");

    // ---- DIMSTYLE (STANDARD stub — record handle is code 105, not 5) ----
    let dt_tbl = begin_table(s, h, "DIMSTYLE", 1);
    pair(s, 100, "AcDbDimStyleTable"); pair_i(s, 71, 0);   // R2000 DIMSTYLE quirk
    begin_record(s, h, "DIMSTYLE", &dt_tbl, "AcDbDimStyleTableRecord", 105);
    pair(s, 2, "STANDARD"); pair_i(s, 70, 0);
    pair(s, 0, "ENDTAB");

    // ---- BLOCK_RECORD (*Model_Space, *Paper_Space, + one per real block) ----
    let real_names: Vec<String> = doc.blocks.blocks.iter()
        .map(|b| b.name.clone())
        .filter(|n| is_real_block(n))
        .collect();
    let br_tbl = begin_table(s, h, "BLOCK_RECORD", 2 + real_names.len() as i32);
    let model_space = begin_record(s, h, "BLOCK_RECORD", &br_tbl, "AcDbBlockTableRecord", 5);
    pair(s, 2, "*Model_Space"); pair_i(s, 70, 0);
    let paper_space = begin_record(s, h, "BLOCK_RECORD", &br_tbl, "AcDbBlockTableRecord", 5);
    pair(s, 2, "*Paper_Space"); pair_i(s, 70, 0);
    let mut real = Vec::with_capacity(real_names.len());
    for name in &real_names {
        let rh = begin_record(s, h, "BLOCK_RECORD", &br_tbl, "AcDbBlockTableRecord", 5);
        pair(s, 2, name); pair_i(s, 70, 0);
        real.push((name.clone(), rh));
    }
    pair(s, 0, "ENDTAB");

    pair(s, 0, "ENDSEC");

    BlockRecords { model_space, paper_space, real }
}

/// BLOCKS section: one `BLOCK…ENDBLK` per definition, so `read_blocks` can
/// rebuild `doc.blocks` and INSERTs in ENTITIES resolve by name. Each block's
/// contained dobjects go through `write_entity` (a nested `BlockRef` therefore
/// emits a nested INSERT recursively). Gated by `is_real_block` — the SAME
/// predicate the reader uses to drop pseudo-blocks — so we never emit a block
/// the reader would silently discard (write/read symmetry).
fn write_blocks(s: &mut String, doc: &Document, h: &mut HandleGen, brt: &BlockRecords) {
    pair(s, 0, "SECTION");
    pair(s, 2, "BLOCKS");

    // Mandatory layout blocks (empty — their entities live in ENTITIES).
    write_block_shell(s, h, "*Model_Space", Vec2::new(0.0, 0.0), &brt.model_space);
    write_block_shell(s, h, "*Paper_Space", Vec2::new(0.0, 0.0), &brt.paper_space);

    for blk in &doc.blocks.blocks {
        if !is_real_block(&blk.name) { continue; }
        let owner = brt.owner_for(&blk.name);
        write_block_begin(s, h, &blk.name, blk.base, owner);
        for cd in &blk.dobjects {
            write_entity(s, cd, doc, h, owner);   // owned by THIS block's record
        }
        write_block_end(s, h, owner);
    }
    pair(s, 0, "ENDSEC");
}

/// Empty `BLOCK…ENDBLK` shell (used for the *Model_Space / *Paper_Space blocks).
fn write_block_shell(s: &mut String, h: &mut HandleGen, name: &str, base: Vec2, owner: &str) {
    write_block_begin(s, h, name, base, owner);
    write_block_end(s, h, owner);
}

fn write_block_begin(s: &mut String, h: &mut HandleGen, name: &str, base: Vec2, owner: &str) {
    pair(s, 0, "BLOCK");
    pair(s, 5, &h.alloc());
    pair(s, 330, owner);
    pair(s, 100, "AcDbEntity");
    pair(s, 8, "0");
    pair(s, 100, "AcDbBlockBegin");
    pair(s, 2, name);
    pair_i(s, 70, 0);                 // block-type flags: 0 = plain (non-anon/xref)
    pair_f(s, 10, base.x); pair_f(s, 20, base.y); pair_f(s, 30, 0.0);
    pair(s, 3, name);
    pair(s, 1, "");                   // xref path (none)
}

fn write_block_end(s: &mut String, h: &mut HandleGen, owner: &str) {
    pair(s, 0, "ENDBLK");
    pair(s, 5, &h.alloc());
    pair(s, 330, owner);
    pair(s, 100, "AcDbEntity");
    pair(s, 8, "0");
    pair(s, 100, "AcDbBlockEnd");
}

fn write_entities(s: &mut String, doc: &Document, h: &mut HandleGen, brt: &BlockRecords) {
    pair(s, 0, "SECTION");
    pair(s, 2, "ENTITIES");

    for d in &doc.dobjects {
        write_entity(s, d, doc, h, &brt.model_space);   // owned by *Model_Space
    }

    pair(s, 0, "ENDSEC");
}

fn write_entity(s: &mut String, d: &DObject, doc: &Document, h: &mut HandleGen, owner: &str) {
    let layer_name = doc.layers.get(d.style.layer)
        .map(|l| l.name.clone()).unwrap_or_else(|| "0".into());
    let linetype_name = doc.linetypes.get(d.style.linetype)
        .map(|l| l.name.clone()).unwrap_or_else(|| "Continuous".into());
    // Entity preamble: 0/type, 5/handle, 330/owner, 100 AcDbEntity, then the
    // common entity fields (layer / linetype / color / visibility). Each arm
    // below emits its own `100 AcDb<Subclass>` marker + geometry after this.
    let common = |s: &mut String, h: &mut HandleGen, kind: &str| {
        pair(s, 0, kind);
        pair(s, 5, &h.alloc());
        pair(s, 330, owner);
        pair(s, 100, "AcDbEntity");
        pair(s, 8, &layer_name);
        pair(s, 6, &linetype_name);
        if let Color::Aci(i) = d.style.color {
            pair_i(s, 62, i as i32);
        } else if let Color::ByBlock = d.style.color {
            pair_i(s, 62, 0);
        } else {
            // ByLayer (default) and TrueColor both go as 256 (ByLayer) for
            // now — TrueColor would need group code 420 (handled in a follow-up).
            pair_i(s, 62, 256);
        }
        if !d.style.visible { pair_i(s, 60, 1); }
    };

    match &d.geom {
        Geom::Line(l) => {
            common(s, h, "LINE");
            pair(s, 100, "AcDbLine");
            pair_f(s, 10, l.a.x); pair_f(s, 20, l.a.y); pair_f(s, 30, 0.0);
            pair_f(s, 11, l.b.x); pair_f(s, 21, l.b.y); pair_f(s, 31, 0.0);
        }
        Geom::Circle(c) => {
            common(s, h, "CIRCLE");
            pair(s, 100, "AcDbCircle");
            pair_f(s, 10, c.center.x); pair_f(s, 20, c.center.y); pair_f(s, 30, 0.0);
            pair_f(s, 40, c.radius);
        }
        Geom::Arc(a) => {
            common(s, h, "ARC");
            // R2000 ARC = AcDbCircle (center+radius) THEN AcDbArc (angles).
            pair(s, 100, "AcDbCircle");
            pair_f(s, 10, a.center.x); pair_f(s, 20, a.center.y); pair_f(s, 30, 0.0);
            pair_f(s, 40, a.radius);
            pair(s, 100, "AcDbArc");
            pair_f(s, 50, a.start_angle.to_degrees());
            pair_f(s, 51, (a.start_angle + a.sweep_angle).to_degrees());
        }
        Geom::Ellipse(el) => {
            common(s, h, "ELLIPSE");
            pair(s, 100, "AcDbEllipse");
            pair_f(s, 10, el.center.x); pair_f(s, 20, el.center.y); pair_f(s, 30, 0.0);
            pair_f(s, 11, el.major.x);  pair_f(s, 21, el.major.y);  pair_f(s, 31, 0.0);
            pair_f(s, 40, el.ratio);
            pair_f(s, 41, 0.0);
            pair_f(s, 42, std::f64::consts::TAU);
        }
        Geom::EllipseArc(ea) => {
            common(s, h, "ELLIPSE");
            pair(s, 100, "AcDbEllipse");
            pair_f(s, 10, ea.ellipse.center.x); pair_f(s, 20, ea.ellipse.center.y); pair_f(s, 30, 0.0);
            pair_f(s, 11, ea.ellipse.major.x);  pair_f(s, 21, ea.ellipse.major.y);  pair_f(s, 31, 0.0);
            pair_f(s, 40, ea.ellipse.ratio);
            pair_f(s, 41, ea.start_param);
            pair_f(s, 42, ea.start_param + ea.sweep_param);
        }
        Geom::Point(pt) => {
            common(s, h, "POINT");
            pair(s, 100, "AcDbPoint");
            pair_f(s, 10, pt.location.x); pair_f(s, 20, pt.location.y); pair_f(s, 30, 0.0);
        }
        Geom::Polyline(p) => {
            common(s, h, "LWPOLYLINE");
            pair(s, 100, "AcDbPolyline");
            pair_i(s, 90, p.vertices.len() as i32);
            pair_i(s, 70, if p.closed { 1 } else { 0 });
            for (i, v) in p.vertices.iter().enumerate() {
                pair_f(s, 10, v.pos.x);
                pair_f(s, 20, v.pos.y);
                // Per-vertex start/end width (DXF 40/41) = the width of the
                // segment beginning at this vertex. Only emit when non-zero.
                if let Some(&(sw, ew)) = p.widths.get(i) {
                    if sw.abs() > 1e-12 || ew.abs() > 1e-12 {
                        pair_f(s, 40, sw);
                        pair_f(s, 41, ew);
                    }
                }
                if v.bulge.abs() > 1e-12 {
                    pair_f(s, 42, v.bulge);
                }
            }
        }
        // DXF HATCH — SOLID fill v1 (D2). The kernel resolves the hatch's
        // boundary handles into world-space vertex loops (shared with the app
        // renderer, so fill matches on screen and on export); each loop is
        // written as a POLYLINE boundary path. Named/line patterns and a HATCH
        // *reader* are deferred (write-only). An empty resolution → write
        // nothing (as before), so a hatch whose boundaries were deleted just
        // vanishes rather than emitting a degenerate entity.
        Geom::Hatch(hatch) => {
            let loops = cad_kernel::resolve_hatch_loops(hatch, doc);
            // Drop a repeated closing vertex per loop; skip degenerate (<3) loops.
            let loops: Vec<&[cad_kernel::Vec2]> = loops.iter().map(|l| {
                let mut n = l.len();
                if n >= 2 && (l[0] - l[n - 1]).len() < 1e-9 { n -= 1; }
                &l[..n]
            }).filter(|l| l.len() >= 3).collect();
            if !loops.is_empty() {
                common(s, h, "HATCH");
                pair(s, 100, "AcDbHatch");
                pair_f(s, 10, 0.0); pair_f(s, 20, 0.0); pair_f(s, 30, 0.0);  // elevation
                pair_f(s, 210, 0.0); pair_f(s, 220, 0.0); pair_f(s, 230, 1.0); // normal +Z
                pair(s, 2, "SOLID");        // hatch pattern name
                pair_i(s, 70, 1);           // 1 = solid fill
                pair_i(s, 71, 0);           // 0 = non-associative
                pair_i(s, 91, loops.len() as i32);   // number of boundary paths
                for (li, lp) in loops.iter().enumerate() {
                    // path type flag: 2 = polyline; bit 0 (=1) marks external.
                    let ext = if li == 0 { 1 } else { 0 };
                    pair_i(s, 92, 2 | ext);
                    pair_i(s, 72, 0);       // has_bulge = 0 (already tessellated)
                    pair_i(s, 73, 1);       // is_closed = 1
                    pair_i(s, 93, lp.len() as i32);  // number of vertices
                    for v in lp.iter() {
                        pair_f(s, 10, v.x);
                        pair_f(s, 20, v.y);
                    }
                    pair_i(s, 97, 0);       // number of source boundary objects
                }
                pair_i(s, 75, 1);           // hatch style: 1 = outermost
                pair_i(s, 76, 1);           // pattern type: 1 = predefined
                pair_i(s, 98, 0);           // number of seed points
            }
        }
        // DXF SPLINE. Emit degree + control points + weights + a valid
        // clamped-uniform knot vector. The reader IGNORES the 40 knots and
        // rebuilds them (clamped-uniform), so foreign NON-uniform splines re-fit
        // to clamped-uniform on import — documented v1 interop debt. 70 flags:
        // 8 = planar, | 4 = rational (any weight ≠ 1).
        Geom::Spline(sp) => {
            common(s, h, "SPLINE");
            pair(s, 100, "AcDbSpline");
            let n = sp.control_points.len();
            let deg = sp.degree;
            let rational = sp.weights.len() == n
                && sp.weights.iter().any(|w| (w - 1.0).abs() > 1e-12);
            pair_i(s, 70, 8 | if rational { 4 } else { 0 });
            pair_i(s, 71, deg as i32);
            let knot_count = n + deg + 1;
            pair_i(s, 72, knot_count as i32);   // number of knots
            pair_i(s, 73, n as i32);            // number of control points
            pair_i(s, 74, 0);                   // number of fit points
            // Clamped-uniform knot vector normalized to [0,1]: deg+1 leading 0s,
            // deg+1 trailing 1s, interior evenly spaced.
            let interior = knot_count.saturating_sub(2 * (deg + 1)); // = n - deg - 1
            for k in 0..knot_count {
                let v = if k < deg + 1 {
                    0.0
                } else if k >= knot_count - (deg + 1) {
                    1.0
                } else {
                    (k - deg) as f64 / (interior as f64 + 1.0)
                };
                pair_f(s, 40, v);
            }
            // Weights (rational only) — one 41 per control point, in order.
            if rational {
                for w in &sp.weights { pair_f(s, 41, *w); }
            }
            // Control points, in order.
            for p in &sp.control_points {
                pair_f(s, 10, p.x);
                pair_f(s, 20, p.y);
                pair_f(s, 30, 0.0);
            }
        }
        // Wall — DXF has no native wall entity. Export the two side
        // lines as LINE entities so the geometry round-trips
        // visually. The "smart" centerline+thickness link is lost on
        // export (recoverable on re-import only via heuristics).
        Geom::Wall(w) => {
            if let (Some(l), Some(r)) = (w.left_line(), w.right_line()) {
                common(s, h, "LINE");
                pair(s, 100, "AcDbLine");
                pair_f(s, 10, l.a.x); pair_f(s, 20, l.a.y); pair_f(s, 30, 0.0);
                pair_f(s, 11, l.b.x); pair_f(s, 21, l.b.y); pair_f(s, 31, 0.0);
                common(s, h, "LINE");
                pair(s, 100, "AcDbLine");
                pair_f(s, 10, r.a.x); pair_f(s, 20, r.a.y); pair_f(s, 30, 0.0);
                pair_f(s, 11, r.b.x); pair_f(s, 21, r.b.y); pair_f(s, 31, 0.0);
            }
        }
        // DXF TEXT entity. Codes 10/20/30 = insertion point;
        // 40 = height; 1 = text string; 50 = rotation degrees;
        // 72 = HAlign (0/1/2 = Left/Center/Right); 73 not emitted
        // (vertical alignment requires the second alignment point
        // at code 11/21/31 — skip for v1, defaults to Baseline).
        Geom::Text(t) => {
            // DXF TEXT is single-line. A paragraph (`text` with '\n') exports as
            // ONE TEXT per visible line, stacked down by line_spacing×height. The
            // list marker (a render PROPERTY, never stored in `text`) is applied
            // here; numbered lists auto-number. Each record gets its own handle
            // via `common`. Single-line no-list text is byte-identical to before.
            let dy = t.height * if t.line_spacing > 1e-6 { t.line_spacing } else { 1.5 };
            let raw_lines: Vec<&str> = if t.text.is_empty() {
                vec![""]
            } else {
                t.text.split('\n').collect()
            };
            let font_ref = effective_text_font(t, doc);
            let flags = (t.bold as i32) | ((t.outline_only as i32) << 1)
                | ((t.underline as i32) << 2);
            let halign_code = match t.h_align {
                cad_kernel::TextHAlign::Left   => 0,
                cad_kernel::TextHAlign::Center => 1,
                cad_kernel::TextHAlign::Right  => 2,
            };
            let mut num = 1usize;
            let mut idx = 0usize;
            for raw in raw_lines {
                let trimmed = raw.trim_end();
                if trimmed.trim().is_empty() { continue; }
                let line_text = match t.list_mode {
                    cad_kernel::TextListKind::None     => trimmed.to_string(),
                    cad_kernel::TextListKind::Bulleted => format!("• {trimmed}"),
                    cad_kernel::TextListKind::Numbered => {
                        let x = format!("{num}. {trimmed}"); num += 1; x
                    }
                };
                let py = t.position.y - dy * (idx as f64);
                idx += 1;
                common(s, h, "TEXT");
                pair(s, 100, "AcDbText");
                pair_f(s, 10, t.position.x);
                pair_f(s, 20, py);
                pair_f(s, 30, 0.0);
                pair_f(s, 40, t.height);
                pair(s, 1, &line_text);
                if t.angle.abs() > 1e-12 {
                    pair_f(s, 50, t.angle.to_degrees());
                }
                // Standard, interoperable: 51 = oblique (italic), 41 = width.
                if t.oblique.abs() > 1e-12 {
                    pair_f(s, 51, t.oblique.to_degrees());
                }
                if (t.width_factor - 1.0).abs() > 1e-9 {
                    pair_f(s, 41, t.width_factor);
                }
                // Style reference → the font (built-ins use STANDARD).
                if let Some(font) = &font_ref {
                    pair(s, 7, font);
                }
                if halign_code != 0 {
                    pair_i(s, 72, halign_code);
                    pair_f(s, 11, t.position.x);
                    pair_f(s, 21, py);
                    pair_f(s, 31, 0.0);
                }
                // AutoCAD needs a 2nd `AcDbText` marker + code 73 before XDATA.
                pair(s, 100, "AcDbText");
                pair_i(s, 73, 0);
                // AutoRASM XDATA: 1070 flags (bit0 bold, bit1 outline, bit2
                // underline), 1040 outline width, 1000 font override.
                if flags != 0 || t.outline_width > 1e-9 || !t.font_name.is_empty() {
                    pair(s, 1001, "AutoRASM");
                    pair_i(s, 1070, flags);
                    pair_f(s, 1040, t.outline_width);
                    if !t.font_name.is_empty() {
                        pair(s, 1000, &t.font_name);
                    }
                }
            }
        }
        Geom::Dimension(d) => {
            // V1 DXF: dimensions are written as exploded geometry —
            // the kernel's def points become a simple polyline + text
            // so other CAD packages can read the document. Full
            // AutoCAD DIMENSION entity round-trip (with all DIMVARs)
            // ships in a follow-up slice.
            use cad_kernel::DimKind;
            common(s, h, "TEXT");
            pair(s, 100, "AcDbText");
            let pos = match &d.kind {
                DimKind::Linear { dimline_pos, .. } => *dimline_pos,
                DimKind::Radius { leader_end, .. } |
                DimKind::Diameter { leader_end, .. } => *leader_end,
            };
            pair_f(s, 10, pos.x);
            pair_f(s, 20, pos.y);
            pair_f(s, 30, 0.0);
            pair_f(s, 40, 0.18);  // placeholder text height
            let st = doc.dim_styles.get(d.style)
                .unwrap_or(doc.dim_styles.get(0).unwrap());
            pair(s, 1, &d.formatted_text(st));
            // Second AcDbText subclass marker (AutoCAD requires it, same as the
            // Text arm above) so dimension-as-TEXT also opens in AutoCAD.
            pair(s, 100, "AcDbText");
            pair_i(s, 73, 0);
        }
        Geom::BlockRef(br) => {
            // INSERT — the EXACT inverse of read_dxf's INSERT decode. The
            // reader factors negative axis scales into `mirror_x` + a π
            // rotation adjustment (extra = π when sy < 0), keeping scale
            // MAGNITUDES in 41/42, so we reconstruct signed 41/42/50 here:
            //   reader:  mirror_x = (sx<0) != (sy<0);  extra = (sy<0)?π:0;
            //            scale=|sx|; scale_y=|sy|; rotation = rad(50)+extra
            //   writer:  non-mirror → sx=+scale, sy=+scale_y, rot=rotation
            //            mirror     → sx=+scale, sy=-scale_y, rot=rotation−π
            // Read back: mirror case gives sx>0, sy<0 → mirror_x=true,
            //            extra=π, rotation=(rotation−π)+π=rotation. Exact.
            // A dangling block id → skip the entity (the reader would also
            // drop an INSERT whose block name doesn't resolve).
            if let Some(blk) = doc.blocks.get(br.block) {
                common(s, h, "INSERT");
                pair(s, 100, "AcDbBlockReference");
                pair(s, 2, &blk.name);
                pair_f(s, 10, br.insert.x);
                pair_f(s, 20, br.insert.y);
                pair_f(s, 30, 0.0);
                let sx = br.scale;
                let (sy, rot) = if br.mirror_x {
                    (-br.scale_y, br.rotation - std::f64::consts::PI)
                } else {
                    ( br.scale_y, br.rotation)
                };
                // Emit 41/42/50 UNCONDITIONALLY — the reader's defaults
                // (1.0/1.0/0°) only apply when absent, so writing them
                // explicitly guarantees the exact inverse.
                pair_f(s, 41, sx);
                pair_f(s, 42, sy);
                pair_f(s, 50, rot.to_degrees());
            }
        }
        Geom::Viewport(_) => {
            // Viewports are paper-space entities not exported to DXF yet.
        }
    }
}

// ============================================================================
//   TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(doc: &Document) -> Document {
        let text = write_dxf(doc);
        read_dxf(&text).expect("round-trip parse")
    }

    #[test]
    fn empty_doc_round_trip() {
        let doc = Document::default();
        let back = round_trip(&doc);
        // The writer synthesizes the AutoCAD-required default layer "0" when the
        // document lacks one (this codebase's default layer is NOT "0"), so a
        // round-trip gains exactly that layer and then stays stable.
        let had_zero = doc.layers.layers.iter().any(|l| l.name == "0");
        let expected = doc.layers.len() + if had_zero { 0 } else { 1 };
        assert_eq!(back.layers.len(), expected);
        assert!(back.layers.layers.iter().any(|l| l.name == "0"),
            "round-trip must contain the default layer \"0\"");
        assert!(back.dobjects.is_empty());
    }

    #[test]
    fn block_and_insert_are_read() {
        // BLOCKS section defines CHAIR (one line); ENTITIES has an INSERT of it.
        let dxf = "\
0\nSECTION\n2\nBLOCKS\n\
0\nBLOCK\n2\nCHAIR\n10\n0.0\n20\n0.0\n\
0\nLINE\n8\n0\n10\n0.0\n20\n0.0\n11\n4.0\n21\n0.0\n\
0\nENDBLK\n\
0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n\
0\nINSERT\n2\nCHAIR\n8\n0\n10\n10.0\n20\n5.0\n41\n2.0\n50\n90.0\n\
0\nENDSEC\n0\nEOF\n";
        let doc = read_dxf(dxf).expect("parse");
        // The block definition landed in the table with its one line.
        assert_eq!(doc.blocks.blocks.len(), 1);
        let bid = doc.blocks.find("CHAIR").expect("CHAIR block");
        assert_eq!(doc.blocks.blocks[bid as usize].dobjects.len(), 1);
        // The INSERT became a BlockRef with the right transform.
        assert_eq!(doc.dobjects.len(), 1);
        match &doc.dobjects[0].geom {
            Geom::BlockRef(br) => {
                assert_eq!(br.block, bid);
                assert_eq!(br.insert, Vec2::new(10.0, 5.0));
                assert_eq!(br.scale, 2.0);
                assert!((br.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
            }
            other => panic!("expected BlockRef, got {other:?}"),
        }
    }

    #[test]
    fn degenerate_arc_is_dropped_full_circle_arc_kept() {
        // Three ARCs: start==end (degenerate → drop), 0..360 (true full circle
        // → keep as TAU), 0..90 (normal quarter → keep). Regression for the
        // "unwanted circle on block import" bug.
        let dxf = "\
0\nSECTION\n2\nENTITIES\n\
0\nARC\n8\n0\n10\n0.0\n20\n0.0\n40\n1.0\n50\n45.0\n51\n45.0\n\
0\nARC\n8\n0\n10\n5.0\n20\n0.0\n40\n1.0\n50\n0.0\n51\n360.0\n\
0\nARC\n8\n0\n10\n10.0\n20\n0.0\n40\n1.0\n50\n0.0\n51\n90.0\n\
0\nENDSEC\n0\nEOF\n";
        let doc = read_dxf(dxf).expect("parse");
        let arcs: Vec<&Arc> = doc.dobjects.iter()
            .filter_map(|d| if let Geom::Arc(a) = &d.geom { Some(a) } else { None })
            .collect();
        assert_eq!(arcs.len(), 2, "degenerate start==end arc must be dropped");
        assert!(arcs.iter().any(|a| (a.sweep_angle - std::f64::consts::TAU).abs() < 1e-9),
            "0..360 arc kept as a full circle");
        assert!(arcs.iter().any(|a| (a.sweep_angle - std::f64::consts::FRAC_PI_2).abs() < 1e-9),
            "0..90 arc kept as a quarter");
    }

    #[test]
    fn special_blocks_are_skipped() {
        // *Model_Space etc. must NOT be imported as blocks (would duplicate).
        let dxf = "\
0\nSECTION\n2\nBLOCKS\n\
0\nBLOCK\n2\n*Model_Space\n10\n0.0\n20\n0.0\n0\nENDBLK\n\
0\nENDSEC\n0\nEOF\n";
        let doc = read_dxf(dxf).expect("parse");
        assert_eq!(doc.blocks.blocks.len(), 0);
    }

    #[test]
    fn anonymous_blocks_are_kept_and_nested_insert_resolves() {
        // *U1 is an anonymous block holding real geometry; FRAME nests an
        // INSERT of it. Both must import and the nested ref must resolve.
        let dxf = "\
0\nSECTION\n2\nBLOCKS\n\
0\nBLOCK\n2\n*U1\n10\n0.0\n20\n0.0\n\
0\nLINE\n8\n0\n10\n0.0\n20\n0.0\n11\n1.0\n21\n0.0\n0\nENDBLK\n\
0\nBLOCK\n2\nFRAME\n10\n0.0\n20\n0.0\n\
0\nINSERT\n2\n*U1\n10\n5.0\n20\n0.0\n0\nENDBLK\n\
0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n0\nINSERT\n2\nFRAME\n10\n0.0\n20\n0.0\n0\nENDSEC\n0\nEOF\n";
        let doc = read_dxf(dxf).expect("parse");
        // both *U1 and FRAME imported
        assert_eq!(doc.blocks.blocks.len(), 2);
        let frame = doc.blocks.find("FRAME").expect("FRAME");
        // FRAME's single contained entity is a BlockRef resolving to *U1
        let inner = &doc.blocks.blocks[frame as usize].dobjects;
        assert_eq!(inner.len(), 1);
        match &inner[0].geom {
            Geom::BlockRef(br) => assert_eq!(br.block, doc.blocks.find("*U1").unwrap()),
            other => panic!("expected nested BlockRef, got {other:?}"),
        }
    }

    #[test]
    fn forward_referenced_nested_block_resolves() {
        // Block A (defined FIRST) inserts B, which is defined AFTER it.
        // Two-pass reading must still resolve A's nested insert to B.
        let dxf = "\
0\nSECTION\n2\nBLOCKS\n\
0\nBLOCK\n2\nA\n10\n0.0\n20\n0.0\n\
0\nINSERT\n2\nB\n10\n0.0\n20\n0.0\n0\nENDBLK\n\
0\nBLOCK\n2\nB\n10\n0.0\n20\n0.0\n\
0\nLINE\n8\n0\n10\n0.0\n20\n0.0\n11\n1.0\n21\n0.0\n0\nENDBLK\n\
0\nENDSEC\n0\nEOF\n";
        let doc = read_dxf(dxf).expect("parse");
        let a = doc.blocks.find("A").expect("A");
        let inner = &doc.blocks.blocks[a as usize].dobjects;
        assert_eq!(inner.len(), 1, "A's forward INSERT of B should resolve");
        match &inner[0].geom {
            Geom::BlockRef(br) => assert_eq!(br.block, doc.blocks.find("B").unwrap()),
            other => panic!("expected BlockRef to B, got {other:?}"),
        }
    }

    // ---- BLOCK / INSERT write→read round-trip (the writer is the inverse of
    //      the reader's INSERT decode; these pin the mirror/rotation math) ----

    /// A CHAIR block (one line (0,0)→(4,0), base at origin) plus its id.
    fn doc_with_chair() -> (Document, u32) {
        let mut doc = Document::default();
        let line = DObject::new(Geom::Line(Line {
            a: Vec2::new(0.0, 0.0), b: Vec2::new(4.0, 0.0),
        }));
        let bid = doc.blocks.add(Block {
            name: "CHAIR".into(),
            base: Vec2::new(0.0, 0.0),
            dobjects: vec![line],
            smart: false,
            params: Vec::new(),
            cut_edges: Vec::new(),
        });
        (doc, bid)
    }

    fn only_blockref(doc: &Document) -> &BlockRef {
        match &doc.dobjects[0].geom {
            Geom::BlockRef(br) => br,
            other => panic!("expected BlockRef, got {other:?}"),
        }
    }

    #[test]
    fn block_insert_round_trip_preserves_ref() {
        // A plain (non-mirrored) instance: rotation 30°, uniform scale 2.0.
        let (mut doc, bid) = doc_with_chair();
        let rot = 30.0_f64.to_radians();
        doc.push(DObject::new(Geom::BlockRef(BlockRef {
            block: bid,
            insert: Vec2::new(10.0, 5.0),
            scale: 2.0, scale_y: 2.0,
            rotation: rot,
            mirror_x: false,
            param_values: [0.0; cad_kernel::MAX_BLOCK_PARAMS],
        })));
        let back = round_trip(&doc);

        // Block definition survives (identity NOT exploded away).
        assert_eq!(back.blocks.blocks.len(), 1, "CHAIR block must round-trip");
        let bid2 = back.blocks.find("CHAIR").expect("CHAIR");
        assert_eq!(back.blocks.blocks[bid2 as usize].dobjects.len(), 1,
            "block's line must survive");
        // The instance stayed a single BlockRef (not exploded into a line).
        assert_eq!(back.dobjects.len(), 1, "instance must stay ONE BlockRef");
        let br = only_blockref(&back);
        assert_eq!(br.block, bid2);
        assert_eq!(br.insert, Vec2::new(10.0, 5.0));
        assert!((br.scale   - 2.0).abs() < 1e-9);
        assert!((br.scale_y - 2.0).abs() < 1e-9);
        assert!((br.rotation - rot).abs() < 1e-9, "rotation must round-trip");
        assert!(!br.mirror_x, "non-mirrored must stay non-mirrored");
    }

    #[test]
    fn mirrored_block_insert_round_trip() {
        // The MIRROR case — catches a wrong inverse (sign/π-rotation handling).
        let (mut doc, bid) = doc_with_chair();
        let rot = 40.0_f64.to_radians();
        doc.push(DObject::new(Geom::BlockRef(BlockRef {
            block: bid,
            insert: Vec2::new(-3.0, 7.0),
            scale: 1.5, scale_y: 1.5,
            rotation: rot,
            mirror_x: true,
            param_values: [0.0; cad_kernel::MAX_BLOCK_PARAMS],
        })));
        let back = round_trip(&doc);

        assert_eq!(back.dobjects.len(), 1, "mirrored instance must stay ONE BlockRef");
        let br = only_blockref(&back);
        assert_eq!(br.block, back.blocks.find("CHAIR").unwrap());
        assert_eq!(br.insert, Vec2::new(-3.0, 7.0));
        assert!((br.scale   - 1.5).abs() < 1e-9);
        assert!((br.scale_y - 1.5).abs() < 1e-9);
        assert!(br.mirror_x, "mirror flag must round-trip");
        assert!((br.rotation - rot).abs() < 1e-9,
            "mirrored rotation must round-trip exactly (writer −π ↔ reader +π)");
    }

    #[test]
    fn nested_block_insert_round_trip() {
        // FRAME contains a BlockRef of CHAIR → proves recursive INSERT emission
        // inside the BLOCKS section (a nested INSERT written for a block's own
        // contained BlockRef) round-trips.
        let (mut doc, chair) = doc_with_chair();
        let nested = DObject::new(Geom::BlockRef(BlockRef {
            block: chair,
            insert: Vec2::new(1.0, 0.0),
            scale: 1.0, scale_y: 1.0,
            rotation: 0.0,
            mirror_x: false,
            param_values: [0.0; cad_kernel::MAX_BLOCK_PARAMS],
        }));
        let frame = doc.blocks.add(Block {
            name: "FRAME".into(),
            base: Vec2::new(0.0, 0.0),
            dobjects: vec![nested],
            smart: false,
            params: Vec::new(),
            cut_edges: Vec::new(),
        });
        doc.push(DObject::new(Geom::BlockRef(BlockRef {
            block: frame,
            insert: Vec2::new(0.0, 0.0),
            scale: 1.0, scale_y: 1.0,
            rotation: 0.0,
            mirror_x: false,
            param_values: [0.0; cad_kernel::MAX_BLOCK_PARAMS],
        })));
        let back = round_trip(&doc);

        assert_eq!(back.blocks.blocks.len(), 2, "CHAIR + FRAME must both round-trip");
        let frame2 = back.blocks.find("FRAME").expect("FRAME");
        let chair2 = back.blocks.find("CHAIR").expect("CHAIR");
        let inner = &back.blocks.blocks[frame2 as usize].dobjects;
        assert_eq!(inner.len(), 1, "FRAME's nested BlockRef must survive");
        match &inner[0].geom {
            Geom::BlockRef(br) => assert_eq!(br.block, chair2,
                "nested ref must resolve back to CHAIR"),
            other => panic!("expected nested BlockRef, got {other:?}"),
        }
    }

    // AC1015 openability structure: the writer must emit the tables / handles /
    // subclass markers AutoCAD's DXFIN needs. We can't run AutoCAD in CI, so this
    // asserts the STRUCTURE is present (not that AutoCAD accepts it) and that our
    // own reader still round-trips the enriched file.
    #[test]
    fn ac1015_openability_structure_smoke() {
        let (mut doc, bid) = doc_with_chair();
        doc.push(DObject::new(Geom::Line(Line {
            a: Vec2::new(0.0, 0.0), b: Vec2::new(1.0, 1.0),
        })));
        doc.push(DObject::new(Geom::BlockRef(BlockRef {
            block: bid, insert: Vec2::new(2.0, 2.0),
            scale: 1.0, scale_y: 1.0, rotation: 0.0, mirror_x: false,
            param_values: [0.0; cad_kernel::MAX_BLOCK_PARAMS],
        })));
        let dxf = write_dxf(&doc);

        for needle in [
            "\n$HANDSEED\n", "\nAPPID\n", "\nACAD\n", "\nBLOCK_RECORD\n",
            "\n*Model_Space\n", "\n*Paper_Space\n", "\nVPORT\n", "\n*Active\n",
            "\nDIMSTYLE\n", "\nSTANDARD\n",
            "\nAcDbEntity\n", "\nAcDbSymbolTableRecord\n",
            "\nAcDbLine\n", "\nAcDbBlockReference\n",
            // OBJECTS graph so LAYER 390 plot-style pointers resolve.
            "\nOBJECTS\n", "\nACAD_PLOTSTYLENAME\n", "\nACDBPLACEHOLDER\n",
            "\n390\n",
        ] {
            assert!(dxf.contains(needle), "written DXF missing {needle:?}");
        }
        // AutoCAD requires the default layer "0"; the default doc has no such
        // layer, so the writer must synthesize it.
        assert!(dxf.contains("AcDbLayerTableRecord\n2\n0\n"),
            "LAYER table must contain the default layer \"0\"");
        // A hex handle (group code 5) is present somewhere.
        assert!(dxf.contains("\n5\n"), "no group-5 handle present");
        // Section order must be HEADER < TABLES < BLOCKS < ENTITIES.
        let (hh, tt, bb, ee) = (
            dxf.find("\nHEADER\n").unwrap(),
            dxf.find("\nTABLES\n").unwrap(),
            dxf.find("\nBLOCKS\n").unwrap(),
            dxf.find("\nENTITIES\n").unwrap(),
        );
        assert!(hh < tt && tt < bb && bb < ee,
            "section order must be HEADER < TABLES < BLOCKS < ENTITIES");

        // The enriched file still round-trips through our own reader.
        let back = read_dxf(&dxf).expect("re-read enriched DXF");
        assert_eq!(back.blocks.blocks.len(), 1, "CHAIR must survive");
        assert!(back.dobjects.iter().any(|d| matches!(d.geom, Geom::BlockRef(_))),
            "the INSERT must survive as a BlockRef");
        assert!(back.dobjects.iter().any(|d| matches!(d.geom, Geom::Line(_))),
            "the model-space LINE must survive");
    }

    // D2: SOLID HATCH is written (write-only — the reader has no HATCH arm yet,
    // by design, so these assert the emitted group codes, not a round-trip).
    fn closed_rect_poly(x0: f64, y0: f64, x1: f64, y1: f64) -> Polyline {
        Polyline {
            vertices: vec![
                PolyVertex { pos: Vec2::new(x0, y0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(x1, y0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(x1, y1), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(x0, y1), bulge: 0.0 },
            ],
            closed: true,
            widths: Vec::new(),
        }
    }

    #[test]
    fn hatch_solid_writes_boundary_path() {
        let mut doc = Document::default();
        let rect = DObject::new(Geom::Polyline(closed_rect_poly(0.0, 0.0, 4.0, 3.0)));
        let handle = rect.handle;
        doc.push(rect);
        doc.push(DObject::new(Geom::Hatch(cad_kernel::Hatch {
            boundary_handles: vec![handle],
            pattern: cad_kernel::HatchPattern::Solid,
        })));
        let dxf = write_dxf(&doc);
        assert!(dxf.contains("\nHATCH\n"), "HATCH entity emitted");
        assert!(dxf.contains("\nAcDbHatch\n"), "AcDbHatch subclass marker");
        assert!(dxf.contains("\n2\nSOLID\n"), "SOLID pattern name");
        assert!(dxf.contains("\n91\n1\n"), "exactly one boundary loop");
        // 4-corner rect → duplicate close dropped → 93 = 4 boundary vertices.
        assert!(dxf.contains("\n93\n4\n"), "boundary loop has 4 vertices");
        // A boundary vertex (4,3) is present.
        assert!(dxf.contains("\n10\n4\n20\n3\n"), "boundary vertex (4,3) written");
    }

    #[test]
    fn hatch_two_loops_outer_and_hole() {
        let mut doc = Document::default();
        let outer = DObject::new(Geom::Polyline(closed_rect_poly(0.0, 0.0, 10.0, 10.0)));
        let outer_h = outer.handle;
        doc.push(outer);
        let hole = DObject::new(Geom::Circle(Circle { center: Vec2::new(5.0, 5.0), radius: 2.0 }));
        let hole_h = hole.handle;
        doc.push(hole);
        doc.push(DObject::new(Geom::Hatch(cad_kernel::Hatch {
            boundary_handles: vec![outer_h, hole_h],
            pattern: cad_kernel::HatchPattern::Solid,
        })));
        let dxf = write_dxf(&doc);
        assert!(dxf.contains("\n91\n2\n"), "two boundary loops (outer + hole)");
        assert!(dxf.contains("\n93\n64\n"), "circle hole loop has 64 vertices");
    }

    #[test]
    fn hatch_with_no_resolvable_boundary_writes_nothing() {
        let mut doc = Document::default();
        // Hatch referencing a handle that isn't in the doc → resolves empty.
        doc.push(DObject::new(Geom::Hatch(cad_kernel::Hatch {
            boundary_handles: vec![u64::MAX],
            pattern: cad_kernel::HatchPattern::Solid,
        })));
        let dxf = write_dxf(&doc);
        assert!(!dxf.contains("\nHATCH\n"), "empty hatch emits no entity");
    }

    #[test]
    fn line_round_trip() {
        let mut doc = Document::default();
        doc.push(Line { a: Vec2::new(0.0, 0.0), b: Vec2::new(10.0, 5.0) }.into());
        let back = round_trip(&doc);
        assert_eq!(back.dobjects.len(), 1);
        match &back.dobjects[0].geom {
            Geom::Line(l) => {
                assert!((l.a.x - 0.0).abs() < 1e-9);
                assert!((l.b.x - 10.0).abs() < 1e-9);
                assert!((l.b.y - 5.0).abs() < 1e-9);
            }
            _ => panic!("expected Line"),
        }
    }

    #[test]
    fn circle_round_trip() {
        let mut doc = Document::default();
        doc.push(Circle { center: Vec2::new(3.0, 4.0), radius: 7.0 }.into());
        let back = round_trip(&doc);
        if let Geom::Circle(c) = &back.dobjects[0].geom {
            assert!((c.center.x - 3.0).abs() < 1e-9);
            assert!((c.radius - 7.0).abs() < 1e-9);
        } else { panic!(); }
    }

    #[test]
    fn arc_round_trip_preserves_sweep() {
        let mut doc = Document::default();
        doc.push(Arc {
            center: Vec2::ZERO, radius: 5.0,
            start_angle: 0.5_f64,
            sweep_angle: 1.2_f64,
        }.into());
        let back = round_trip(&doc);
        if let Geom::Arc(a) = &back.dobjects[0].geom {
            assert!((a.start_angle - 0.5).abs() < 1e-6);
            assert!((a.sweep_angle - 1.2).abs() < 1e-6);
        } else { panic!(); }
    }

    #[test]
    fn point_round_trip() {
        let mut doc = Document::default();
        doc.push(Point { location: Vec2::new(1.0, 2.0), style: 0, size: 0.0 }.into());
        let back = round_trip(&doc);
        if let Geom::Point(p) = &back.dobjects[0].geom {
            assert!((p.location.x - 1.0).abs() < 1e-9);
        } else { panic!(); }
    }

    #[test]
    fn text_round_trip() {
        // WP1.8: TEXT must survive export→import (was dropped — no reader arm).
        // Non-zero angle + non-Left alignment exercise codes 50 and 72.
        let mut doc = Document::default();
        doc.push(DObject::new(Geom::Text(cad_kernel::Text {
            position: Vec2::new(3.0, -1.5),
            height:   0.42,
            angle:    30.0_f64.to_radians(),
            text:     "Hello DXF".into(),
            h_align:  cad_kernel::TextHAlign::Right,
            v_align:  cad_kernel::TextVAlign::Baseline,
            style:    cad_kernel::TextStyleTable::STANDARD,
            // Exercise the per-entity spec round-trip (51/41 + AutoRASM XDATA).
            oblique:       12.0_f64.to_radians(),
            width_factor:  0.85,
            bold:          true,
            outline_only:  true,
            outline_width: 0.3,
            underline:     true,
            font_name:     "Arial".into(),
            list_mode:     cad_kernel::TextListKind::None,
            line_spacing:  1.5,
        })));
        let back = round_trip(&doc);
        assert_eq!(back.dobjects.len(), 1, "text was dropped on import");
        if let Geom::Text(t) = &back.dobjects[0].geom {
            assert_eq!(t.text, "Hello DXF");
            assert!((t.height - 0.42).abs() < 1e-9);
            assert!((t.position.x - 3.0).abs() < 1e-9);
            assert!((t.position.y + 1.5).abs() < 1e-9);
            assert!((t.angle - 30.0_f64.to_radians()).abs() < 1e-6);
            assert_eq!(t.h_align, cad_kernel::TextHAlign::Right);
            assert!((t.oblique - 12.0_f64.to_radians()).abs() < 1e-6, "oblique");
            assert!((t.width_factor - 0.85).abs() < 1e-9, "width");
            assert!(t.bold && t.outline_only, "bold/outline flags");
            assert!(t.underline, "underline flag");
            assert!((t.outline_width - 0.3).abs() < 1e-9, "outline width");
            assert_eq!(t.font_name, "Arial");
        } else { panic!("expected Text, got a different geom"); }
    }

    #[test]
    fn spline_rational_round_trip() {
        // WP1.8 / B3: degree-3 rational spline, 5 ctrl pts, one weight ≠ 1.
        let ctrl = vec![
            Vec2::new(0.0, 0.0), Vec2::new(1.0, 2.0), Vec2::new(3.0, 3.0),
            Vec2::new(5.0, 1.0), Vec2::new(6.0, -1.0),
        ];
        let weights = vec![1.0, 1.0, 2.5, 1.0, 1.0];
        let mut doc = Document::default();
        doc.push(DObject::new(Geom::Spline(
            cad_kernel::Spline::new(3, ctrl.clone(), weights.clone()))));
        let back = round_trip(&doc);
        assert_eq!(back.dobjects.len(), 1, "spline was dropped on import");
        if let Geom::Spline(s) = &back.dobjects[0].geom {
            assert_eq!(s.degree, 3);
            assert_eq!(s.control_points.len(), ctrl.len());
            for (a, b) in s.control_points.iter().zip(&ctrl) {
                assert!((a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9);
            }
            assert_eq!(s.weights.len(), weights.len());
            for (a, b) in s.weights.iter().zip(&weights) {
                assert!((a - b).abs() < 1e-9, "weight {} != {}", a, b);
            }
        } else { panic!("expected Spline"); }
    }

    #[test]
    fn spline_bspline_round_trip() {
        // Non-rational path: all weights 1.0 → writer omits 41 → reader rebuilds
        // via new_bspline. degree 3, 5 ctrl pts.
        let ctrl = vec![
            Vec2::new(0.0, 0.0), Vec2::new(2.0, 4.0), Vec2::new(4.0, 0.0),
            Vec2::new(6.0, 4.0), Vec2::new(8.0, 0.0),
        ];
        let mut doc = Document::default();
        doc.push(DObject::new(Geom::Spline(
            cad_kernel::Spline::new_bspline(3, ctrl.clone()))));
        let back = round_trip(&doc);
        assert_eq!(back.dobjects.len(), 1, "b-spline was dropped on import");
        if let Geom::Spline(s) = &back.dobjects[0].geom {
            assert_eq!(s.degree, 3);
            assert_eq!(s.control_points.len(), ctrl.len());
            assert!(s.weights.iter().all(|w| (w - 1.0).abs() < 1e-9),
                "non-rational weights must all be 1.0");
        } else { panic!("expected Spline"); }
    }

    #[test]
    fn polyline_widths_round_trip() {
        let mut doc = Document::default();
        doc.push(Polyline {
            vertices: vec![
                PolyVertex { pos: Vec2::new(0.0, 0.0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(4.0, 0.0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(4.0, 4.0), bulge: 0.0 },
            ],
            closed: false,
            widths: vec![(2.0, 2.0), (1.0, 3.0)],
        }.into());
        let back = round_trip(&doc);
        if let Geom::Polyline(p) = &back.dobjects[0].geom {
            // 2 segments → 2 width pairs preserved via DXF 40/41.
            assert_eq!(p.widths.len(), 2);
            assert!((p.widths[0].0 - 2.0).abs() < 1e-9 && (p.widths[0].1 - 2.0).abs() < 1e-9);
            assert!((p.widths[1].0 - 1.0).abs() < 1e-9 && (p.widths[1].1 - 3.0).abs() < 1e-9);
        } else { panic!(); }
    }

    #[test]
    fn polyline_round_trip_open() {
        let mut doc = Document::default();
        doc.push(Polyline {
            vertices: vec![
                PolyVertex { pos: Vec2::new(0.0, 0.0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(5.0, 0.0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(5.0, 5.0), bulge: 0.0 },
            ],
            closed: false,
            widths: Vec::new(),
        }.into());
        let back = round_trip(&doc);
        if let Geom::Polyline(p) = &back.dobjects[0].geom {
            assert_eq!(p.vertices.len(), 3);
            assert!(!p.closed);
        } else { panic!(); }
    }

    #[test]
    fn polyline_round_trip_closed() {
        let mut doc = Document::default();
        doc.push(Polyline {
            vertices: vec![
                PolyVertex { pos: Vec2::new(0.0, 0.0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(5.0, 0.0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(5.0, 5.0), bulge: 0.0 },
                PolyVertex { pos: Vec2::new(0.0, 5.0), bulge: 0.0 },
            ],
            closed: true,
            widths: Vec::new(),
        }.into());
        let back = round_trip(&doc);
        if let Geom::Polyline(p) = &back.dobjects[0].geom {
            assert_eq!(p.vertices.len(), 4);
            assert!(p.closed);
        } else { panic!(); }
    }

    #[test]
    fn ellipse_round_trip() {
        let mut doc = Document::default();
        doc.push(Ellipse {
            center: Vec2::ZERO, major: Vec2::new(5.0, 0.0), ratio: 0.4,
        }.into());
        let back = round_trip(&doc);
        if let Geom::Ellipse(e) = &back.dobjects[0].geom {
            assert!((e.semi_major() - 5.0).abs() < 1e-9);
            assert!((e.ratio - 0.4).abs() < 1e-9);
        } else { panic!(); }
    }

    #[test]
    fn layer_round_trip_preserves_name_and_color() {
        let mut doc = Document::default();
        let walls = doc.layers.add(Layer {
            name: "WALLS".into(),
            color: Color::Aci(1),
            ..Layer::layer_zero()
        });
        doc.layers.active = walls;
        // WP6.1: push is a pure append now — it no longer inherits the active
        // layer, so the dobject must be placed on WALLS explicitly (was relying
        // on the removed inheritance).
        let mut circ: DObject = Circle { center: Vec2::ZERO, radius: 5.0 }.into();
        circ.style.layer = walls;
        doc.push(circ);
        let back = round_trip(&doc);
        // Layer must round-trip
        let id = back.layers.find("WALLS").expect("WALLS layer not preserved");
        assert!(matches!(back.layers.get(id).unwrap().color, Color::Aci(1)));
        // Dobject's style.layer must point at WALLS post-import
        assert_eq!(back.dobjects[0].style.layer, id);
    }
}

#[cfg(test)]
mod insunits_tests {
    use super::*;
    use cad_kernel::{DocUnits, UnitSource};

    /// THE case units exist for: an imported millimetre plan must arrive
    /// carrying its own scale, so a 3000-unit wall is understood as 3 metres
    /// instead of 3000. Geometry itself is never rescaled by the import — only
    /// its MEANING is now known.
    #[test]
    fn importing_a_millimetre_plan_declares_its_scale() {
        let dxf = "\
0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n\
0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n";
        let doc = read_dxf(dxf).expect("parses");
        assert_eq!(doc.units.metres_per_unit, DocUnits::MM);
        assert_eq!(doc.units.source, UnitSource::Declared, "the FILE said so, not us");
        assert!((doc.units.to_metres(3000.0) - 3.0).abs() < 1e-9, "3000 mm is 3 m");
    }

    /// A file that says nothing must land on the zero-delta default, so every
    /// drawing that predates units behaves exactly as before.
    #[test]
    fn a_file_without_insunits_stays_assumed() {
        let dxf = "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n0\nEOF\n";
        let doc = read_dxf(dxf).expect("parses");
        assert_eq!(doc.units, DocUnits::default());
        assert_eq!(doc.units.source, UnitSource::Assumed);
    }

    /// Unitless (0) is "nobody said" — it must NOT be read as a real unit.
    #[test]
    fn unitless_is_not_a_unit() {
        let dxf = "0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n0\n0\nENDSEC\n0\nEOF\n";
        let doc = read_dxf(dxf).expect("parses");
        assert_eq!(doc.units.source, UnitSource::Assumed);
        assert_eq!(insunits_to_metres(0), None);
        assert_eq!(insunits_to_metres(3), None, "miles: understood as not-stated");
    }

    /// Export carries the unit back out, and an ASSUMED unit is written as 0 —
    /// we never assert a unit nobody chose.
    #[test]
    fn export_round_trips_the_unit_and_never_asserts_an_assumption() {
        let mut doc = Document::default();
        doc.units = DocUnits::new(DocUnits::MM, UnitSource::User);
        let out = write_dxf(&doc);
        assert!(out.contains("$INSUNITS"));
        let back = read_dxf(&out).expect("re-reads");
        assert_eq!(back.units.metres_per_unit, DocUnits::MM, "unit survives a round trip");

        // Assumed -> 0 (unitless), i.e. exactly what omitting it always meant.
        let plain = write_dxf(&Document::default());
        let back2 = read_dxf(&plain).expect("re-reads");
        assert_eq!(back2.units.source, UnitSource::Assumed);
    }

    #[test]
    fn code_mapping_round_trips_every_supported_unit() {
        for (code, mpu) in [(4, DocUnits::MM), (5, DocUnits::CM), (6, DocUnits::M),
                            (1, DocUnits::INCH), (2, DocUnits::FOOT)] {
            assert_eq!(insunits_to_metres(code), Some(mpu));
            assert_eq!(metres_to_insunits(mpu), code);
        }
        assert_eq!(metres_to_insunits(0.123), 0, "no DXF spelling -> unitless");
    }
}
