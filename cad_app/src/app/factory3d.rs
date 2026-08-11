//! factory3d.rs — the 3D Factory / SIMLUX layer on `CadApp`.
//!
//! **Why this file exists (merge economics).** Upstream these ~3,280 lines live
//! INSIDE `app.rs`, which is the file the 2D side rewrites hardest. Hoisting the
//! whole block into a CHILD module of `app` (same trick as `app/pedit.rs`) keeps
//! `impl CadApp` legal — a child module sees its ancestor's private items —
//! while leaving `app.rs` with only fields and a few plugin hooks.
//!
//! Ported VERBATIM from dokkandar/3D-factory @13cdd07; behaviour unchanged.
//! The `Plugin` façade at the bottom is the only addition.

use super::*;

impl CadApp {
    // ===== SIMLUX lighting integration (grafted from simLUX main) ========
    /// Drives the `cad_light` engine on the shared document; `Calculate` needs
    /// `&self.doc`, so the panel returns an action instead of touching it.
    fn render_light_panel(&mut self, ctx: &egui::Context) {
        if !self.light.window_open { return; }
        // Snapshot (layer id, name) OUTSIDE the window closure so panel_ui never
        // borrows self.doc while self.light is borrowed mutably (Phase B picker).
        let layers: Vec<(u32, String)> = self.doc.layers.layers.iter().enumerate()
            .map(|(i, l)| (i as u32, l.name.clone()))
            .collect();
        let mut open = self.light.window_open;
        let mut action = crate::light::LightAction::default();
        egui::Window::new("SIMLUX — Light")
            .open(&mut open)
            .default_width(288.0)
            .resizable(true)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    action = self.light.panel_ui(ui, &layers);
                });
            });
        self.light.window_open = open;
        if action.shift_to_simlux { self.shift_selection_to_simlux_layer(); }
        if let Some(id) = action.import_layer { self.light.import_layer(&self.doc, id); }
        if let Some(id) = action.remove_layer { self.light.remove_room_layer(id); }
        if action.calculate {
            self.light.calculate(&self.doc);
        }
    }

    /// Paint the computed lux grid as a 2D false-colour overlay on the plan,
    /// mapping each work-plane cell through the same `w2s` view transform as the
    /// geometry so the heatmap tracks pan/zoom exactly. Clipped to the canvas.
    fn paint_lux_overlay(&self, painter: &egui::Painter, rect: egui::Rect) {
        if !self.light.show_overlay {
            return;
        }
        let (Some(grid), Some(plane)) = (self.light.grid.as_ref(), self.light.plane.as_ref())
        else {
            return;
        };
        if grid.values.is_empty() {
            return;
        }
        let maxv = self.light.scale_ceiling();
        let dx = plane.width / plane.cols.max(1) as f32;
        let dy = plane.depth / plane.rows.max(1) as f32;
        let clip = painter.with_clip_rect(rect);
        for row in 0..plane.rows {
            for col in 0..plane.cols {
                let v = grid.values[(row * plane.cols + col) as usize];
                let color = crate::light::lux_color((v / maxv) as f32);
                let x0 = plane.origin.x + col as f32 * dx;
                let y0 = plane.origin.y + row as f32 * dy;
                let p0 = self.w2s(Vec2::new(x0 as f64, y0 as f64), rect);
                let p1 = self.w2s(Vec2::new((x0 + dx) as f64, (y0 + dy) as f64), rect);
                clip.rect_filled(egui::Rect::from_two_pos(p0, p1), 0.0, color);
            }
        }
    }

    /// Paint placed luminaires as markers on the 2D plan.
    fn paint_luminaires_2d(&self, painter: &egui::Painter, rect: egui::Rect) {
        if self.light.luminaires.is_empty() {
            return;
        }
        let clip = painter.with_clip_rect(rect);
        let gold = egui::Color32::from_rgb(255, 214, 90);
        let dark = egui::Color32::from_rgb(70, 48, 0);
        for l in &self.light.luminaires {
            let p = self.w2s(Vec2::new(l.position.x as f64, l.position.y as f64), rect);
            clip.circle_filled(p, 5.0, gold);
            clip.circle_stroke(p, 8.0, egui::Stroke::new(1.5, dark));
            clip.line_segment([egui::pos2(p.x - 9.0, p.y), egui::pos2(p.x + 9.0, p.y)], egui::Stroke::new(1.0, gold));
            clip.line_segment([egui::pos2(p.x, p.y - 9.0), egui::pos2(p.x, p.y + 9.0)], egui::Stroke::new(1.0, gold));
        }
    }

    /// Build the flat-shaded (+ optional lux floor) triangle soup for the 3D view.
    fn build_scene3d_verts(&self) -> Vec<crate::light3d::V3> {
        if self.light.meshes.is_empty() {
            return Vec::new();
        }
        let floor = if self.light.floor_heatmap {
            match (self.light.grid.as_ref(), self.light.plane.as_ref()) {
                (Some(g), Some(p)) => Some((
                    g,
                    p,
                    self.light.scale_ceiling(),
                    crate::light::lux_rgb as fn(f32) -> (f32, f32, f32),
                )),
                _ => None,
            }
        } else {
            None
        };
        let mut verts = crate::light3d::build_scene_verts(&self.light.meshes, &self.light.materials, floor);
        let s = (self.light.cam_dist * 0.02).clamp(0.05, 0.3);
        for l in &self.light.luminaires {
            crate::light3d::push_luminaire_marker(&mut verts, l.position.x, l.position.y, l.position.z, s);
        }
        verts
    }

    /// SIMLUX 3D viewport — a docked right panel that renders the extruded room
    /// via the offscreen-FBO glow renderer. Drag to orbit, scroll to zoom. Must
    /// be added BEFORE the CentralPanel so it reserves the right edge.
    /// Log a 3D Factory event into the SESSION RECORDER.
    ///
    /// The 3D view previously logged NOTHING, so a dump of a 3D problem showed only
    /// 2D noise and the user had no way to see what the 3D side did — the recorder is
    /// this project's review instrument, so a subsystem that doesn't write to it is
    /// undebuggable by design.
    fn factory_note(&mut self, msg: String) {
        crate::dbg_event!(self, crate::dbg_recorder::DbgEvent::Note { message: msg });
    }

    /// Record a ZOOM operation for the session recorder: the command, the CHOICES the
    /// command line offers, the resolved sub-command, and the screen zoom status BEFORE →
    /// AFTER. "Without proper data it's not possible to bring [the zoom bug] up."
    fn dbg_zoom(&mut self, cmd: &str, choices: &str, action: String, before: String, after: String) {
        crate::dbg_event!(self, crate::dbg_recorder::DbgEvent::StateChange {
            state_name: "zoom3d".to_string(),
            before, after,
            cause: format!("{cmd}  [{choices}]  \u{2192} {action}"),
        });
    }

    /// Handle one zoom OPTION while a 3D zoom is live — the 3D analog of the 2D
    /// `zoom_input_text`. Returns true if the token was a zoom option (handled), false if
    /// it wasn't (the caller then exits zoom and re-dispatches the token as a command).
    fn zoom3d_option(&mut self, input: &str) -> bool {
        use crate::factory::ZoomMode;
        let before = self.factory.zoom_status();
        let (action, done): (String, bool) = match input.trim().to_ascii_lowercase().as_str() {
            "r" | "real" | "realtime" => {
                self.factory.zoom_mode = ZoomMode::RealTime;
                self.factory.zoom_drag = None;
                self.factory.zoom_cur = None;
                self.factory.status = "ZOOM real-time — drag up/down to zoom  [Esc]".into();
                ("real-time (drag up/down)".into(), false)
            }
            "" | "w" | "window" => {
                self.factory.zoom_mode = ZoomMode::Window;
                self.factory.zoom_drag = None;
                self.factory.zoom_cur = None;
                self.factory.status = "ZOOM window — drag a box (or click two corners)  [Esc]".into();
                ("window (drag a box / click two corners)".into(), false)
            }
            "e" | "extents" | "a" | "all" => {
                self.factory.zoom_save_prev();
                if self.factory.dirty { self.factory.recompute(); }
                self.factory.fit();
                ("extents (fit all)".into(), true)
            }
            "p" | "prev" | "previous" => {
                self.factory.zoom_restore_previous();
                ("previous (restored the pre-zoom view)".into(), true)
            }
            other => match other.trim_end_matches('x').parse::<f32>() {
                Ok(f) if f > 0.0 => {
                    self.factory.zoom_save_prev();
                    self.factory.zoom_by(1.0 / f); // "2" ⇒ 2× closer, like AutoCAD nX
                    (format!("scale {f}x"), true)
                }
                _ => return false, // not a zoom option → caller re-dispatches
            },
        };
        if done {
            self.factory.zoom_mode = ZoomMode::Off;
            self.factory.status.clear();
        }
        let after = self.factory.zoom_status();
        self.dbg_zoom(
            "zoom opt",
            "W=window(click) · E=extents · P=previous · nX=scale · drag=real-time",
            action, before, after,
        );
        true
    }

    /// Start the 3D op's pick phase against the current 3D selection (step 4).
    fn factory_begin_op(&mut self, op: cad_solid::modify::ModifyOp) {
        // Snapshot at the START of the op, not at apply: `Modify::feed` mutates the model
        // as the gesture resolves, so by apply time the pre-op state is already gone.
        self.snapshot_factory();
        let m = cad_solid::modify::Modify::new(op, self.factory.selection.clone());
        self.factory.status = m.prompt();
        self.factory.queued = None;
        self.factory_note(format!(
            "3D begin {} on {} solid(s) — sel={:?}",
            op.label(), self.factory.selection.len(), self.factory.selection
        ));
        self.factory.modify = Some(m);
    }

    /// Enter during a 3D gather: finalise the basket → the pick phase (mirrors the 2D
    /// `finalise_selection` dispatching a `queued_op`).
    fn factory_confirm_gather(&mut self) -> bool {
        let Some(op) = self.factory.queued else { return false };
        if self.factory.selection.is_empty() {
            self.factory.abort_op();
            self.history.push(format!("  ! {}: nothing selected — cancelled", op.label()));
            return true;
        }
        self.factory_begin_op(op);
        self.history.push(format!("  {}", self.factory.status));
        true
    }

    /// Common tail for a 3D `feed`/`type_value`: apply, log the committed params, keep
    /// or drop the op.
    fn factory_after_feed(&mut self, md: cad_solid::modify::Modify, f: cad_solid::modify::Feed) {
        use cad_solid::modify::Feed;
        match f {
            Feed::NeedMore | Feed::AppliedContinue => {
                if matches!(f, Feed::AppliedContinue) { self.factory.dirty = true; }
                self.factory.status = md.prompt();
                self.factory.modify = Some(md);
            }
            Feed::Applied => {
                self.factory.dirty = true;
                if let Some(s) = &md.last_summary {
                    let line = format!("3D {} ✓ {s}", md.op.label());
                    self.factory_note(line.clone());
                    self.history.push(format!("  {line}"));
                }
                self.factory.selection.clear(); // step 6: apply clears the selection
                self.factory.abort_op();
            }
        }
    }

    /// Promote selected 2D geometry into 3D Factory wall solids — the practical wall
    /// journey (owner, 2026-07-17): draft in 2D (snapping / ortho / corner-join), select,
    /// right-click → Make 3D wall. Each centerline becomes placed Boxes extruded to the
    /// Factory wall height on the ground plane. Returns `(promoted, skipped)`.
    ///
    /// TWO sources of centerline, deliberately:
    /// - `Geom::Wall` carries its OWN thickness, so it uses that.
    /// - Plain geometry (line / polyline / arc / circle / ellipse) is a bare centerline
    ///   with no thickness. This is what an **imported plan** looks like: DXF has no wall
    ///   entity, and `cad_io`'s own writer notes the centerline+thickness link is lost on
    ///   export. Without this branch an imported or traced plan could not be promoted at
    ///   all. Such geometry takes the CURRENT wall style's thickness — the width a wall
    ///   drawn right now would get, rather than a newly invented default.
    ///
    /// Flattening goes through `cad_solid::geom_outlines`, which reuses the KERNEL's own
    /// arc / ellipse samplers and DXF bulge handling. No geometry is re-derived here
    /// (rule 3).
    fn make_3d_wall_from_selection(&mut self) -> (usize, usize) {
        let h = self.factory.wall_height;
        // Thickness for geometry that carries none. Taken from the FACTORY setting, which
        // is editable right next to the wall height — the 2D wall style used to be the
        // only source, which left the 3D view with no thickness control at all.
        let fallback_t = self.factory.wall_thickness;
        // Each selection → ONE alive wall carrying its whole centerline as a footprint
        // (straight = 2 pts, curved = sampled polyline). Keeping it as one footprint is
        // what makes the wall editable as a unit — add/move/delete vertices.
        let mut footprints: Vec<(Vec<glam::Vec2>, f32)> = Vec::new();
        let mut skipped = 0usize;
        for &i in &self.selection {
            let Some(g) = self.doc.dobjects.get(i).map(|d| &d.geom) else { continue };
            match g {
                Geom::Wall(w) => {
                    let t = w.thickness as f32;
                    let fp: Vec<glam::Vec2> = w
                        .centerline_polyline(16)
                        .iter()
                        .map(|p| glam::Vec2::new(p.x as f32, p.y as f32))
                        .collect();
                    if fp.len() >= 2 {
                        footprints.push((fp, t));
                    } else {
                        skipped += 1;
                    }
                }
                other if is_promotable_to_wall(other) => {
                    let paths = cad_solid::geom_outlines(other);
                    let mut any = false;
                    for p in paths.into_iter().filter(|p| p.len() >= 2) {
                        footprints.push((p, fallback_t));
                        any = true;
                    }
                    if !any {
                        skipped += 1;
                    }
                }
                // Text, dimensions, hatches, points, splines — nothing to extrude.
                // Counted, never silently ignored.
                _ => skipped += 1,
            }
        }
        if footprints.is_empty() {
            return (0, skipped);
        }
        // ONE snapshot for the whole promotion — undoing it should take back the entire
        // "Make 3D wall", not one wall per Ctrl+Z.
        self.snapshot_factory();
        self.factory.open = true;
        let mut promoted = 0usize;
        for (fp, t) in footprints {
            if self.factory.add_wall(fp, t, h).is_some() {
                promoted += 1;
            }
        }
        self.factory.recompute();
        self.factory.fit();
        (promoted, skipped)
    }

    // ===================================================================
    // The four "make it 3D" actions
    // ===================================================================
    //
    // ONE implementation each, called from BOTH surfaces: the 2D canvas right-click AND
    // the 3D Factory menu. Duplicating them per surface is how the two drift until one
    // silently does something the other doesn't.

    /// Is there anything in the selection that could become a wall?
    fn can_make_3d_wall(&self) -> bool {
        self.selection
            .iter()
            .any(|&i| self.doc.dobjects.get(i).is_some_and(|d| is_promotable_to_wall(&d.geom)))
    }

    /// Promote the selection to 3D walls, reporting both what converted and what did not.
    fn do_make_3d_wall(&mut self) {
        if !self.can_make_3d_wall() {
            let msg = "select walls / lines / polylines in 2D first, then Make 3D walls";
            self.factory.status = msg.into();
            self.history.push(format!("  ! {msg}"));
            return;
        }
        let (n, skipped) = self.make_3d_wall_from_selection();
        self.history.push(format!("  {n} wall(s) → 3D Factory"));
        if skipped > 0 {
            // Never silent about what did NOT convert.
            self.history
                .push(format!("  ! {skipped} object(s) skipped (nothing to extrude)"));
        }
        self.factory_note(format!("{n} wall(s) promoted to 3D"));
    }

    /// Extrude the selected closed outline into one solid mass on the active storey.
    fn do_make_building(&mut self) {
        let Some(outline) = self.slab_outline_from_selection() else {
            // Say what to do, rather than doing nothing. On the STATUS line as well as
            // the history: a user who clicked a menu row is looking at the viewport, not
            // at the command log.
            let msg = "select a CLOSED outline in 2D first (polyline / rectangle / \
                       imported plan), then Make building";
            self.factory.status = msg.into();
            self.history.push(format!("  ! building: {msg}"));
            return;
        };
        self.snapshot_factory();
        let h = self.factory.building_height;
        match self.factory.add_building_outline(&outline, h) {
            Ok(_) => {
                self.factory.open = true;
                self.factory.recompute();
                self.factory.fit();
                self.history.push(format!("  building raised to {h:.2} m"));
            }
            Err(e) => {
                // Refused — pop the snapshot so a failed action leaves no empty undo
                // step, and say WHY.
                self.undo_stack.pop();
                let why = match e {
                    cad_solid::ProfileError::TooFewPoints => "outline needs at least 3 corners",
                    cad_solid::ProfileError::Degenerate => "outline encloses no area",
                    cad_solid::ProfileError::SelfIntersecting => "outline crosses itself",
                };
                self.history.push(format!("  ! building: {why}"));
            }
        }
    }

    /// Carve a room (an interior void) out of the building from the selected closed
    /// outline. The whole point of "add a room": click a polygon inside the building and
    /// it hollows out that space.
    fn do_make_room(&mut self) {
        let Some(outline) = self.slab_outline_from_selection() else {
            let msg = "select a CLOSED outline first, then Make room";
            self.factory.status = msg.into();
            self.history.push(format!("  ! room: {msg}"));
            return;
        };
        self.snapshot_factory();
        let ceilings_before = self.factory.ceilings.len();
        let feats_before = self.factory.feature_count();
        match self.factory.add_room(&outline) {
            Ok(_) => {
                self.factory.open = true;
                self.factory.recompute();
                let got_ceiling = self.factory.ceilings.len() > ceilings_before;
                // Report the exact geometry so it's clear the walls/ceiling were built.
                let added = self.factory.feature_count().saturating_sub(feats_before);
                let walls = added.saturating_sub(1 + got_ceiling as usize); // minus floor (+ceiling)
                let zspan = self
                    .factory
                    .cached
                    .bounds()
                    .map(|(mn, mx)| format!(", {:.1} m tall", mx[2] - mn[2]))
                    .unwrap_or_default();
                self.history.push(format!(
                    "  room built — floor + {walls} wall(s){}{zspan}",
                    if got_ceiling { " + ceiling" } else { " (open to sky)" }
                ));
                self.factory.status = format!(
                    "room built{zspan} — {}. Orbit (middle-drag) to see it.",
                    if got_ceiling { "has ceiling" } else { "open to sky" }
                );
            }
            Err(e) => {
                self.undo_stack.pop();
                let why = match e {
                    crate::factory::RoomError::NoBuilding =>
                        "make a building first — a room is carved OUT of a solid".to_string(),
                    crate::factory::RoomError::Profile(p) => format!(
                        "outline {}",
                        match p {
                            cad_solid::ProfileError::TooFewPoints => "needs at least 3 corners",
                            cad_solid::ProfileError::Degenerate => "encloses no area",
                            cad_solid::ProfileError::SelfIntersecting => "crosses itself",
                        }
                    ),
                };
                self.factory.status = format!("room: {why}");
                self.history.push(format!("  ! room: {why}"));
            }
        }
    }

    /// Floor (`is_floor`) or ceiling slab across the selected outline, on the active storey.
    fn do_make_slab(&mut self, is_floor: bool) {
        let what = if is_floor { "floor" } else { "ceiling" };
        let Some(outline) = self.slab_outline_from_selection() else {
            let msg = format!("{what}: select a CLOSED outline in 2D first");
            self.factory.status = msg.clone();
            self.history.push(format!("  ! {msg}"));
            return;
        };
        let lvl = self
            .factory
            .storeys
            .get(self.factory.active_storey)
            .map(|s| s.name.clone())
            .unwrap_or_default();
        self.snapshot_factory();
        let made = if is_floor {
            self.factory.add_floor(&outline, SLAB_THICKNESS)
        } else {
            self.factory.add_ceiling(&outline, SLAB_THICKNESS)
        };
        match made {
            // Exact for ANY shape now — the slab is an extrusion of the real outline.
            Some(_) => {
                self.factory.open = true;
                self.factory.recompute();
                self.history.push(format!("  {what} added on '{lvl}'"));
            }
            None => {
                self.undo_stack.pop();
                self.history
                    .push(format!("  ! {what}: outline is not a valid closed shape"));
            }
        }
    }

    /// Draw the colour palette (preset swatches + a custom picker) and return the colour
    /// the user clicked, if any. Shared by the Textures menu and the inline properties
    /// panel so there is one palette, not two.
    fn factory_color_palette(&mut self, ui: &mut egui::Ui) -> Option<[f32; 3]> {
        const SWATCHES: [[u8; 3]; 12] = [
            [230, 230, 230], [180, 180, 185], [120, 125, 130], [60, 62, 68],
            [200, 120, 90], [150, 95, 60], [90, 130, 200], [70, 160, 150],
            [120, 180, 90], [220, 200, 120], [200, 150, 180], [40, 40, 45],
        ];
        let mut pick: Option<[f32; 3]> = None;
        ui.horizontal_wrapped(|ui| {
            for s in SWATCHES {
                let col = egui::Color32::from_rgb(s[0], s[1], s[2]);
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                ui.painter().rect_filled(rect, 3.0, col);
                ui.painter().rect_stroke(rect, 3.0, egui::Stroke::new(1.0, egui::Color32::from_gray(30)));
                if resp.on_hover_text("Apply to the selected object").clicked() {
                    pick = Some([s[0] as f32 / 255.0, s[1] as f32 / 255.0, s[2] as f32 / 255.0]);
                }
            }
        });
        ui.horizontal(|ui| {
            let mut custom = self.factory.last_pick_color;
            if ui.color_edit_button_rgb(&mut custom).changed() {
                self.factory.last_pick_color = custom;
            }
            if ui.small_button("Apply custom").clicked() {
                pick = Some(self.factory.last_pick_color);
            }
        });
        if let Some(c) = pick {
            self.factory.last_pick_color = c;
        }
        pick
    }

    /// Inline colour section for the properties panel — select an object, click a swatch,
    /// done. This is the obvious place to "apply a colour to this surface".
    fn factory_color_section(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("Colour").small().weak());
        if let Some(c) = self.factory_color_palette(ui) {
            self.apply_color_to_selection(c);
        }
    }

    /// The Textures menu — the same palette (applied to the selection) plus the phased
    /// create-texture entry.
    fn factory_textures_menu(&mut self, ui: &mut egui::Ui) {
        // Paint mode: click individual faces instead of colouring the whole object.
        let mut paint = self.factory.paint_surface_mode;
        if ui
            .checkbox(&mut paint, "  Paint single surface (click faces)")
            .on_hover_text("On: pick a palette colour, then click any face to paint just that surface.")
            .changed()
        {
            self.factory.paint_surface_mode = paint;
        }
        if self.factory.paint_surface_mode {
            ui.label(egui::RichText::new("  → pick a colour, then click faces").small().weak());
        } else if self.factory.has_any_selection() {
            ui.label(egui::RichText::new("  Colour the selected object").small().weak());
        } else {
            ui.label(egui::RichText::new("  Select an object first").small().weak());
        }
        if let Some(c) = self.factory_color_palette(ui) {
            // In paint mode the palette just sets the brush colour; the click does the work.
            if !self.factory.paint_surface_mode {
                self.apply_color_to_selection(c);
                ui.close_menu();
            }
        }
        ui.separator();
        // Phased: create texture from a clipboard screenshot.
        ui.add_enabled(false, egui::Button::new("  🖼 Create texture (from clipboard)"))
            .on_disabled_hover_text(
                "Coming next: paste a screenshot from the clipboard and map it onto a \
                 surface. (Needs image paste + UV mapping.)",
            );
    }

    /// Apply a colour to whatever is selected — a CSG feature (building/wall/…) or, if no
    /// feature is selected, the most recently placed furniture. One undo step.
    fn apply_color_to_selection(&mut self, c: [f32; 3]) {
        if let Some(fi) = self.factory.sel_furniture {
            self.snapshot_factory();
            if let Some(inst) = self.factory.furniture.get_mut(fi) {
                inst.color = c;
            }
            self.history.push("  furniture colour applied".into());
        } else if !self.factory.selection.is_empty() {
            self.snapshot_factory();
            for id in self.factory.selection.clone() {
                self.factory.feature_color.insert(id, c);
            }
            self.factory.recompute();
            self.history.push("  colour applied".into());
        } else {
            self.factory.status = "select an object first, then pick a colour".into();
        }
    }

    /// Import a furniture mesh (OBJ text or 3DS binary), add it to the project library,
    /// and place one copy at the origin of the active storey. One undo step; the library
    /// persists in the project. Format is chosen by file extension.
    fn import_furniture_obj(&mut self, path: &str) {
        let lower = path.to_ascii_lowercase();
        let mesh = if lower.ends_with(".3ds") {
            match std::fs::read(path) {
                Ok(bytes) => crate::mesh_io::parse_3ds(&bytes),
                Err(e) => {
                    self.history.push(format!("  ! furniture import: {e}"));
                    return;
                }
            }
        } else if lower.ends_with(".fbx") {
            match std::fs::read(path) {
                Ok(bytes) => crate::mesh_io::parse_fbx(&bytes),
                Err(e) => {
                    self.history.push(format!("  ! furniture import: {e}"));
                    return;
                }
            }
        } else {
            match std::fs::read_to_string(path) {
                Ok(t) => crate::mesh_io::parse_obj(&t),
                Err(e) => {
                    self.history.push(format!("  ! furniture import: {e}"));
                    return;
                }
            }
        };
        if mesh.tri_count() == 0 {
            self.history.push("  ! furniture import: no triangles found in the file".into());
            return;
        }
        let name = std::path::Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "furniture".into());
        let features_before = self.factory.model.features.len();
        self.snapshot_factory();
        let tris = mesh.tri_count();
        let verts = mesh.positions.len();
        let idx = self.factory.add_furniture_asset(name.clone(), mesh);
        // Drop it at the MODEL's centre, not world origin. Imported drawings live at their
        // DXF coordinates (e.g. X≈3619, Y≈956), so placing at (0,0,0) put furniture km away,
        // off-screen — it looked like the import "did nothing". Land it where the building is.
        let at = match self.factory.cached.bounds() {
            Some((mn, mx)) => glam::Vec3::new((mn[0] + mx[0]) * 0.5, (mn[1] + mx[1]) * 0.5, 0.0),
            None => glam::Vec3::ZERO,
        };
        self.factory.place_furniture(idx, at);
        self.factory.open = true;
        self.factory.fit();
        // Furniture is a mesh INSTANCE, not a CSG feature — so it never shows up in the
        // Union body count and can't be a cut target; record it so a "where did my import
        // go?" is answerable from the dump (asset idx, mesh size, live instance count).
        let detail = format!(
            "file={name} fmt={} mesh_tris={tris} mesh_verts={verts} asset_idx={idx} \
             furniture_insts={}",
            if lower.ends_with(".3ds") { "3ds" } else { "obj" },
            self.factory.furniture.len(),
        );
        self.factory_op_evt("import-mesh", "file", detail, features_before);
        self.history.push(format!("  furniture '{name}' imported ({tris} tris) and placed"));
    }

    /// Paint the 2D drawing on the ground plane as a reference underlay, projected to
    /// screen and drawn on a FOREGROUND layer so it reads THROUGH the solids — a plan
    /// hidden behind the model is useless. Every dobject goes through
    /// `cad_solid::geom_outlines`, the same flattener the build tools use, so what you see
    /// is exactly what they will consume. Muted blue = reference, not built geometry.
    fn paint_plan_underlay(&self, ui: &egui::Ui, rect: egui::Rect, mvp: &[f32; 16]) {
        if !self.factory.show_plan || self.doc.dobjects.is_empty() {
            return;
        }
        // Clipped to the viewport — a foreground layer otherwise spans the WHOLE window,
        // so projected plan lines would bleed into the 2D canvas on the left.
        let fg = ui
            .ctx()
            .layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("factory_plan_underlay"),
            ))
            .with_clip_rect(rect);
        let stroke = egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(120, 175, 225, 160));
        for d in &self.doc.dobjects {
            for path in cad_solid::geom_outlines(&d.geom) {
                for w in path.windows(2) {
                    let a = crate::factory::world_to_screen(glam::Vec3::new(w[0].x, w[0].y, 0.0), rect, mvp);
                    let b = crate::factory::world_to_screen(glam::Vec3::new(w[1].x, w[1].y, 0.0), rect, mvp);
                    if let (Some(a), Some(b)) = (a, b) {
                        fg.line_segment([a, b], stroke);
                    }
                }
            }
        }
    }

    /// The 3D Factory PROPERTIES panel — shown in the right-hand panel when something is
    /// selected. Every field is type-in editable (`DragValue`), and every edit is one
    /// undo step. Nothing shows when the selection is empty, so the panel is quiet until
    /// it has something to say.
    fn factory_properties_panel(&mut self, ui: &mut egui::Ui) {
        if !self.factory.has_any_selection() {
            ui.label(
                egui::RichText::new("Select an object to edit its properties.")
                    .small()
                    .weak(),
            );
            return;
        }
        ui.separator();

        // A selected FURNITURE instance: position, scale, rotation, colour, delete.
        if let Some(fi) = self.factory.sel_furniture {
            if let Some(inst) = self.factory.furniture.get(fi).copied() {
                let name = self
                    .factory
                    .furniture_lib
                    .get(inst.asset)
                    .map(|a| a.name.clone())
                    .unwrap_or_default();
                ui.label(egui::RichText::new(format!("Furniture · {name}")).strong());
                let mut pos = inst.pos;
                let mut scale = inst.scale;
                let mut rot = inst.rot;
                ui.label(egui::RichText::new("Position").small().weak());
                for (axis, lbl) in [(0usize, "X"), (1, "Y"), (2, "Z")] {
                    ui.horizontal(|ui| {
                        ui.add_sized([64.0, 18.0], egui::Label::new(egui::RichText::new(lbl).small().weak()));
                        let r = ui.add(egui::DragValue::new(&mut pos[axis]).speed(0.02).suffix(" m"));
                        if r.drag_started() || (r.changed() && !r.dragged()) { self.snapshot_factory(); }
                        if r.changed() { self.factory.furniture[fi].pos[axis] = pos[axis]; }
                    });
                }
                ui.horizontal(|ui| {
                    ui.add_sized([64.0, 18.0], egui::Label::new(egui::RichText::new("scale ×").small().weak()));
                    let r = ui.add(egui::DragValue::new(&mut scale).speed(0.01).range(0.01..=100.0));
                    if r.drag_started() || (r.changed() && !r.dragged()) { self.snapshot_factory(); }
                    if r.changed() { self.factory.furniture[fi].scale = scale; }
                });
                ui.label(egui::RichText::new("Rotation (°)").small().weak());
                for (axis, lbl) in [(0usize, "rot X"), (1, "rot Y"), (2, "rot Z")] {
                    ui.horizontal(|ui| {
                        ui.add_sized([64.0, 18.0], egui::Label::new(egui::RichText::new(lbl).small().weak()));
                        let r = ui.add(egui::DragValue::new(&mut rot[axis]).speed(1.0).suffix("°"));
                        if r.drag_started() || (r.changed() && !r.dragged()) { self.snapshot_factory(); }
                        if r.changed() { self.factory.furniture[fi].rot[axis] = rot[axis]; }
                    });
                }
                self.factory_color_section(ui);
                self.factory_delete_button(ui);
                return;
            }
        }

        // A single selected WALL: its own live height + thickness (in-place edits).
        if let Some(fid) = self.factory.selected_single() {
            if let Some(wi) = self.factory.wall_index(fid) {
                ui.label(egui::RichText::new("Wall").strong());
                let mut h = self.factory.walls[wi].height;
                let mut t = self.factory.walls[wi].thickness;
                ui.horizontal(|ui| {
                    ui.add_sized([64.0, 18.0], egui::Label::new(egui::RichText::new("height").small().weak()));
                    let r = ui.add(egui::DragValue::new(&mut h).speed(0.02).range(0.05..=100.0).suffix(" m"));
                    if r.drag_started() || (r.changed() && !r.dragged()) { self.snapshot_factory(); }
                    if r.changed() { self.factory.set_wall_height(fid, h); }
                });
                ui.horizontal(|ui| {
                    ui.add_sized([64.0, 18.0], egui::Label::new(egui::RichText::new("thickness").small().weak()));
                    let r = ui.add(egui::DragValue::new(&mut t).speed(0.01).range(0.02..=5.0).suffix(" m"));
                    if r.drag_started() || (r.changed() && !r.dragged()) { self.snapshot_factory(); }
                    if r.changed() { self.factory.set_wall_thickness(fid, t); }
                });
                self.factory_delete_button(ui);
                return;
            }
        }

        // A single selected SOLID: position + dimensions.
        if let Some((id, mut prim, origin)) = self.factory.selected_primitive() {
            ui.label(egui::RichText::new(prim.kind_label()).strong());

            ui.label(egui::RichText::new("Position").small().weak());
            for (axis, name) in [(0usize, "X"), (1, "Y"), (2, "Z")] {
                let mut v = origin[axis];
                ui.horizontal(|ui| {
                    ui.add_sized([64.0, 18.0], egui::Label::new(egui::RichText::new(name).small().weak()));
                    let r = ui.add(egui::DragValue::new(&mut v).speed(0.02).suffix(" m"));
                    if r.drag_started() || (r.changed() && !r.dragged()) { self.snapshot_factory(); }
                    if r.changed() { self.factory.set_feature_origin_axis(id, axis, v); }
                });
            }

            ui.label(egui::RichText::new("Dimensions").small().weak());
            // The dimension editor reports whether anything changed; snapshot on the first
            // change of an interaction only (a held drag keeps the same undo step).
            let before = prim;
            if crate::factory::primitive_dim_fields(ui, &mut prim) {
                if !self.factory.dim_edit_active {
                    self.snapshot_factory();
                    self.factory.dim_edit_active = true;
                }
                self.factory.set_feature_primitive(id, prim);
            } else if !ui.ctx().input(|i| i.pointer.any_down()) {
                // Interaction finished — the next edit starts a fresh undo step.
                self.factory.dim_edit_active = false;
            }
            let _ = before;

            // Uniform scale about the object's centre — a quick "make it bigger/smaller"
            // that scales every dimension at once (the fields above set exact sizes).
            ui.horizontal(|ui| {
                ui.add_sized([64.0, 18.0], egui::Label::new(egui::RichText::new("scale ×").small().weak()));
                if ui.small_button("−10%").clicked() { self.snapshot_factory(); self.factory.scale_selection(0.9); }
                if ui.small_button("+10%").clicked() { self.snapshot_factory(); self.factory.scale_selection(1.1); }
                if ui.small_button("×2").clicked() { self.snapshot_factory(); self.factory.scale_selection(2.0); }
                if ui.small_button("÷2").clicked() { self.snapshot_factory(); self.factory.scale_selection(0.5); }
            });

            // Rotation about the object's LOCAL axes (pitch/roll/spin) — same values the
            // rotation-ring gizmo writes. Degrees.
            if let Some(mut rot) = self.factory.feature_rotation(id) {
                ui.label(egui::RichText::new("Rotation (°)").small().weak());
                for (axis, lbl) in [(0usize, "pitch X"), (1, "roll Y"), (2, "spin Z")] {
                    ui.horizontal(|ui| {
                        ui.add_sized([64.0, 18.0], egui::Label::new(egui::RichText::new(lbl).small().weak()));
                        let r = ui.add(egui::DragValue::new(&mut rot[axis]).speed(1.0).suffix("°"));
                        if r.drag_started() || (r.changed() && !r.dragged()) { self.snapshot_factory(); }
                        if r.changed() {
                            self.factory.set_feature_rotation(id, axis, rot[axis]);
                            self.factory.recompute();
                        }
                    });
                }
            }

            self.factory_color_section(ui);
            self.factory_delete_button(ui);
            return;
        }

        // Multiple objects: no single dimension set — offer position nudge + delete.
        ui.label(egui::RichText::new(format!(
            "{} objects selected", self.factory.selection.len()
        )).strong());
        self.factory_delete_button(ui);
    }

    /// Delete-selected button + reminder that the Delete key does the same.
    fn factory_delete_button(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        if ui
            .button(egui::RichText::new("🗑 Delete selected").color(egui::Color32::from_rgb(240, 150, 150)))
            .on_hover_text("Remove the selected object(s). Shortcut: Delete key.")
            .clicked()
        {
            self.factory_delete_selection();
        }
    }

    /// Delete the current 3D selection — one undo step, then re-evaluate. Shared by the
    /// panel button and the Delete key.
    fn factory_delete_selection(&mut self) {
        // A selected furniture instance deletes on its own — it is not a CSG feature.
        if let Some(fi) = self.factory.sel_furniture {
            if fi < self.factory.furniture.len() {
                self.snapshot_factory();
                self.factory.furniture.remove(fi);
                self.factory.sel_furniture = None;
                self.history.push("  furniture deleted".into());
            }
            return;
        }
        if self.factory.selection.is_empty() {
            return;
        }
        let n = self.factory.selection.len();
        self.snapshot_factory();
        self.factory.erase_selection();
        self.factory.recompute();
        self.history.push(format!("  3D Factory: {n} object(s) deleted"));
        self.factory_note(format!("{n} deleted"));
    }

    /// The best closed outline in the current 2D selection, for a slab boundary.
    ///
    /// Reuses `cad_solid::geom_outlines` — the SAME flattener promotion uses — so a
    /// rectangle drawn with the polyline tool, a `rectangle`, or an imported plan's
    /// closed polyline all work identically. Picks the LARGEST closed path, since a room
    /// drawn with an inner detail should floor the room, not the detail.
    ///
    /// A wall's own footprint counts too: a room promoted to 3D walls can be floored
    /// without re-selecting the 2D geometry it came from.
    fn slab_outline_from_selection(&self) -> Option<Vec<glam::Vec2>> {
        let mut best: Option<(f32, Vec<glam::Vec2>)> = None;
        let mut consider = |path: Vec<glam::Vec2>| {
            if path.len() < 4 {
                return; // a triangle is the smallest ring worth flooring
            }
            let closed = (path[path.len() - 1] - path[0]).length() < 1e-3;
            if !closed {
                return;
            }
            let a = polygon_area(&path).abs();
            if a > 1e-6 && best.as_ref().is_none_or(|(ba, _)| a > *ba) {
                best = Some((a, path));
            }
        };
        for &i in &self.selection {
            let Some(g) = self.doc.dobjects.get(i).map(|d| &d.geom) else { continue };
            match g {
                Geom::Wall(w) => {
                    let fp: Vec<glam::Vec2> = w
                        .centerline_polyline(16)
                        .iter()
                        .map(|p| glam::Vec2::new(p.x as f32, p.y as f32))
                        .collect();
                    consider(fp);
                }
                other => {
                    for path in cad_solid::geom_outlines(other) {
                        consider(path);
                    }
                }
            }
        }
        best.map(|(_, p)| p)
    }

    /// Reset every piece of **doc-relative** interactive state.
    ///
    /// Swapping `self.doc` (enter/leave a sketch) instantly invalidates anything holding
    /// an INDEX into the old document — `selection`, `pre_op_selection`, `selection_prev`,
    /// a half-finished fillet's first pick, a trim basket, a grip drag. The app has ~20
    /// unguarded `self.doc.dobjects[i]` sites, so a stale index is a **panic**, not a
    /// glitch. That was the "Draw on this face" crash: the swap left the seeded drawing's
    /// selection pointing into a document that was no longer there.
    ///
    /// The app has no File>New reset to reuse, so this is the single place that knows the
    /// full list. **If you add a `*_state` field to `CadApp`, add it here too.**
    fn factory_reset_doc_state(&mut self) {
        // --- baskets / caches holding dobject INDICES ---
        // This list is the EXHAUSTIVE set of `Option<usize>` / `Vec<usize>` fields on
        // CadApp that index `doc.dobjects`. `selected` is the easy one to miss: it is
        // chained with `selection` when drawing (`selection.iter().chain(self.selected)`),
        // so a stale `selected` panics the canvas on its own.
        self.selection.clear();
        self.selection_prev.clear();
        self.pre_op_selection.clear();
        self.aci_pick_many.clear();
        self.selected = None;
        self.hatch_last_idx = None;
        self.grip_drag = None;
        // command-internal-undo baselines (depth/count, not indices — but they describe
        // the parked document, so they are meaningless against the new one)
        self.cmd_undo_base = None;
        self.cmd_base_objs = None;
        // recorder press-state (holds a hit index + a selection snapshot)
        self.dbg_press_hit = None;
        self.dbg_press_sel.clear();
        // --- in-progress draw buffers ---
        self.tool = Tool::None;
        self.pending.clear();
        self.pending_bulges.clear();
        self.pending_widths.clear();
        // --- selection session ---
        self.select_mode = SelectMode::Off;
        self.select_remove_mode = false;
        // --- every modify / inquiry state machine ---
        self.move_state = MoveState::Off;
        self.copy_state = CopyState::Off;
        self.rotate_state = RotateState::Off;
        self.scale_state = ScaleState::Off;
        self.mirror_state = MirrorState::Off;
        self.matchprops_state = MatchPropsState::Off;
        self.paste_state = PasteState::Off;
        self.pedit_state = PeditState::Off;
        self.offset_state = OffsetState::Off;
        self.dist_state = DistState::Off;
        self.lengthen_state = LengthenState::Off;
        self.break_state = BreakState::Off;
        self.align_state = AlignState::Off;
        self.stretch_state = StretchState::Off;
        self.fillet_state = FilletState::Off;
        self.chamfer_state = ChamferState::Off;
        self.trim_state = TrimState::Off;
        self.extend_state = ExtendState::Off;
        self.insert_state = InsertState::Off;
        self.block_def_state = BlockDefState::Off;
        // --- drafts + flows ---
        self.text_draft = TextDraftState::Off;
        self.dim_draft = DimDraftState::Off;
        self.cmd_flow = None;
        self.zoom_state = ZoomState::Off;
        self.var_set_pending = None;

        // --- DERIVED CACHES KEYED TO THE OLD DOCUMENT ---
        // This is the group that actually caused the "Draw on this face" crash, and it
        // is NOT about selection at all: `index` (the UniformGrid) stores dobject
        // indices. The canvas culls through it (`candidates` → `doc.dobjects[i]`), so a
        // grid built from the model-space doc fed index 0 into an empty sketch doc:
        //   app.rs — `let e = &self.doc.dobjects[i];`
        //   panic: index out of bounds: the len is 0 but the index is 0
        //
        // The field list below mirrors the app's own `clear_all()` ("one-stop wipe
        // everything geometry-related") MINUS its `doc.dobjects.clear()` — we are
        // swapping a document in, not erasing one. **Keep these two in sync.**
        self.index = None;
        self.index_dirty = true;
        self.index_label.clear();
        self.intersections.clear();
        self.last_intersect_label.clear();
        self.snap_override = None;
        self.blockdiff_overlay = None;
        self.param_name_dialog = None;
        self.block_task_rec = None;
        self.gpu_dirty = true; // the GPU renderer caches vertex data per dobject
    }

    /// Enter a sketch on `frame`: create the sketch and **swap the app's active document
    /// to it**. From this moment every 2D tool — draw, fillet (R/T/M/P), trim, extend,
    /// offset, chamfer, break, the command line, snaps, layers — operates ON THE PLANE,
    /// complete and unchanged, because they all only know `self.doc`. Nothing is
    /// reimplemented. This is the point of 3D_Factory.
    ///
    /// `undo_stack`/`redo_stack` are `Vec<Document>` snapshots, so they are parked with
    /// the model-space doc and the sketch starts with a clean undo history — otherwise an
    /// undo in the sketch would restore a model-space document over it.
    /// Do two frames lie on the SAME plane (parallel normals, and one origin sits on the
    /// other's plane)? Used to reopen the existing sketch when a face on that plane is picked
    /// again, instead of stacking a new empty sketch each time.
    fn frames_coplanar(a: &cad_solid::Frame, b: &cad_solid::Frame) -> bool {
        let (na, nb) = (a.normal(), b.normal());
        na.dot(nb).abs() > 0.999 && (b.origin - a.origin).dot(na).abs() < 0.05
    }

    /// Bounding box (in the 2D canvas's coordinate system) of the projected face reference,
    /// or `None` if there is nothing to frame.
    fn sketch_ref_bbox(edges: &[[glam::Vec2; 2]]) -> Option<(Vec2, Vec2)> {
        if edges.is_empty() {
            return None;
        }
        let (mut mnx, mut mny, mut mxx, mut mxy) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for e in edges {
            for p in e {
                mnx = mnx.min(p.x as f64);
                mny = mny.min(p.y as f64);
                mxx = mxx.max(p.x as f64);
                mxy = mxy.max(p.y as f64);
            }
        }
        Some((Vec2::new(mnx, mny), Vec2::new(mxx, mxy)))
    }

    fn factory_enter_sketch(&mut self, frame: cad_solid::Frame) {
        if self.factory.session.is_some() {
            self.factory_exit_sketch();
        }
        // REOPEN an existing sketch on this same plane rather than starting a blank new one,
        // so returning to a face shows the work already drawn there — otherwise every visit
        // makes a fresh empty sketch and the previous drawing seems to vanish.
        let idx = match self
            .factory
            .model
            .sketches
            .iter()
            .position(|sk| Self::frames_coplanar(&sk.frame, &frame))
        {
            Some(i) => i,
            None => {
                self.factory.model.sketches.push(cad_solid::Sketch::new(frame));
                self.factory.model.sketches.len() - 1
            }
        };
        // Project the 3D object onto THIS sketch's plane so the 2D canvas shows it as a
        // reference (a "2D view of the object") rather than a blank void.
        self.factory.sketch_ref =
            self.factory.frame_reference_edges(&self.factory.model.sketches[idx].frame);

        let sketch_doc = std::mem::take(&mut self.factory.model.sketches[idx].doc);
        let saved_doc = std::mem::replace(&mut self.doc, sketch_doc);
        let saved_undo = std::mem::take(&mut self.undo_stack);
        let saved_redo = std::mem::take(&mut self.redo_stack);
        self.factory.session = Some(crate::factory::SketchSession {
            idx,
            saved_doc,
            saved_undo,
            saved_redo,
        });
        // land in a clean drafting state on the new plane. MUST run after the swap:
        // every index-holding field still points into the model-space doc we just
        // parked, and the app panics on a stale `doc.dobjects[i]`.
        self.factory_reset_doc_state();
        // Frame the projected object (the sketch starts empty, so `zoom_extents` has nothing
        // to fit) — so you land looking straight at the face's 2D view, not an empty void.
        if let Some((mn, mx)) = Self::sketch_ref_bbox(&self.factory.sketch_ref) {
            self.zoom_fit_bbox(mn, mx, 0.8);
        } else {
            self.zoom_extents();
        }
        self.set_prompt(
            "3D Factory — drafting on the picked plane. FULL 2D toolset (try: f → r → 10). \
             Finish in the 3D Factory panel.",
        );
    }

    /// Close the sketch: put the drawn document back into the model and restore the
    /// model-space document + its undo history.
    fn factory_exit_sketch(&mut self) {
        self.factory.sketch_ref.clear();
        if let Some(s) = self.factory.session.take() {
            let sketch_doc = std::mem::replace(&mut self.doc, s.saved_doc);
            if let Some(sk) = self.factory.model.sketches.get_mut(s.idx) {
                sk.doc = sketch_doc;
            }
            self.undo_stack = s.saved_undo;
            self.redo_stack = s.saved_redo;
            // same hazard in reverse: sketch-relative indices must not survive into
            // the model-space document.
            self.factory_reset_doc_state();
            self.clear_prompt();
            self.zoom_extents();
        }
    }

    /// Closed loops in a document, in its (u,v). Only closed shapes (circles, closed
    /// polylines, rectangles) can become a solid; open lines are ignored.
    fn closed_loops_of(doc: &cad_kernel::Document) -> Vec<Vec<glam::Vec2>> {
        let mut out = Vec::new();
        for d in &doc.dobjects {
            for path in cad_solid::geom_outlines(&d.geom) {
                if path.len() >= 4 && (path[0] - path[path.len() - 1]).length() < 1e-3 {
                    out.push(path);
                }
            }
        }
        out
    }

    /// Pick a GROUND-PLANE 2D object from a click in the 3D view — so plan geometry shown in
    /// 3D can be selected there and fed to the extrude / cut tools. Prefers the smallest
    /// closed shape CONTAINING the click; else the nearest line within a small tolerance.
    fn factory_pick_ground_dobject(
        &self, pos: egui::Pos2, rect: egui::Rect, mvp: &[f32; 16],
    ) -> Option<usize> {
        let w = self.factory.cursor_on_plane(pos, rect, mvp)?;
        let p = glam::Vec2::new(w.x, w.y);
        let mut best_inside: Option<(f32, usize)> = None;
        let mut best_near: Option<(f32, usize)> = None;
        for (i, d) in self.doc.dobjects.iter().enumerate() {
            for path in cad_solid::geom_outlines(&d.geom) {
                let closed = path.len() >= 4 && (path[0] - path[path.len() - 1]).length() < 1e-3;
                if closed {
                    // even–odd point-in-polygon
                    let (mut inside, n) = (false, path.len());
                    let mut j = n - 1;
                    for k in 0..n {
                        let (a, b) = (path[k], path[j]);
                        if (a.y > p.y) != (b.y > p.y)
                            && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x
                        {
                            inside = !inside;
                        }
                        j = k;
                    }
                    if inside {
                        let mut a2 = 0.0;
                        for k in 0..n {
                            let q = path[(k + 1) % n];
                            a2 += path[k].x * q.y - q.x * path[k].y;
                        }
                        let area = a2.abs() * 0.5;
                        if best_inside.map_or(true, |(ba, _)| area < ba) {
                            best_inside = Some((area, i));
                        }
                    }
                }
                for s in path.windows(2) {
                    let (a, b) = (s[0], s[1]);
                    let ab = b - a;
                    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
                    let dist = (a + ab * t - p).length();
                    if best_near.map_or(true, |(bd, _)| dist < bd) {
                        best_near = Some((dist, i));
                    }
                }
            }
        }
        if let Some((_, i)) = best_inside {
            return Some(i);
        }
        best_near.filter(|(d, _)| *d < 0.3).map(|(_, i)| i)
    }

    /// Closed loops among the CURRENTLY SELECTED 2D objects, in world XY — so you can select
    /// a shape on the drawing and extrude/cut it without any face sketch.
    fn selected_closed_loops(&self) -> Vec<Vec<glam::Vec2>> {
        let mut out = Vec::new();
        for &i in &self.selection {
            if let Some(d) = self.doc.dobjects.get(i) {
                for path in cad_solid::geom_outlines(&d.geom) {
                    if path.len() >= 4 && (path[0] - path[path.len() - 1]).length() < 1e-3 {
                        out.push(path);
                    }
                }
            }
        }
        out
    }

    /// What the extrude / cut tools act on, as `(frame, closed loops, finished-sketch index,
    /// is-selection)`. Priority:
    ///   1. the face sketch you are ACTIVELY drafting (loops from live `self.doc`),
    ///   2. the current 2D SELECTION — extruded flat on the active ground plane,
    ///   3. the most recent FINISHED face sketch that still holds a closed shape.
    /// `None` when nothing anywhere holds a closed shape.
    fn factory_resolve_extrude(
        &self,
    ) -> Option<(cad_solid::Frame, Vec<Vec<glam::Vec2>>, Option<usize>, bool)> {
        if let Some(session) = self.factory.session.as_ref() {
            let frame = self.factory.model.sketches.get(session.idx)?.frame;
            let loops = Self::closed_loops_of(&self.doc);
            return (!loops.is_empty()).then_some((frame, loops, None, false));
        }
        // A 2D selection → extrude on the active ground plane (u=X, v=Y so world XY maps 1:1).
        if !self.selection.is_empty() {
            let loops = self.selected_closed_loops();
            if !loops.is_empty() {
                let z = self.factory.active_base_z();
                let frame = cad_solid::Frame {
                    origin: glam::Vec3::new(0.0, 0.0, z),
                    u: glam::Vec3::X,
                    v: glam::Vec3::Y,
                };
                return Some((frame, loops, None, true));
            }
        }
        for (i, sk) in self.factory.model.sketches.iter().enumerate().rev() {
            let loops = Self::closed_loops_of(&sk.doc);
            if !loops.is_empty() {
                return Some((sk.frame, loops, Some(i), false));
            }
        }
        None
    }

    /// Consume the drawn shape after an extrude / cut (unless "keep shape" is on, or it came
    /// from the 2D selection — a selected drawing is never deleted). Clears the live sketch
    /// and exits it, or clears the finished sketch's doc.
    fn factory_consume_sketch(&mut self, finished_idx: Option<usize>, is_selection: bool) {
        if self.factory.keep_sketch || is_selection {
            return;
        }
        match finished_idx {
            None => {
                self.doc.dobjects.clear();
                self.factory_exit_sketch();
            }
            Some(i) => {
                if let Some(sk) = self.factory.model.sketches.get_mut(i) {
                    sk.doc.dobjects.clear();
                }
            }
        }
    }

    /// EXTRUDE the shapes drawn on the current face into solids that rise `element_height`
    /// along the face's outward normal. `furniture` only changes the tint/label — the solid
    /// is a normal movable feature either way; it NEVER cuts the building. Consumes the
    /// sketch and returns to the model view. Returns how many solids were made.
    fn factory_extrude_sketch(&mut self, furniture: bool) -> usize {
        let Some((frame, loops, fin_idx, is_sel)) = self.factory_resolve_extrude() else {
            self.factory.status =
                "select a closed shape, or draw one on a face (right-click a face → Draw on this face), then Extrude".into();
            return 0;
        };
        let source = if is_sel { "2d-selection" }
            else if fin_idx.is_some() { "finished-sketch" }
            else { "active-face-sketch" };
        let features_before = self.factory.model.features.len();
        let n_loops = loops.len();
        self.snapshot_factory();
        let h = self.factory.element_height.max(0.02);
        let plane = cad_solid::Plane::from_basis(frame.origin, frame.u, frame.v);
        let colour = if furniture { [0.60, 0.62, 0.70] } else { [0.72, 0.66, 0.52] };
        let mut made = 0;
        let mut last = None;
        for pts in loops {
            if let Ok((profile, centre, w, d)) = self.factory.model.add_profile(&pts) {
                let placement = cad_solid::Placement { u: centre.x, v: centre.y, lift: 0.0, spin_deg: 0.0, pitch_deg: 0.0, roll_deg: 0.0 };
                let id = self.factory.model.push(
                    cad_solid::BoolOp::Union, plane, placement,
                    cad_solid::Primitive::Extrusion { profile, h, w, d },
                );
                self.factory.feature_color.insert(id, colour);
                last = Some(id);
                made += 1;
            }
        }
        if made == 0 {
            self.undo_stack.pop();
            self.factory.status = "shapes could not be extruded (degenerate / self-crossing)".into();
            return 0;
        }
        let kind = if furniture { "furniture" } else { "element" };
        self.factory_consume_sketch(fin_idx, is_sel);
        // Always SELECT the new solid (and clear any furniture selection) so it can be moved,
        // recoloured, or Deleted straight away — otherwise the just-made piece felt stuck.
        if let Some(id) = last {
            self.factory.sel_furniture = None;
            self.factory.selection = vec![id];
        }
        self.factory.recompute();
        let detail = format!(
            "furniture={furniture} height={h:.3} loops={n_loops} made={made} new_feat={} \
             plane_origin=({:.2},{:.2},{:.2})",
            last.map(|id| format!("#{id}")).unwrap_or_else(|| "none".into()),
            frame.origin.x, frame.origin.y, frame.origin.z,
        );
        self.factory_op_evt(if furniture { "furniture-extrude" } else { "extrude" },
            source, detail, features_before);
        self.factory.status = if self.factory.keep_sketch {
            format!("{made} {kind} solid(s) extruded — shape kept")
        } else if is_sel {
            format!("{made} {kind} solid(s) extruded {h:.2} m from the selected shape")
        } else {
            format!("{made} {kind} solid(s) extruded {h:.2} m from the face")
        };
        made
    }

    /// CUT the shapes drawn on the current face into the solid that face belongs to. With
    /// `through`, the cut punches all the way through (a window/door); otherwise it stops at
    /// `element_height` depth (a recess / niche / blind pocket). The cut is a Difference
    /// relocated to sit right after the target solid so the group-based eval subtracts it
    /// from THAT body only. Returns count.
    fn factory_cut_sketch(&mut self, through: bool) -> usize {
        let Some((frame, loops, fin_idx, is_sel)) = self.factory_resolve_extrude() else {
            self.factory.status =
                "select a closed shape, or draw one on a face, then Cut".into();
            return 0;
        };
        let source = if is_sel { "2d-selection" }
            else if fin_idx.is_some() { "finished-sketch" }
            else { "active-face-sketch" };
        let features_before = self.factory.model.features.len();
        let n_loops = loops.len();
        // The solid to cut: the SMALLEST Union feature whose box contains a point UNDER the
        // shape (its first loop's centre, mapped to the plane) — works for a face OR a 2D
        // selection sitting over a building.
        let o = {
            let l = &loops[0];
            let c = l.iter().copied().fold(glam::Vec2::ZERO, |a, p| a + p) / (l.len().max(1) as f32);
            frame.from_uv(c)
        };
        let mut target: Option<(usize, f32)> = None;
        for (i, f) in self.factory.model.features.iter().enumerate() {
            if f.op != cad_solid::BoolOp::Union {
                continue;
            }
            let (mn, mx) = f.world_aabb();
            let inside = o.x >= mn.x - 0.1 && o.x <= mx.x + 0.1
                && o.y >= mn.y - 0.1 && o.y <= mx.y + 0.1
                && o.z >= mn.z - 0.1 && o.z <= mx.z + 0.1;
            if inside {
                let vol = (mx.x - mn.x).max(0.01) * (mx.y - mn.y).max(0.01) * (mx.z - mn.z).max(0.01);
                if target.map_or(true, |(_, v)| vol < v) {
                    target = Some((i, vol));
                }
            }
        }
        let Some((tidx, _)) = target else {
            self.factory.status = "no solid under this face to cut".into();
            return 0;
        };
        let target_id = self.factory.model.features[tidx].id;
        let (mn, mx) = self.factory.model.features[tidx].world_aabb();

        // ---- Direction: cut INWARD only, never both sides ---------------------------
        // Inward = INTO the solid. For a picked FACE, `pick_face` returns an OUTWARD normal,
        // so inward is simply −n — robust even when the target body is a thin sliver (where a
        // centroid test is unstable because the centroid sits almost ON the face). For a 2D
        // GROUND selection the plane normal is world +Z, so there orient by the target
        // centroid (the solid sits below/around the plane).
        const EPS: f32 = 0.01;
        let n = frame.u.cross(frame.v).normalize_or_zero();
        let center = (mn + mx) * 0.5;
        let inward = if is_sel {
            if n.dot(center - frame.origin) > 0.0 { n } else { -n }
        } else {
            -n
        };

        // ---- Depth + which bodies to cut -------------------------------------------
        // Ray-march EVERY Union body along the cut axis. THROUGH must open the FULL wall
        // thickness from BOTH faces: depending on which surface you picked, a one-sided cut
        // leaves the opposite skin ("visible inside, not outside" — the reported symptom). So
        // measure how far solid runs OUTWARD (−inward) and INWARD (+inward) from the drawn
        // face, each bounded by ITS OWN gap (so the wall across the room is never reached),
        // and span the cutter across the whole run + a margin on each face. RECESS stays a
        // one-sided blind pocket, capped so it can never break through.
        const MARGIN: f32 = 0.1;
        let want = self.factory.element_height.max(0.02);
        let (in_depth, _in_ids) = self.assembly_span(o, inward);
        let s_in = if inward.dot(n) > 0.0 { 1.0_f32 } else { -1.0 }; // sign of inward along +Z(=n)
        // First decide how far the cutter reaches on each face → lift/h in plane-local Z.
        let (lift, h, out_depth): (f32, f32, f32) = if through {
            let (out_depth, _out_ids) = self.assembly_span(o, -inward);
            let zeta_in = s_in * (in_depth + MARGIN);
            let zeta_out = -s_in * (out_depth + MARGIN);
            let (lo, hi) = (zeta_in.min(zeta_out), zeta_in.max(zeta_out));
            (lo, hi - lo, out_depth)
        } else {
            // recess: blind pocket from the picked face inward by `want` (never through).
            let wall = (in_depth - EPS).max(EPS);
            let d = want.min(wall);
            let (lift, h) = if s_in > 0.0 { (-EPS, d + EPS) } else { (-d, d + EPS) };
            (lift, h, 0.0)
        };
        // Which bodies to cut: EVERY Union body whose world AABB overlaps the cutter's swept
        // box. A single probe ray misses bodies the opening actually passes through (the
        // reported bug — the exterior shell was a separate body the ray never touched). The
        // swept box is gap-bounded (in_depth/out_depth), so it stays local to this wall and
        // never reaches the wall across the room; a Difference that doesn't touch a body is a
        // harmless no-op, so over-selecting is safe.
        let mut bmin = glam::Vec3::splat(f32::INFINITY);
        let mut bmax = glam::Vec3::splat(f32::NEG_INFINITY);
        for lp in &loops {
            for &p in lp {
                let w = frame.from_uv(p);
                for z in [lift, lift + h] {
                    let q = w + n * z;
                    bmin = bmin.min(q);
                    bmax = bmax.max(q);
                }
            }
        }
        let pad = 0.05;
        let mut targets: Vec<u32> = Vec::new();
        for f in &self.factory.model.features {
            if f.op != cad_solid::BoolOp::Union { continue; }
            let (amn, amx) = f.world_aabb();
            if amn.x <= bmax.x + pad && amx.x >= bmin.x - pad
                && amn.y <= bmax.y + pad && amx.y >= bmin.y - pad
                && amn.z <= bmax.z + pad && amx.z >= bmin.z - pad
            {
                targets.push(f.id);
            }
        }
        if targets.is_empty() { targets.push(target_id); }
        self.snapshot_factory();
        let plane = cad_solid::Plane::from_basis(frame.origin, frame.u, frame.v);
        let mut made = 0;
        for pts in loops {
            if let Ok((profile, centre, w, d)) = self.factory.model.add_profile(&pts) {
                // One Difference per target body, each relocated to sit right AFTER its body
                // so the group-based eval subtracts it from THAT body. Re-find the body by id
                // every time, because each insert shifts the indices of the ones after it.
                for &tid in &targets {
                    let placement = cad_solid::Placement { u: centre.x, v: centre.y, lift, spin_deg: 0.0, pitch_deg: 0.0, roll_deg: 0.0 };
                    self.factory.model.push(
                        cad_solid::BoolOp::Difference, plane, placement,
                        cad_solid::Primitive::Extrusion { profile, h, w, d },
                    );
                    if let Some(diff) = self.factory.model.features.pop() {
                        match self.factory.model.features.iter().position(|f| f.id == tid) {
                            Some(ti) => self.factory.model.features.insert(ti + 1, diff),
                            None => self.factory.model.features.push(diff),
                        }
                    }
                }
                made += 1;
            }
        }
        if made == 0 {
            self.undo_stack.pop();
            self.factory.status = "shapes could not be cut (degenerate / self-crossing)".into();
            return 0;
        }
        let what = if through { "opening(s) cut through" } else { "recess(es) cut" };
        self.factory_consume_sketch(fin_idx, is_sel);
        self.factory.recompute();
        let detail = format!(
            "through={through} primary=#{target_id} targets={targets:?} \
             probe=({:.2},{:.2},{:.2}) normal=({:.2},{:.2},{:.2}) inward=({:.2},{:.2},{:.2}) \
             in_depth={in_depth:.3} out_depth={out_depth:.3} lift={:.3} h={:.3} loops={n_loops} bodies_cut={} made={made}",
            o.x, o.y, o.z, n.x, n.y, n.z, inward.x, inward.y, inward.z,
            lift, h, targets.len(),
        );
        self.factory_op_evt(if through { "cut-through" } else { "recess" }, source, detail, features_before);
        self.factory.status = if self.factory.keep_sketch {
            format!("{made} {what} the solid — shape kept")
        } else {
            format!("{made} {what} the solid")
        };
        made
    }

    /// Emit a `FactoryOp` recorder event stamped with the current model size (features,
    /// Union bodies, triangles). `features_before` is captured by the caller before the
    /// op ran. No-op unless recording — this is the "record what's going on in 3D" tap.
    fn factory_op_evt(&mut self, op: &str, source: &str, detail: String, features_before: usize) {
        if !self.dbg.recording { return; }
        let features_after = self.factory.model.features.len();
        let bodies = self.factory.model.features.iter()
            .filter(|f| f.op == cad_solid::BoolOp::Union).count();
        let tris = self.factory.cached.positions.len() / 3;
        // PORT NOTE: upstream added a bespoke `DbgEvent::FactoryOp`. Not re-added —
        // `dbg_recorder.rs` is SHARED and churns upstream, so a custom variant there
        // is permanent merge-conflict surface. `Note` carries the same fields.
        crate::dbg_event!(self, crate::dbg_recorder::DbgEvent::Note {
            message: format!(
                "3D {op} [{source}] {detail} | features {features_before}->{features_after},                  bodies {bodies}, tris {tris}"),
        });
    }

    /// Ray-march EVERY Union body from `origin` along `dir` and return `(depth, body_ids)` —
    /// how far solid material runs before the first big interior gap (`GAP`), plus the ids of
    /// every body in that run. Called once per direction (inward and outward) so a THROUGH
    /// cut spans the whole local wall assembly regardless of which face was picked, while the
    /// per-side gap keeps it from reaching the wall across the room. Reuses the kernel's
    /// `ray_triangle`, the same primitive the 3D picker uses.
    fn assembly_span(&self, origin: glam::Vec3, dir: glam::Vec3) -> (f32, Vec<u32>) {
        const GAP: f32 = 0.4;     // an empty span bigger than this = the room → stop
        let start = origin + dir * 1e-3;
        // Every surface crossing along the ray, tagged with the body it belongs to.
        let mut hits: Vec<(f32, u32)> = Vec::new();
        for f in &self.factory.model.features {
            if f.op != cad_solid::BoolOp::Union { continue; }
            let tris = self.factory.model.feature_world_positions(f);
            for c in tris.chunks_exact(3) {
                let (a, b, cc) = (glam::Vec3::from(c[0]), glam::Vec3::from(c[1]), glam::Vec3::from(c[2]));
                if let Some(t) = cad_solid::ray_triangle(start, dir, a, b, cc) {
                    if t > 1e-4 { hits.push((t, f.id)); }
                }
            }
        }
        hits.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        // Walk from the face outward; a gap larger than GAP means we have left the assembly.
        let mut depth = 0.0_f32;
        let mut prev = 0.0_f32;
        let mut ids: Vec<u32> = Vec::new();
        for (t, id) in hits {
            if t - prev > GAP { break; }
            prev = t;
            depth = t;
            if !ids.contains(&id) { ids.push(id); }
        }
        (depth, ids)
    }

    /// DRAW3D dialog — the controllers for the primitive being created.
    ///
    /// The dialog OWNS its parameters (`factory.draw3d`) and nothing touches the model
    /// until **Create** is pressed: csgrs walks a BSP per boolean, so re-evaluating on
    /// every keystroke is the known lag source. Segment/stack counts are surfaced as
    /// first-class "accuracy" controllers, not hidden constants.
    fn render_draw3d_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dlg) = self.factory.draw3d.clone() else { return };

        // ── EDIT vs CREATE ───────────────────────────────────────────────
        // Exactly one solid selected → the SAME controllers edit THAT solid live: the
        // dialog loads its real dimensions and every tweak flows back to the feature.
        // `Create` stays available (it always makes a NEW independent solid), so there
        // is no mode to get stuck in — the fields simply mirror "the current solid"
        // when one is picked, and act as the template for Create when none is.
        // An Extrusion is deliberately NOT bindable: its shape lives in the shared profile
        // table, not in these controllers, so binding it would let a slider rewrite a
        // building outline into a Box. Selecting one simply leaves the dialog as a
        // template for Create.
        let edit_id: Option<u32> = match self.factory.selection.as_slice() {
            [only] => self
                .factory
                .model
                .features
                .iter()
                .find(|f| f.id == *only)
                .filter(|f| !matches!(f.primitive, cad_solid::Primitive::Extrusion { .. }))
                .map(|f| f.id),
            _ => None,
        };
        if let Some(id) = edit_id {
            // Load the picked solid's dimensions only when the binding CHANGES — never
            // every frame, or it would stomp the edits the user is making right now.
            if self.factory.draw3d_edit != Some(id) {
                if let Some(f) = self.factory.model.features.iter().find(|f| f.id == id) {
                    dlg.load_from(&f.primitive);
                    self.factory.draw3d_edit = Some(id);
                }
            }
        } else {
            self.factory.draw3d_edit = None;
        }

        let mut open = true;      // the window's own ✕
        let mut close_btn = false; // our Close button (separate: egui holds `open`)
        let mut create = false;
        let changed = std::cell::Cell::new(false); // did any dimension control change this frame?
        let title = match edit_id {
            Some(id) => format!("{}  {} · editing #{id}", dlg.kind.icon(), dlg.kind.label()),
            None => format!("{}  {}", dlg.kind.icon(), dlg.kind.label()),
        };
        egui::Window::new(title)
            .id(egui::Id::new("draw3d_dialog")) // stable id ⇒ the window keeps its place when the title changes
            .open(&mut open)
            .resizable(false)
            .default_width(320.0)
            .show(ctx, |ui| {
                // ── the shape's own controllers ─────────────────────────────
                egui::Grid::new("draw3d_params").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    // Every dimension is a SLIDER (drag for a feel of the size) paired with
                    // a DragValue (type any value, unbounded past the 20 m drag range) — the
                    // same control the Hatch dialog uses. One helper ⇒ every primitive's
                    // L/W/H/radius gets the slider, which is what "all these dialogs" means.
                    let mut len = |ui: &mut egui::Ui, label: &str, v: &mut f32, min: f32| {
                        ui.label(label);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().slider_width = 132.0;
                            let s = ui.add(egui::Slider::new(v, min..=20.0).show_value(false));
                            let d = ui.add(egui::DragValue::new(v).speed(0.05).range(min..=1e4).suffix(" m"));
                            if s.changed() || d.changed() { changed.set(true); }
                        });
                        ui.end_row();
                    };
                    match dlg.kind {
                        crate::factory::Draw3dKind::Box => {
                            len(ui, "width", &mut dlg.w, 0.001);
                            len(ui, "depth", &mut dlg.d, 0.001);
                            len(ui, "height", &mut dlg.h, 0.001);
                        }
                        crate::factory::Draw3dKind::Sphere => len(ui, "radius", &mut dlg.r, 0.001),
                        crate::factory::Draw3dKind::Cylinder => {
                            len(ui, "radius", &mut dlg.r, 0.001);
                            len(ui, "height", &mut dlg.h, 0.001);
                        }
                        crate::factory::Draw3dKind::Cone => {
                            len(ui, "bottom radius", &mut dlg.r, 0.001);
                            len(ui, "top radius", &mut dlg.r_top, 0.0);
                            len(ui, "height", &mut dlg.h, 0.001);
                        }
                        crate::factory::Draw3dKind::Prism | crate::factory::Draw3dKind::Pyramid => {
                            len(ui, "radius", &mut dlg.r, 0.001);
                            len(ui, "height", &mut dlg.h, 0.001);
                        }
                        crate::factory::Draw3dKind::Capsule => {
                            len(ui, "radius", &mut dlg.r, 0.001);
                            len(ui, "length (barrel)", &mut dlg.h, 0.0);
                        }
                        crate::factory::Draw3dKind::Torus => {
                            len(ui, "major radius (ring)", &mut dlg.major_r, 0.001);
                            len(ui, "minor radius (tube)", &mut dlg.minor_r, 0.001);
                        }
                        crate::factory::Draw3dKind::Tube => {
                            len(ui, "outer radius", &mut dlg.r, 0.001);
                            len(ui, "inner radius", &mut dlg.r_inner, 0.0);
                            len(ui, "height", &mut dlg.h, 0.001);
                        }
                        crate::factory::Draw3dKind::Ellipsoid => {
                            len(ui, "radius X", &mut dlg.rx, 0.001);
                            len(ui, "radius Y", &mut dlg.ry, 0.001);
                            len(ui, "radius Z", &mut dlg.rz, 0.001);
                        }
                    }
                });

                // ── accuracy controllers (tessellation) ─────────────────────
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Accuracy — tessellation")
                        .small()
                        .color(egui::Color32::from_rgb(150, 165, 185)),
                );
                egui::Grid::new("draw3d_tess").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    let mut cnt = |ui: &mut egui::Ui, label: &str, v: &mut u32, min: u32| {
                        ui.label(label);
                        if ui.add(egui::DragValue::new(v).speed(1.0).range(min..=512)).changed() {
                            changed.set(true);
                        }
                        ui.end_row();
                    };
                    use crate::factory::Draw3dKind as K;
                    match dlg.kind {
                        K::Box => {
                            ui.label(egui::RichText::new("(flat faces — none)").small().weak());
                            ui.end_row();
                        }
                        K::Sphere | K::Capsule | K::Ellipsoid => {
                            cnt(ui, "segments (longitude)", &mut dlg.segments, 3);
                            cnt(ui, "stacks (latitude)", &mut dlg.stacks, 2);
                        }
                        K::Cylinder | K::Cone | K::Tube => {
                            cnt(ui, "radial segments", &mut dlg.segments, 3);
                        }
                        K::Prism | K::Pyramid => {
                            cnt(ui, "sides", &mut dlg.sides, 3);
                        }
                        K::Torus => {
                            cnt(ui, "major segments", &mut dlg.seg_major, 3);
                            cnt(ui, "minor segments", &mut dlg.seg_minor, 3);
                        }
                    }
                });

                ui.separator();
                let problem = dlg.problem();
                if let Some(p) = problem {
                    ui.label(egui::RichText::new(format!("⚠ {p}")).color(egui::Color32::from_rgb(255, 158, 30)));
                }
                if edit_id.is_some() {
                    ui.label(
                        egui::RichText::new("editing the selected solid — changes apply live")
                            .small()
                            .color(egui::Color32::from_rgb(120, 200, 140)),
                    );
                }
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(problem.is_none(), egui::Button::new("✚  Create"))
                        .clicked()
                    {
                        create = true;
                    }
                    if ui.button("Close").clicked() {
                        close_btn = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{} feature(s)",
                                self.factory.feature_count()
                            ))
                            .small()
                            .weak(),
                        );
                    });
                });
            });

        // EDIT MODE: a dimension changed → rebuild the primitive and write it back to
        // the selected feature. Recompute is deferred to render_factory_panel (idle
        // only, never mid-drag — the existing csgrs perf guard), so dragging a slider
        // resizes the solid on release rather than re-evaluating the CSG per frame.
        if let (Some(id), true) = (edit_id, changed.get()) {
            let p = dlg.build();
            if let Some(f) = self.factory.model.get_mut(id) {
                f.primitive = p;
            }
            self.factory.dirty = true;
        }
        if create {
            // Create no longer drops the solid at the origin — it ARMS a placement: the
            // next click in the 3D view sets the point (a Box's near corner / others
            // centred). The dialog stays open so you can place several.
            let p = dlg.build();
            self.factory.open = true;
            self.factory.place_pending = Some(p);
            self.factory.status = format!(
                "Place {} — click a point in the 3D view  [Esc cancels]", dlg.kind.label());
        }
        self.factory.draw3d = if open && !close_btn { Some(dlg) } else { None };
    }

    /// 3D FACTORY viewport — the sandbox's 3D view, now a panel in the real app.
    /// Reuses `light3d::{mvp, Scene3dRenderer}` (the sandbox had duplicated both) and
    /// renders a `cad_solid::Model`. Docked right, mirroring the SIMLUX 3D panel.
    fn render_factory_panel(&mut self, ctx: &egui::Context) {
        if !self.factory.open {
            return;
        }
        // csgrs is expensive — only re-evaluate when idle, never mid-drag.
        if self.factory.dirty && !ctx.is_using_pointer() {
            self.factory.recompute();
        }
        let mut open = self.factory.open;
        egui::SidePanel::right("factory_3d_panel")
            .min_width(240.0)
            .resizable(true)
            .default_width(420.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("3D Factory");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("✕").on_hover_text("Close 3D Factory view").clicked() {
                            open = false;
                        }
                        ui.label(
                            egui::RichText::new("orbit: mid / Alt+R · pan: Shift+L · zoom: scroll")
                                .small()
                                .weak(),
                        )
                        .on_hover_text(
                            "Orbit — middle-drag, or Alt + right-drag, or drag the nav cube.\n\
                             Pan — Shift + left-drag.\n\
                             Zoom — scroll wheel.",
                        );
                    });
                });
                ui.separator();
                // SKETCH BANNER — while a sketch is open the app's whole 2D canvas IS
                // this plane, so say so loudly and give a way out.
                if self.factory.session.is_some() {
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgb(52, 38, 12))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(255, 158, 30)))
                        .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                        .rounding(4.0)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("✎ drafting on plane")
                                        .color(egui::Color32::from_rgb(255, 178, 60))
                                        .strong(),
                                );
                                if ui.button("✔ Finish sketch").clicked() {
                                    self.factory_exit_sketch();
                                }
                            });
                            ui.label(
                                egui::RichText::new(
                                    "the 2D canvas is this plane — full toolset (try: f → r → 10)",
                                )
                                .small()
                                .weak(),
                            );
                            // ROOM ELEMENTS — turn the drawn shape into geometry on this face.
                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("height / depth").small().weak());
                                ui.add(
                                    egui::DragValue::new(&mut self.factory.element_height)
                                        .speed(0.05)
                                        .suffix(" m"),
                                );
                                if ui
                                    .button("⬆ Extrude")
                                    .on_hover_text("Extrude the drawn closed shape into a solid element on this face")
                                    .clicked()
                                {
                                    self.factory_extrude_sketch(false);
                                }
                                if ui
                                    .button("◳ Cut through")
                                    .on_hover_text("Cut the drawn shape ALL THE WAY THROUGH the wall/solid (window, door)")
                                    .clicked()
                                {
                                    self.factory_cut_sketch(true);
                                }
                                if ui
                                    .button("◱ Recess")
                                    .on_hover_text("Cut a blind pocket of the given DEPTH into the solid (niche, reveal) — not through")
                                    .clicked()
                                {
                                    self.factory_cut_sketch(false);
                                }
                                if ui
                                    .button("🪑 As furniture")
                                    .on_hover_text("Extrude the shape as a free-standing furniture solid — never cuts the building")
                                    .clicked()
                                {
                                    self.factory_extrude_sketch(true);
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut self.factory.keep_sketch, "keep shape")
                                    .on_hover_text("Keep the drawing after Extrude/Cut so you can act on the SAME outline again (e.g. recess + through)");
                                ui.label(
                                    egui::RichText::new("· draw a CLOSED shape, then act on it")
                                        .small()
                                        .weak(),
                                );
                            });
                        });
                    ui.separator();
                }
                // The 3D Factory's OWN toolbar — the build tools live HERE, in the panel,
                // not up in the main menu bar. Two dropdowns:
                //   3D solids  — every parametric primitive (opens the Draw3D dialog)
                //   Building   — the plan→3D actions (walls / building / slabs)
                // plus Frame and Clear. Both dropdowns drive the SAME code the main-menu
                // rows do, so there is one implementation, not two.
                ui.horizontal_wrapped(|ui| {
                    ui.menu_button("▼ 3D solids", |ui| {
                        for k in crate::factory::Draw3dKind::ALL {
                            if ui.button(format!("{}  {}", k.icon(), k.label())).clicked() {
                                // Same as the main-menu path: open the dialog; nothing is
                                // built until Create (csgrs walks a BSP per boolean).
                                self.factory.draw3d =
                                    Some(crate::factory::Draw3dDialog::new(k));
                                ui.close_menu();
                            }
                        }
                    })
                    .response
                    .on_hover_text("Parametric 3D primitives — opens the Draw3D dialog");

                    ui.menu_button("▼ Building", |ui| {
                        // Live count, so it is obvious WHY a row might report "select
                        // something first".
                        let sel = self.selection.len();
                        ui.label(
                            egui::RichText::new(if sel == 0 {
                                "  no 2D selection".to_string()
                            } else {
                                format!("  {sel} object(s) selected")
                            })
                            .small()
                            .weak(),
                        );
                        ui.separator();
                        if ui.button("⌂  Make building (from outline)").clicked() {
                            self.do_make_building();
                            ui.close_menu();
                        }
                        if ui.button("⬒  Make 3D walls").clicked() {
                            self.do_make_3d_wall();
                            ui.close_menu();
                        }
                        // New-wall defaults — height + thickness given to promoted 2D
                        // geometry that carries none of its own. Type-in fields, right
                        // where walls are created (the old always-on sliders are gone).
                        ui.horizontal(|ui| {
                            ui.add_sized([70.0, 18.0], egui::Label::new(egui::RichText::new("  new wall h").small().weak()));
                            ui.add(egui::DragValue::new(&mut self.factory.wall_height).speed(0.02).range(0.3..=50.0).suffix(" m"));
                        });
                        ui.horizontal(|ui| {
                            ui.add_sized([70.0, 18.0], egui::Label::new(egui::RichText::new("  new wall t").small().weak()));
                            ui.add(egui::DragValue::new(&mut self.factory.wall_thickness).speed(0.01).range(0.02..=2.0).suffix(" m"));
                        });
                        if ui.button("⬓  Make floor").clicked() {
                            self.do_make_slab(true);
                            ui.close_menu();
                        }
                        if ui.button("⬒  Make ceiling").clicked() {
                            self.do_make_slab(false);
                            ui.close_menu();
                        }
                    })
                    .response
                    .on_hover_text(
                        "Turn the selected 2D geometry into 3D — walls, a building mass, \
                         floors and ceilings",
                    );

                    ui.menu_button("▼ Room", |ui| {
                        ui.label(
                            egui::RichText::new("  Carve an interior out of the building")
                                .small()
                                .weak(),
                        );
                        ui.separator();
                        // Room properties — the void is carved on the ACTIVE storey as
                        // [floor thickness, floor thickness + room height], so every
                        // storey keeps its own floor.
                        ui.horizontal(|ui| {
                            ui.add_sized([84.0, 18.0], egui::Label::new(egui::RichText::new("  room height").small().weak()));
                            ui.add(egui::DragValue::new(&mut self.factory.room_height).speed(0.02).range(0.3..=30.0).suffix(" m"))
                                .on_hover_text("Clear height. The room opens through the storey top so it is visible; set higher than the storey to cut above it.");
                        });
                        ui.horizontal(|ui| {
                            ui.add_sized([84.0, 18.0], egui::Label::new(egui::RichText::new("  floor thickness").small().weak()));
                            ui.add(egui::DragValue::new(&mut self.factory.room_floor).speed(0.01).range(0.0..=2.0).suffix(" m"))
                                .on_hover_text("Slab left BELOW the room on this storey");
                        });
                        ui.checkbox(&mut self.factory.room_open_top, "  open to sky (no ceiling)")
                            .on_hover_text(
                                "Off (default): the room has a ceiling — what the lighting \
                                 calc needs.\nOn: cut through the top for a court / atrium \
                                 open above.",
                            );
                        ui.separator();
                        if ui
                            .button("⬚  Make room (from outline)")
                            .on_hover_text(
                                "Select a CLOSED outline, then this builds a complete room \
                                 on the active storey — floor, walls and ceiling. No \
                                 separate building needed.",
                            )
                            .clicked()
                        {
                            self.do_make_room();
                            ui.close_menu();
                        }
                    })
                    .response
                    .on_hover_text("Carve interior rooms out of a building solid");

                    ui.menu_button("▼ Room elements", |ui| {
                        ui.label(
                            egui::RichText::new("  Extrude / cut a shape drawn on a face")
                                .small()
                                .weak(),
                        );
                        ui.separator();
                        // How to feed these tools — draw on a face; you can act on it while
                        // drafting OR after Finishing (the last drawn face-sketch is used).
                        ui.label(egui::RichText::new("  1. Right-click a face → “Draw on this face”").small().weak());
                        ui.label(egui::RichText::new("  2. Draw a CLOSED shape (rectangle / circle)").small().weak());
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.add_sized([94.0, 18.0], egui::Label::new(egui::RichText::new("  height / depth").small().weak()));
                            ui.add(egui::DragValue::new(&mut self.factory.element_height).speed(0.05).range(0.02..=100.0).suffix(" m"));
                        });
                        ui.checkbox(&mut self.factory.keep_sketch, "  keep shape after")
                            .on_hover_text("Reuse the SAME outline for more than one action (e.g. recess then cut through)");
                        ui.separator();
                        if ui
                            .button("⬆  Extrude element")
                            .on_hover_text("Raise the drawn shape into a solid on the face")
                            .clicked()
                        {
                            self.factory_extrude_sketch(false);
                            ui.close_menu();
                        }
                        if ui
                            .button("◳  Cut through (window / door)")
                            .on_hover_text("Cut the shape all the way through the wall/solid")
                            .clicked()
                        {
                            self.factory_cut_sketch(true);
                            ui.close_menu();
                        }
                        if ui
                            .button("◱  Recess (blind pocket)")
                            .on_hover_text("Cut a pocket of the given DEPTH — a niche/reveal, not through")
                            .clicked()
                        {
                            self.factory_cut_sketch(false);
                            ui.close_menu();
                        }
                    })
                    .response
                    .on_hover_text("Extrude or cut shapes drawn on a face — enabled while drafting on a face");

                    ui.menu_button("▼ Furniture", |ui| {
                        if ui
                            .button("⭳  Import OBJ / 3DS / FBX…")
                            .on_hover_text("Import a furniture mesh (.obj, .3ds or .fbx). Stored in the project for reuse.")
                            .clicked()
                        {
                            // OWED: upstream added a `FileDialogMode::ImportObj` variant. Our 2D base
                            // has no such variant, and adding one edits the stable 2D enum plus
                            // every match over it — deferred rather than done quietly.
                            // Import still works via the command line: `obj <path>`.
                            self.history.push(
                                "  ! furniture import: type  obj <path-to-.obj>  (file dialog wiring owed)".into());
                            ui.close_menu();
                        }
                        ui.separator();
                        ui.label(egui::RichText::new("  In this project").small().weak());
                        if self.factory.furniture_lib.is_empty() {
                            ui.label(egui::RichText::new("  (none imported yet)").small().weak());
                        } else {
                            // Click a library asset to place another copy.
                            let names: Vec<(usize, String)> = self
                                .factory
                                .furniture_lib
                                .iter()
                                .enumerate()
                                .map(|(i, a)| (i, a.name.clone()))
                                .collect();
                            for (i, name) in names {
                                if ui
                                    .button(format!("  ▫ {name}"))
                                    .on_hover_text("Place another copy at the origin")
                                    .clicked()
                                {
                                    self.snapshot_factory();
                                    self.factory.place_furniture(i, glam::Vec3::ZERO);
                                    ui.close_menu();
                                }
                            }
                            ui.separator();
                            ui.label(
                                egui::RichText::new(format!(
                                    "  {} placed",
                                    self.factory.furniture.len()
                                ))
                                .small()
                                .weak(),
                            );
                        }
                        ui.separator();
                        ui.label(egui::RichText::new("  Make furniture by drawing").small().weak());
                        if ui
                            .button("⬆  Extrude drawn shape")
                            .on_hover_text("Right-click a face → Draw on this face, draw a shape, then this extrudes it into a free-standing furniture solid (never cuts the building)")
                            .clicked()
                        {
                            self.factory_extrude_sketch(true);
                            ui.close_menu();
                        }
                    })
                    .response
                    .on_hover_text("Import furniture (.obj/.3ds), place it, or extrude a drawn shape into furniture");

                    ui.menu_button("▼ Textures", |ui| {
                        self.factory_textures_menu(ui);
                    })
                    .response
                    .on_hover_text("Colour the selected object; create textures (soon)");

                    ui.separator();
                    // 2D plan underlay toggle — a highlighted button when on.
                    let plan_on = self.factory.show_plan;
                    if ui
                        .selectable_label(plan_on, "▦ Plan")
                        .on_hover_text("Show the 2D drawing on the ground as a reference underlay")
                        .clicked()
                    {
                        self.factory.show_plan = !plan_on;
                    }
                    // Hide ceilings — hide ONLY the room ceiling slabs in the view, so you
                    // see into the rooms while the surrounding roof and walls stay. VIEW
                    // ONLY: the ceilings (and the lighting model) are untouched.
                    let hide_on = self.factory.hide_ceilings;
                    let n_ceil = self.factory.ceilings.len();
                    // The count is shown so it's obvious when there is NOTHING to hide — a
                    // solid building or bare walls have no ceiling slab, and "open to sky"
                    // rooms make none. `(0)` explains a toggle that "does nothing".
                    if ui
                        .selectable_label(hide_on, format!("▤ Hide ceilings ({n_ceil})"))
                        .on_hover_text(
                            "Hide room/ceiling slabs so you can see inside. Only tracked \
                             ceilings count — a solid building's top or bare walls have \
                             none. Make a room (ceiling on) to get one.",
                        )
                        .clicked()
                    {
                        self.factory.hide_ceilings = !hide_on;
                        self.factory.dirty = true;
                        self.factory.recompute();
                        if n_ceil == 0 {
                            self.factory.status =
                                "no ceilings to hide — try 'Cutaway' to see inside anything".into();
                        }
                    }
                    ui.separator();
                    // Gizmo mode: Move arms vs Rotate rings. Applies to the selected
                    // furniture or room-element solid.
                    let mode = self.factory.gizmo_mode;
                    if ui.selectable_label(mode == crate::factory::GizmoMode::Move, "↔ Move")
                        .on_hover_text("Drag the arms to move the selection").clicked()
                    {
                        self.factory.gizmo_mode = crate::factory::GizmoMode::Move;
                    }
                    if ui.selectable_label(mode == crate::factory::GizmoMode::Rotate, "⟳ Rotate")
                        .on_hover_text("Drag a ring to rotate the selection about that axis (X red · Y green · Z blue)").clicked()
                    {
                        self.factory.gizmo_mode = crate::factory::GizmoMode::Rotate;
                    }
                    ui.separator();
                    if ui.button("⌖ Frame").clicked() {
                        if self.factory.dirty {
                            self.factory.recompute();
                        }
                        self.factory.fit();
                    }
                    if ui.button("🗑 Clear").clicked() {
                        self.snapshot_factory();
                        self.factory.clear();
                    }
                });
                // ---- ACTIVE STOREY — where new geometry is placed -----------
                // The build tools live in this panel, but the storey list is in the main
                // menu — so without this line it is not obvious which level you are
                // building on, and a building placed 3 m up reads as "nothing happened".
                // This shows (and lets you change) the active level right where you build.
                ui.horizontal(|ui| {
                    let n = self.factory.storeys.len();
                    let act = self.factory.active_storey.min(n - 1);
                    let base = self.factory.active_base_z();
                    ui.label(egui::RichText::new("Active level").small().weak());
                    if ui.add_enabled(act > 0, egui::Button::new("▼")).on_hover_text("Down a level").clicked() {
                        self.factory.active_storey = act - 1;
                    }
                    ui.label(
                        egui::RichText::new(format!("{}", self.factory.storeys[act].name))
                            .strong()
                            .color(egui::Color32::from_rgb(255, 200, 120)),
                    );
                    if ui.add_enabled(act + 1 < n, egui::Button::new("▲")).on_hover_text("Up a level").clicked() {
                        self.factory.active_storey = act + 1;
                    }
                    ui.label(
                        egui::RichText::new(format!("builds at {base:.2} m"))
                            .small()
                            .weak(),
                    )
                    .on_hover_text(
                        "New buildings, walls and solids are placed on this level.\n\
                         Add levels in the 3D Factory menu (Storey on top).",
                    );
                    if ui.small_button("＋ level").on_hover_text("Add an empty storey on top and make it active").clicked() {
                        self.snapshot_factory();
                        let i = self.factory.add_storey_on_top();
                        self.history.push(format!(
                            "  storey '{}' added — new geometry now builds at {:.2} m",
                            self.factory.storeys[i].name,
                            self.factory.storey_base_z(i),
                        ));
                    }
                    if ui
                        .small_button("⇑ duplicate floor")
                        .on_hover_text("Copy this level's building, walls and solids onto a new level above")
                        .clicked()
                    {
                        self.snapshot_factory();
                        match self.factory.duplicate_storey_up() {
                            Some(i) => {
                                self.factory.recompute();
                                self.factory.fit();
                                self.history.push(format!(
                                    "  floor duplicated up to '{}' (at {:.2} m)",
                                    self.factory.storeys[i].name,
                                    self.factory.storey_base_z(i),
                                ));
                            }
                            None => {
                                self.undo_stack.pop();
                                self.factory.status =
                                    "nothing on this level to duplicate — build something first".into();
                            }
                        }
                    }
                });
                // Room dimensions live in the ▼ Room menu (set them before Make room). The
                // old always-on row here was redundant with that menu — removed. A built
                // solid's real size is edited in the PROPERTIES panel when it's selected.
                if self.factory.zoom_mode != crate::factory::ZoomMode::Off
                    || self.factory.place_pending.is_some()
                    || !self.factory.status.is_empty()
                {
                    ui.label(
                        egui::RichText::new(&self.factory.status)
                            .small()
                            .color(egui::Color32::from_rgb(120, 200, 255)),
                    );
                }
                // ---- PROPERTIES — appears only when something is selected ----
                // Replaces the old always-on wall-height/thickness sliders (which did
                // nothing until a wall existed). Everything here is a type-in field.
                self.factory_properties_panel(ui);
                ui.label(
                    egui::RichText::new(format!(
                        "{} feature(s) · {} tris · {} selected",
                        self.factory.feature_count(),
                        self.factory.tri_count(),
                        self.factory.selection.len()
                    ))
                    .small()
                    .weak(),
                );
                // Live prompt for a running 3D op — the same feedback the 2D command
                // line gives, so a 3D op is never silently waiting for a pick.

                ui.separator();

                let size = ui.available_size();
                let (rect, resp) =
                    ui.allocate_exact_size(size, egui::Sense::click_and_drag());
                let painter = ui.painter_at(rect);

                // ---- VIEWPOINT CHANGE — MIDDLE drag, or ALT + RIGHT drag -----
                // The project's long-standing mouse rule (COMMAND_LINE_AND_MOUSE_RULES
                // Part B), now applied to 3D: the LEFT button is reserved for picks and
                // selection and NEVER moves the camera — otherwise dragging a solid
                // sends the view flying. Only the middle button (or Alt+Right, for
                // mice without one) orbits.
                // ACTIVE VIEW — a press INSIDE the 3D viewport makes 3D active
                // (orbiting counts: you are working in this view).
                if resp.is_pointer_button_down_on() || resp.clicked() || resp.dragged() {
                    self.active_view = ActiveView::ThreeD;
                }
                let alt = ui.input(|i| i.modifiers.alt);
                let shift = ui.input(|i| i.modifiers.shift);
                let mut return_after_click = false; // a running 3D op consumed the click
                // PAN — Shift + Left drag slides the view (moves the camera target in its
                // own right/up plane). Tested BEFORE gizmo / select, and it suppresses
                // them via `panning`, so a shifted drag never also grabs a handle.
                let panning = shift && resp.dragged_by(egui::PointerButton::Primary);
                if panning {
                    let d = resp.drag_delta();
                    self.factory.pan(d.x, d.y);
                }
                // ORBIT — unchanged: middle drag, or Alt + Right drag.
                let orbiting = !panning
                    && (resp.dragged_by(egui::PointerButton::Middle)
                        || (alt && resp.dragged_by(egui::PointerButton::Secondary)));
                if orbiting {
                    let d = resp.drag_delta();
                    self.factory.cam_yaw -= d.x * 0.01;
                    self.factory.cam_pitch =
                        (self.factory.cam_pitch + d.y * 0.01).clamp(-1.45, 1.45);
                    self.factory.ortho = false; // free orbit → back to perspective
                }
                if resp.hovered() {
                    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                    if scroll.abs() > 0.0 {
                        let max = self.factory.max_cam_dist();
                        self.factory.cam_dist =
                            (self.factory.cam_dist * (1.0 - scroll * 0.0015)).clamp(0.4, max);
                    }
                }

                // Record 3D-viewport pointer activity WHILE a zoom is live — the 3D view
                // doesn't emit the 2D canvas press/click events, so without this a zoom
                // that "does nothing" is invisible (can't tell a drag from a click).
                if self.factory.zoom_mode != crate::factory::ZoomMode::Off {
                    if resp.drag_started() {
                        self.factory_note(format!(
                            "3D vp: DRAG start (primary={})",
                            resp.dragged_by(egui::PointerButton::Primary)
                        ));
                    }
                    if resp.drag_stopped() { self.factory_note("3D vp: DRAG stop".into()); }
                    if resp.clicked() { self.factory_note("3D vp: CLICK".into()); }
                }

                // ---- ZOOM interaction (mirrors 2D). RealTime: a LEFT drag up/down dollies
                // smoothly (drag UP = zoom in). Window: DRAG a box OR click two corners,
                // reframing on release / second click. Both suppress the pick while zooming.
                match self.factory.zoom_mode {
                    crate::factory::ZoomMode::Window => {
                        // WINDOW — the 2D default: DRAG a box (press one corner, drag, release
                        // the other) OR click two corners. Amber rubber-band + "zoom window"
                        // label, IDENTICAL to the 2D zoom-window preview.
                        if resp.dragged_by(egui::PointerButton::Primary) {
                            let pos = resp.interact_pointer_pos();
                            if self.factory.zoom_drag.is_none() { self.factory.zoom_drag = pos; }
                            self.factory.zoom_cur = pos;
                        } else if self.factory.zoom_drag.is_some() {
                            if let Some(p) = resp.hover_pos() { self.factory.zoom_cur = Some(p); }
                        }

                        // Commit on drag-release, or on the SECOND corner click.
                        let commit: Option<egui::Pos2> = if resp.drag_stopped() {
                            self.factory.zoom_cur
                        } else if resp.clicked() {
                            match (resp.interact_pointer_pos(), self.factory.zoom_drag) {
                                (Some(pos), None) => {
                                    self.factory.zoom_drag = Some(pos); // FIRST corner
                                    self.factory.zoom_cur = Some(pos);
                                    self.factory.status =
                                        "ZOOM window — click the OPPOSITE corner  [Esc]".into();
                                    let s = self.factory.zoom_status();
                                    self.dbg_zoom("window corner 1", "(click the opposite corner)",
                                        "first corner placed".into(), s.clone(), s);
                                    None
                                }
                                (Some(pos), Some(_)) => Some(pos), // SECOND corner
                                _ => None,
                            }
                        } else {
                            None
                        };

                        if let (Some(e), Some(s)) = (commit, self.factory.zoom_drag) {
                            if (e - s).length() > 4.0 {
                                let before = self.factory.zoom_status();
                                self.factory.zoom_window(rect, s, e);
                                let after = self.factory.zoom_status();
                                self.dbg_zoom("window", "(drag a box OR click two corners → reframe)",
                                    format!("reframe to {:.0}×{:.0} px box", (e.x - s.x).abs(), (e.y - s.y).abs()),
                                    before, after);
                                self.factory.zoom_drag = None;
                                self.factory.zoom_cur = None;
                                self.factory.zoom_mode = crate::factory::ZoomMode::Off;
                                self.factory.status.clear();
                            } else {
                                self.factory_note("3D zoom window: box too small — pick the opposite corner".into());
                            }
                        }

                        // Amber rubber-band + "zoom window" label — EXACTLY like 2D. Painted
                        // on a FOREGROUND layer, because the 3D scene is an opaque texture
                        // drawn AFTER this in the same painter and was hiding the preview
                        // (the gizmo shows for the same reason — it's a foreground Area).
                        if let (Some(s), Some(e)) = (self.factory.zoom_drag, self.factory.zoom_cur) {
                            let r = egui::Rect::from_two_pos(s, e);
                            let fg = ui.ctx().layer_painter(egui::LayerId::new(
                                egui::Order::Foreground,
                                egui::Id::new("factory_zoom_preview"),
                            )).with_clip_rect(rect);
                            fg.rect_filled(r, 0.0,
                                egui::Color32::from_rgba_unmultiplied(255, 200, 100, 26));
                            fg.rect_stroke(r, 0.0,
                                egui::Stroke::new(1.2, egui::Color32::from_rgb(255, 200, 100)));
                            fg.text(
                                e + egui::vec2(12.0, 12.0),
                                egui::Align2::LEFT_TOP,
                                "zoom window",
                                crate::theme::typ::data_code(),
                                egui::Color32::from_rgb(255, 220, 140),
                            );
                            ui.ctx().request_repaint(); // keep the preview tracking the cursor
                        }
                        return_after_click = true;
                    }
                    crate::factory::ZoomMode::RealTime => {
                        if resp.drag_started() {
                            self.factory.zoom_rt_before = Some(self.factory.zoom_status());
                        }
                        if resp.dragged_by(egui::PointerButton::Primary) {
                            let dy = resp.drag_delta().y;
                            if dy != 0.0 {
                                // drag UP (dy<0) zooms in, DOWN zooms out — AutoCAD real-time
                                let max = self.factory.max_cam_dist();
                                self.factory.cam_dist =
                                    (self.factory.cam_dist * (1.0 + dy * 0.006)).clamp(0.4, max);
                            }
                        }
                        if resp.drag_stopped() {
                            if let Some(before) = self.factory.zoom_rt_before.take() {
                                let after = self.factory.zoom_status();
                                self.dbg_zoom("real-time drag", "(drag up = in · down = out)",
                                    "real-time dolly".into(), before, after);
                            }
                        }
                        return_after_click = true;
                    }
                    crate::factory::ZoomMode::Off => {}
                }

                // ---- corner NAV GIZMO — standard views + zoom, like every 3D app ----
                // A foreground Area top-right of the viewport, so its buttons take clicks
                // before the orbit/select handler underneath. Views snap the camera;
                // ＋/－/⌖ are zoom in / out / extents (the wheel already dollies).
                egui::Area::new(egui::Id::new("factory_nav_gizmo"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(egui::pos2(rect.right() - 130.0, rect.top() + 8.0))
                    .show(ui.ctx(), |ui| {
                        egui::Frame::popup(ui.style())
                            .inner_margin(egui::Margin::symmetric(5.0, 4.0))
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing = egui::vec2(3.0, 3.0);
                                ui.spacing_mut().button_padding = egui::vec2(4.0, 1.0);
                                use crate::factory::StdView::*;

                                // THE VIEW CUBE — the orientation control IS the cube now:
                                // click a FACE to snap to that view (Top/Bottom/Front/Back/
                                // Left/Right — the face under the cursor lights up), DRAG to
                                // orbit, DOUBLE-CLICK for isometric. The ring + dot show the
                                // live heading.
                                let (crect, cresp) = ui.allocate_exact_size(
                                    egui::vec2(120.0, 112.0),
                                    egui::Sense::click_and_drag(),
                                );
                                let (cyaw, cpitch) = (self.factory.cam_yaw, self.factory.cam_pitch);
                                if cresp.dragged() {
                                    let d = cresp.drag_delta();
                                    self.factory.cam_yaw -= d.x * 0.01;
                                    self.factory.cam_pitch =
                                        (self.factory.cam_pitch + d.y * 0.01).clamp(-1.45, 1.45);
                                    self.factory.ortho = false; // free orbit → perspective
                                } else if cresp.clicked() {
                                    if let Some(pos) = cresp.interact_pointer_pos() {
                                        if let Some(v) = nav_cube_pick(crect, cyaw, cpitch, pos) {
                                            self.factory.set_view(v);
                                        }
                                    }
                                }
                                if cresp.double_clicked() {
                                    self.factory.set_view(Iso);
                                }
                                let hover = cresp.hover_pos()
                                    .and_then(|pos| nav_cube_pick(crect, cyaw, cpitch, pos));
                                draw_nav_cube(ui.painter(), crect, cyaw, cpitch, hover);

                                // Zoom controls (view orientation lives on the cube now).
                                ui.horizontal(|ui| {
                                    if ui.small_button("▣").on_hover_text("Zoom window — drag a box").clicked() {
                                        let before = self.factory.zoom_status();
                                        self.factory.zoom_mode = crate::factory::ZoomMode::Window;
                                        self.factory.zoom_drag = None;
                                        self.factory.zoom_cur = None;
                                        self.factory.status = "ZOOM window — drag a box (or click two corners)  [Esc]".into();
                                        let after = self.factory.zoom_status();
                                        self.dbg_zoom("gizmo ▣", "window", "window (drag a box)".into(), before, after);
                                    }
                                    if ui.small_button("＋").on_hover_text("Zoom in").clicked() {
                                        let before = self.factory.zoom_status();
                                        self.factory.zoom_by(0.8);
                                        let after = self.factory.zoom_status();
                                        self.dbg_zoom("gizmo ＋", "in", "in (×0.8 dolly)".into(), before, after);
                                    }
                                    if ui.small_button("－").on_hover_text("Zoom out").clicked() {
                                        let before = self.factory.zoom_status();
                                        self.factory.zoom_by(1.25);
                                        let after = self.factory.zoom_status();
                                        self.dbg_zoom("gizmo －", "out", "out (×1.25 dolly)".into(), before, after);
                                    }
                                    if ui.small_button("⌖").on_hover_text("Zoom extents").clicked() {
                                        let before = self.factory.zoom_status();
                                        if self.factory.dirty { self.factory.recompute(); }
                                        self.factory.fit();
                                        let after = self.factory.zoom_status();
                                        self.dbg_zoom("gizmo ⌖", "extents", "extents (fit all)".into(), before, after);
                                    }
                                });
                            });
                    });

                let aspect = if rect.height() > 0.0 { rect.width() / rect.height() } else { 1.0 };
                let mvp = crate::light3d::mvp(
                    self.factory.cam_yaw,
                    self.factory.cam_pitch,
                    self.factory.cam_dist,
                    self.factory.cam_target,
                    aspect,
                    self.factory.ortho,
                );
                // ---- WALL VERTEX HANDLES (Track A slices 2–5) ----------------
                // Reshape a promoted wall in place. Handles show for the SELECTED wall
                // only. Gestures (owner-confirmed 2026-07-23):
                //   drag a dot          → move that corner
                //   click an edge dot   → insert a corner there
                //   right-click a dot   → delete that corner
                // The engine (`wall_move_vertex` / `_insert_` / `_delete_`) was already
                // written and unit-tested; this is the viewport wiring it lacked.
                //
                // Runs BEFORE selection so a click on a handle is never read as "select
                // whatever solid is behind it", and consumes the gesture when it acts.
                let mut handles_took_input = false;

                // ---- MOVE GIZMO ---------------------------------------------
                // A 3-axis translate handle at the selection centre. Shown for a selected
                // SOLID (a wall is reshaped by its vertex handles instead, so the two
                // draggable overlays never fight). Drag an arm to move along that axis;
                // drag the centre cube to slide across the ground plane.
                let gizmo_active = !orbiting
                    && !panning
                    && self.factory.zoom_mode == crate::factory::ZoomMode::Off
                    && self.factory.selected_wall().is_none()
                    && self.factory.has_any_selection();
                let rotate_mode = self.factory.gizmo_mode == crate::factory::GizmoMode::Rotate;
                if gizmo_active && !rotate_mode {
                    // Begin a drag: pick a handle under the cursor.
                    if self.factory.gizmo_drag.is_none()
                        && resp.drag_started_by(egui::PointerButton::Primary)
                    {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            // Grab a gizmo handle; failing that, if the drag started on the
                            // SELECTED furniture's body, treat it as a free (ground-plane)
                            // move — dragging the object itself should move it, not marquee.
                            let mut h = self.factory.pick_gizmo(pos, rect, &mvp);
                            if h.is_none()
                                && self.factory.sel_furniture.is_some()
                                && self.factory.pick_furniture(pos, rect, &mvp)
                                    == self.factory.sel_furniture
                            {
                                h = Some(crate::factory::GizmoHandle::Free);
                            }
                            if let Some(h) = h {
                                self.snapshot_factory();       // ONE step for the whole drag
                                self.factory.gizmo_drag = Some(h);
                                self.factory.gizmo_start_center =
                                    self.factory.selection_center().unwrap_or(glam::Vec3::ZERO);
                                self.factory.gizmo_grab_ground =
                                    self.factory.cursor_on_plane(pos, rect, &mvp);
                                handles_took_input = true;
                            }
                        }
                    }
                    // Continue a drag.
                    if let Some(h) = self.factory.gizmo_drag {
                        if resp.dragged_by(egui::PointerButton::Primary) {
                            match h.axis() {
                                // AXIS move: incremental — the cursor's motion projected
                                // onto the axis's SCREEN direction, scaled to world units.
                                Some(dir) => {
                                    if let Some(v) = self.factory.gizmo_view(rect, &mvp) {
                                        let arm = v
                                            .arms
                                            .iter()
                                            .flatten()
                                            .find(|a| a.dir == dir);
                                        if let Some(arm) = arm {
                                            let sdir = (arm.tip_s - v.center_s);
                                            let slen = sdir.length();
                                            if slen > 1e-3 {
                                                let sdir = sdir / slen;
                                                let wpp = v.len_w / slen; // world per pixel along axis
                                                let dd = resp.drag_delta();
                                                let along = dd.x * sdir.x + dd.y * sdir.y;
                                                self.factory.move_selection(dir * (along * wpp));
                                                // Furniture isn't in the CSG model — skip the
                                                // (expensive) re-eval when moving it.
                                                if self.factory.sel_furniture.is_none() {
                                                    self.factory.recompute();
                                                }
                                            }
                                        }
                                    }
                                }
                                // FREE move: absolute — follow the ground point under the
                                // cursor from where it was grabbed (X+Y together, Z fixed).
                                None => {
                                    if let (Some(pos), Some(grab), Some(cur)) = (
                                        resp.interact_pointer_pos(),
                                        self.factory.gizmo_grab_ground,
                                        self.factory.selection_center(),
                                    ) {
                                        if let Some(now) =
                                            self.factory.cursor_on_plane(pos, rect, &mvp)
                                        {
                                            let want = self.factory.gizmo_start_center
                                                + glam::Vec3::new(now.x - grab.x, now.y - grab.y, 0.0);
                                            self.factory
                                                .move_selection(glam::Vec3::new(want.x - cur.x, want.y - cur.y, 0.0));
                                            if self.factory.sel_furniture.is_none() {
                                                self.factory.recompute();
                                            }
                                        }
                                    }
                                }
                            }
                            handles_took_input = true;
                        }
                        if resp.drag_stopped() {
                            self.factory.gizmo_drag = None;
                            self.factory.gizmo_grab_ground = None;
                            self.factory_note("3D move".into());
                        }
                    }
                }
                // ---- ROTATE mode: drag a ring to spin about its axis ---------------
                if gizmo_active && rotate_mode {
                    if self.factory.rot_drag.is_none()
                        && resp.drag_started_by(egui::PointerButton::Primary)
                    {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            if let Some(h) = self.factory.pick_ring(pos, rect, &mvp) {
                                // rot_begin captures the grab + start angles WITHOUT mutating,
                                // so snapshotting after it still records the pre-rotation state.
                                if self.factory.rot_begin(h, pos, rect, &mvp) {
                                    self.snapshot_factory();
                                    handles_took_input = true;
                                }
                            }
                        }
                    }
                    if self.factory.rot_drag.is_some() {
                        if resp.dragged_by(egui::PointerButton::Primary) {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                self.factory.rot_update(pos, rect, &mvp);
                                if self.factory.sel_furniture.is_none() {
                                    self.factory.recompute();
                                }
                            }
                            handles_took_input = true;
                        }
                        if resp.drag_stopped() {
                            self.factory.rot_end();
                            self.factory_note("3D rotate".into());
                        }
                    }
                }

                // 2D PLAN underlay — painted on a foreground layer so it shows THROUGH the
                // solids (a plan hidden behind the model would be pointless).
                self.paint_plan_underlay(ui, rect, &mvp);

                // ---- MARQUEE box-select --------------------------------------
                // Left-drag on EMPTY space rubber-bands a box and selects everything whose
                // centre falls inside. Only starts when nothing else claimed the drag (not
                // panning / orbiting / a gizmo or wall-handle grab), so it never fights the
                // move tools. Single-click still picks one object (that path is unchanged).
                let marquee_allowed = !panning
                    && !orbiting
                    && !handles_took_input
                    && self.factory.zoom_mode == crate::factory::ZoomMode::Off
                    && self.factory.gizmo_drag.is_none()
                    && self.factory.rot_drag.is_none()
                    && self.factory.wall_drag.is_none()
                    && self.factory.place_pending.is_none()
                    && self.factory.modify.is_none()
                    && self.factory.session.is_none();
                if marquee_allowed {
                    if self.factory.marquee.is_none()
                        && resp.drag_started_by(egui::PointerButton::Primary)
                    {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            self.factory.marquee = Some((pos, pos));
                        }
                    }
                    if let Some((start, _)) = self.factory.marquee {
                        if resp.dragged_by(egui::PointerButton::Primary) {
                            if let Some(pos) = resp.hover_pos().or(resp.interact_pointer_pos()) {
                                self.factory.marquee = Some((start, pos));
                            }
                        }
                        if resp.drag_stopped() {
                            if let Some((a, b)) = self.factory.marquee.take() {
                                let band = egui::Rect::from_two_pos(a, b);
                                if band.width() > 3.0 || band.height() > 3.0 {
                                    let add = ui.input(|i| i.modifiers.shift);
                                    self.factory.select_in_marquee(band, rect, &mvp, add);
                                    self.factory_note(format!(
                                        "3D marquee → {} selected",
                                        self.factory.selection.len()
                                    ));
                                }
                            }
                        }
                    }
                } else {
                    // Some other tool owns the drag — abandon any half-started band.
                    self.factory.marquee = None;
                }
                // Draw the rubber-band on the foreground layer (over the opaque 3D scene).
                if let Some((a, b)) = self.factory.marquee {
                    let band = egui::Rect::from_two_pos(a, b);
                    let fg = ui.ctx().layer_painter(egui::LayerId::new(
                        egui::Order::Foreground,
                        egui::Id::new("factory_marquee"),
                    )).with_clip_rect(rect);
                    fg.rect_filled(band, 0.0, egui::Color32::from_rgba_unmultiplied(90, 190, 255, 30));
                    fg.rect_stroke(band, 0.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(90, 190, 255)));
                    ui.ctx().request_repaint();
                }

                if !orbiting && !panning && self.factory.zoom_mode == crate::factory::ZoomMode::Off {
                    if let Some(wi) = self.factory.selected_wall() {
                        // --- drag: move a corner ---
                        if resp.drag_started_by(egui::PointerButton::Primary) {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                if let Some(vi) = self.factory.pick_wall_vertex(wi, pos, rect, &mvp) {
                                    // ONE snapshot for the whole drag, not one per frame.
                                    self.snapshot_factory();
                                    self.factory.wall_drag = Some((wi, vi));
                                    handles_took_input = true;
                                }
                            }
                        }
                        if let Some((dwi, dvi)) = self.factory.wall_drag {
                            if resp.dragged_by(egui::PointerButton::Primary) {
                                if let Some(pos) = resp.interact_pointer_pos() {
                                    if let Some(w) = self.factory.cursor_on_plane(pos, rect, &mvp) {
                                        self.factory.wall_move_vertex(
                                            dwi, dvi, glam::Vec2::new(w.x, w.y),
                                        );
                                        // The rebuild minted new ids — re-select so the
                                        // handles survive the rest of the drag.
                                        self.factory.select_wall(dwi);
                                        self.factory.recompute();
                                    }
                                }
                                handles_took_input = true;
                            }
                            if resp.drag_stopped() {
                                self.factory.wall_drag = None;
                                self.factory_note("3D wall: vertex moved".into());
                            }
                        }
                        // --- click an edge midpoint: insert a corner ---
                        if !handles_took_input && resp.clicked() {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                if let Some(si) = self.factory.pick_wall_edge(wi, pos, rect, &mvp) {
                                    if let Some(w) = self.factory.cursor_on_plane(pos, rect, &mvp) {
                                        self.snapshot_factory();
                                        self.factory.wall_insert_vertex(
                                            wi, si, glam::Vec2::new(w.x, w.y),
                                        );
                                        self.factory.select_wall(wi);
                                        self.factory.recompute();
                                        self.history.push("  3D wall: vertex added".into());
                                        handles_took_input = true;
                                        return_after_click = true;
                                    }
                                }
                            }
                        }
                        // --- right-click a dot: delete that corner ---
                        // (Alt+right is orbit, so it must not also delete.)
                        if !alt && resp.secondary_clicked() {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                if let Some(vi) = self.factory.pick_wall_vertex(wi, pos, rect, &mvp) {
                                    self.snapshot_factory();
                                    if self.factory.wall_delete_vertex(wi, vi) {
                                        self.factory.select_wall(wi);
                                        self.factory.recompute();
                                        self.history.push("  3D wall: vertex deleted".into());
                                    } else {
                                        // Refused (a wall needs 2 points) — say why, and
                                        // do not leave a no-op undo step behind.
                                        self.undo_stack.pop();
                                        self.history.push(
                                            "  ! 3D wall: a wall needs at least 2 points".into(),
                                        );
                                    }
                                    handles_took_input = true;
                                }
                            }
                        }
                    }
                }
                // Painted on a FOREGROUND layer — the 3D scene is an opaque texture drawn
                // after this painter, and would hide the handles otherwise.
                if let Some(wi) = self.factory.selected_wall() {
                    if self.factory.zoom_mode == crate::factory::ZoomMode::Off {
                        let fg = ui.ctx().layer_painter(egui::LayerId::new(
                            egui::Order::Foreground,
                            egui::Id::new("factory_wall_handles"),
                        )).with_clip_rect(rect);
                        let hover = resp.hover_pos();
                        // Edge midpoints first, smaller and dimmer: they are the "add"
                        // affordance and must not compete with the corners.
                        for (_, p) in self.factory.wall_edge_handles(wi, rect, &mvp) {
                            fg.circle_filled(
                                p,
                                crate::factory::HANDLE_DRAW_R * 0.6,
                                egui::Color32::from_rgba_unmultiplied(120, 200, 255, 150),
                            );
                        }
                        for (vi, p) in self.factory.wall_vertex_handles(wi, rect, &mvp) {
                            let hot = self.factory.wall_drag.map(|(_, d)| d) == Some(vi)
                                || hover.is_some_and(|h| {
                                    h.distance(p) <= crate::factory::HANDLE_DRAW_R * 2.2
                                });
                            let c = if hot {
                                egui::Color32::from_rgb(255, 210, 90)
                            } else {
                                egui::Color32::from_rgb(90, 190, 255)
                            };
                            fg.circle_filled(p, crate::factory::HANDLE_DRAW_R, c);
                            fg.circle_stroke(
                                p,
                                crate::factory::HANDLE_DRAW_R,
                                egui::Stroke::new(1.2, egui::Color32::from_rgb(20, 30, 40)),
                            );
                        }
                    }
                }

                // ---- MOVE GIZMO drawing --------------------------------------
                // Foreground layer, same reason as the wall handles: the 3D scene is an
                // opaque texture painted over this. Arms are X/Y/Z coloured; the centre
                // cube is the free-move grab.
                if gizmo_active && !rotate_mode {
                    if let Some(v) = self.factory.gizmo_view(rect, &mvp) {
                        let fg = ui.ctx().layer_painter(egui::LayerId::new(
                            egui::Order::Foreground,
                            egui::Id::new("factory_move_gizmo"),
                        )).with_clip_rect(rect);
                        let hover = resp.hover_pos();
                        for arm in v.arms.iter().flatten() {
                            let hot = self.factory.gizmo_drag == Some(arm.handle)
                                || hover.is_some_and(|h| {
                                    crate::factory::seg_dist(h, v.center_s, arm.tip_s) <= 8.0
                                });
                            let w = if hot { 3.5 } else { 2.2 };
                            fg.line_segment(
                                [v.center_s, arm.tip_s],
                                egui::Stroke::new(w, arm.handle.color()),
                            );
                            // Arrowhead: a filled dot at the tip.
                            fg.circle_filled(arm.tip_s, if hot { 5.0 } else { 3.5 }, arm.handle.color());
                        }
                        // Centre cube — the free (combination) move.
                        let free_hot = self.factory.gizmo_drag == Some(crate::factory::GizmoHandle::Free)
                            || hover.is_some_and(|h| h.distance(v.center_s) <= 9.0);
                        let s = if free_hot { 6.0 } else { 4.5 };
                        let cube = egui::Rect::from_center_size(v.center_s, egui::vec2(s * 2.0, s * 2.0));
                        fg.rect_filled(cube, 1.5, egui::Color32::from_rgb(240, 240, 240));
                        fg.rect_stroke(cube, 1.5, egui::Stroke::new(1.2, egui::Color32::from_rgb(30, 40, 50)));
                    }
                }
                // ---- ROTATE GIZMO drawing (three rings) ----------------------
                if gizmo_active && rotate_mode {
                    if let Some(rv) = self.factory.rotation_rings(rect, &mvp) {
                        let fg = ui.ctx().layer_painter(egui::LayerId::new(
                            egui::Order::Foreground,
                            egui::Id::new("factory_rotate_gizmo"),
                        )).with_clip_rect(rect);
                        let hover = resp.hover_pos();
                        for ring in &rv.rings {
                            let hot = self.factory.rot_drag.map(|d| d.handle) == Some(ring.handle)
                                || hover.is_some_and(|h| ring.pts.windows(2)
                                    .any(|s| crate::factory::seg_dist(h, s[0], s[1]) <= 8.0));
                            let w = if hot { 3.5 } else { 2.0 };
                            for s in ring.pts.windows(2) {
                                fg.line_segment([s[0], s[1]], egui::Stroke::new(w, ring.handle.color()));
                            }
                        }
                        // small centre dot for reference
                        fg.circle_filled(rv.center_s, 3.0, egui::Color32::from_rgb(230, 230, 230));
                    }
                }

                // ---- LEFT CLICK = SELECT (never camera) ----------------------
                // Part B of the mouse rule: the left button is the selector. Shift
                // adds, a click on empty space clears. The camera is untouched.
                // A gizmo drag consumed the click, so selection must not also run.
                if resp.clicked() && !handles_took_input {
                    if let Some(pos) = resp.interact_pointer_pos() {
                    }
                }
                if resp.clicked() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        // PLACEMENT owns the click first: a dialog-built primitive waiting
                        // for its point. The click places it (Box corner / others centred);
                        // a missed plane stays armed.
                        if let Some(prim) = self.factory.place_pending.take() {
                            let snapped = self.factory.snap_vertex(pos, rect, &mvp).map(|(w, _)| w);
                            if let Some(w) = snapped.or_else(|| self.factory.cursor_on_plane(pos, rect, &mvp)) {
                                // Snapshot only once the plane is actually hit — a missed
                                // click stays armed and changes nothing, so it must not
                                // leave an empty undo step behind.
                                self.snapshot_factory();
                                self.factory.place_primitive(prim, w);
                                self.factory.status.clear();
                                self.factory_note(format!("3D place ✓ ({:.2},{:.2})", w.x, w.y));
                            } else {
                                self.factory.place_pending = Some(prim); // missed the plane
                            }
                            return_after_click = true;
                        }
                        // A running op owns the click — it is a POINT (step 4/5), not a
                        // selection. Same cascade rule as the 2D canvas.
                        else if let Some(mut md) = self.factory.modify.take() {
                            let snapped = self.factory.snap_vertex(pos, rect, &mvp).map(|(w, _)| w);
                            let w = snapped.or_else(|| self.factory.cursor_on_plane(pos, rect, &mvp));
                            if let Some(w) = w {
                                let plane = cad_solid::Plane::default();
                                let pick = md.pick_name();
                                let snaptag = if snapped.is_some() { "END" } else { "none" };
                                let f = md.feed(w, &plane, &mut self.factory.model, self.env.CrdEnb);
                                self.factory_note(format!(
                                    "3D {} {pick} = ({:.2},{:.2},{:.2}) [snap={snaptag}] → {f:?}",
                                    md.op.label(), w.x, w.y, w.z
                                ));
                                self.factory_after_feed(md, f);
                            } else {
                                self.factory.modify = Some(md); // missed the plane → stay armed
                            }
                            return_after_click = true;
                        }
                    }
                }
                // PAINT SURFACE mode — a click colours the face under the cursor instead
                // of selecting. One undo step per paint.
                if self.factory.paint_surface_mode && resp.clicked() && !return_after_click {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let c = self.factory.last_pick_color;
                        self.snapshot_factory();
                        if self.factory.paint_surface(pos, rect, &mvp, c) {
                            self.history.push("  surface painted".into());
                        } else {
                            self.undo_stack.pop(); // missed — no-op, drop the snapshot
                            self.factory.status = "click a surface to paint it".into();
                        }
                    }
                }
                else if resp.clicked() && !return_after_click {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let add = ui.input(|i| i.modifiers.shift);
                        // Furniture is picked by its real triangles; a hit wins over a CSG
                        // feature only if it is nearer. Simplest correct rule: pick both,
                        // prefer whichever is in front. `pick_furniture` and `pick_feature`
                        // each already return their nearest, so compare by trying furniture
                        // first and falling back to features.
                        let fur = self.factory.pick_furniture(pos, rect, &mvp);
                        let feat = self.factory.pick_feature(pos, rect, &mvp);
                        match (fur, feat) {
                            // Both hit → whichever is nearer along the ray.
                            (Some(fi), Some(id)) => {
                                if self.factory.furniture_nearer_than_feature(pos, rect, &mvp, fi, id) {
                                    self.factory.select_furniture(fi);
                                } else {
                                    self.factory.sel_furniture = None;
                                    self.factory.selection = vec![id];
                                }
                            }
                            (Some(fi), None) => self.factory.select_furniture(fi),
                            (None, Some(id)) => {
                                self.factory.sel_furniture = None;
                                if add {
                                    if !self.factory.selection.contains(&id) {
                                        self.factory.selection.push(id);
                                    }
                                } else {
                                    self.factory.selection = vec![id];
                                }
                            }
                            (None, None) => {
                                // No solid/furniture hit — try a 2D plan shape on the ground,
                                // so geometry drawn in 2D can be selected FROM the 3D view and
                                // then extruded / cut.
                                if let Some(i) = self.factory_pick_ground_dobject(pos, rect, &mvp) {
                                    self.factory.clear_selection(); // drop any 3D feature selection
                                    if add {
                                        if !self.selection.contains(&i) {
                                            self.selection.push(i);
                                        }
                                    } else {
                                        self.selection = vec![i];
                                    }
                                    self.factory.status =
                                        "2D shape selected — ▼ Room elements ▸ Extrude / Cut".into();
                                } else if !add {
                                    self.factory.clear_selection();
                                    self.selection.clear();
                                }
                            }
                        }
                    }
                }
                // ---- RIGHT-CLICK → pick a face → sketch on it ----------------
                // The face under the cursor becomes a `Frame`; the context menu then
                // hands that plane to the app's real 2D drafting.
                // Skipped while ALT is held — that combination is the orbit gesture,
                // so it must not also open a menu.
                if resp.secondary_clicked() && !alt {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        self.factory.pending_face = self.factory.pick_face(pos, rect, &mvp);
                    }
                }
                let pending = self.factory.pending_face;
                let sketching = self.factory.session.is_some();
                let mut want_sketch: Option<cad_solid::Frame> = None;
                let mut want_finish = false;
                resp.context_menu(|ui| {
                    ui.set_min_width(210.0);
                    if sketching {
                        if ui.button("✔  Finish sketch").clicked() {
                            want_finish = true;
                            ui.close_menu();
                        }
                        return;
                    }
                    match pending {
                        Some(f) => {
                            ui.label(
                                egui::RichText::new(format!(
                                    "face @ ({:.2}, {:.2}, {:.2})",
                                    f.origin.x, f.origin.y, f.origin.z
                                ))
                                .small()
                                .weak(),
                            );
                            if ui
                                .button("✎  Draw on this face")
                                .on_hover_text("Sketch here with the FULL 2D toolset")
                                .clicked()
                            {
                                want_sketch = Some(f);
                                ui.close_menu();
                            }
                        }
                        None => {
                            ui.label(
                                egui::RichText::new("no face under the cursor").small().weak(),
                            );
                        }
                    }
                    ui.separator();
                    if ui.button("▦  Draw on ground plane").clicked() {
                        want_sketch = Some(crate::factory::FactoryState::ground_frame());
                        ui.close_menu();
                    }
                });

                let mut verts = self.factory.scene_verts();
                verts.extend(self.factory.furniture_verts()); // placed furniture meshes
                let mut lines = self.factory.overlay_lines();
                lines.extend(self.factory.sketch_lines()); // 2D work, lifted onto its plane
                lines.extend(self.factory.live_sketch_lines(&self.doc)); // active sketch, live
                // NOTE: the 2D PLAN is NOT added to `lines` — those are depth-tested GL
                // segments the opaque solids would hide. The plan must read THROUGH the
                // model, so it is painted on a foreground egui layer below (see
                // `paint_plan_underlay`), which always sits over the opaque 3D texture.

                // ---- §0.6 PREVIEW — shade / ghost / marching-ants / blip -----
                // The complete move, per BASIC_MODIFIERS_RULES §0.6 and §1:
                //   select → the picked solids SHADE → click BASE → a live GHOST and
                //   an animated path follow the constrained cursor → click DEST.
                // Everything below is redrawn each frame at the CONSTRAINED cursor
                // (osnap → CARD → raw), so what you see is exactly where it lands.
                self.factory.sync_selection_mesh();
                let mut overlay = self.factory.shade_verts();
                // ---- §0.6 preview: the ghost + the path -----------------------
                // "while moving it shows the path" — redrawn each frame at the
                // CONSTRAINED cursor, so what you see is where the click lands.
                let mut ants: Option<(egui::Pos2, egui::Pos2, egui::Color32)> = None;
                if let Some(md) = &self.factory.modify {
                    let cw = resp.hover_pos().and_then(|hp| {
                        self.factory
                            .snap_vertex(hp, rect, &mvp)
                            .map(|(w, _)| w)
                            .or_else(|| self.factory.cursor_on_plane(hp, rect, &mvp))
                    });
                    if let (Some(cw), Some(base)) =
                        (cw, md.anchor_world(&cad_solid::Plane::default()))
                    {
                        overlay.extend(self.factory.modify_ghost(cw, self.env.CrdEnb));
                        let m = glam::Mat4::from_cols_array(&mvp);
                        let to_s = |w: glam::Vec3| {
                            let n = m.project_point3(w);
                            egui::pos2(
                                rect.left() + (n.x * 0.5 + 0.5) * rect.width(),
                                rect.top() + (0.5 - n.y * 0.5) * rect.height(),
                            )
                        };
                        use cad_solid::modify::ModifyOp as MO;
                        let accent = match md.op {
                            MO::Move => egui::Color32::from_rgb(255, 200, 100),
                            MO::Copy => egui::Color32::from_rgb(150, 230, 170),
                            MO::Mirror => egui::Color32::from_rgb(200, 160, 255),
                            _ => egui::Color32::from_rgb(235, 235, 245),
                        };
                        ants = Some((to_s(base), to_s(cw), accent));
                    }
                }
                if verts.is_empty() && lines.is_empty() {
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "Add a Box or Cylinder — then right-click a face to draw on it",
                        egui::FontId::proportional(13.0),
                        egui::Color32::from_gray(150),
                    );
                } else {
                    let renderer = self.light3d_renderer.clone();
                    painter.add(egui::Shape::Callback(egui::PaintCallback {
                        rect,
                        callback: StdArc::new(egui_glow::CallbackFn::new(move |info, gp| {
                            let gl = gp.gl();
                            let vp = info.viewport_in_pixels();
                            let s = info.screen_size_px;
                            if let Ok(mut r) = renderer.lock() {
                                r.render(
                                    gl, &verts, &overlay, &lines, &mvp,
                                    vp.left_px, vp.from_bottom_px, vp.width_px, vp.height_px,
                                    s[0] as i32, s[1] as i32,
                                );
                            }
                        })),
                    }));
                }
                // marching-ants path + base blip — the SAME helpers the 2D move
                // uses (phase = time*60), so the 3D path animates identically.
                if let Some((base_s, dest_s, accent)) = ants {
                    draw_base_blip(&painter, base_s, accent);
                    let phase = ctx.input(|i| i.time) as f32 * 60.0;
                    draw_dashed_line(&painter, base_s, dest_s, 6.0, 4.0, phase,
                        egui::Stroke::new(1.2, accent));
                    ctx.request_repaint();
                }
                if !self.factory.status.is_empty() {
                    painter.text(
                        rect.left_top() + egui::vec2(10.0, 10.0),
                        egui::Align2::LEFT_TOP,
                        &self.factory.status,
                        egui::FontId::monospace(12.0),
                        egui::Color32::from_rgb(255, 200, 100),
                    );
                }

                // ---- ACTIVE-VIEWPORT frame ----------------------------------
                // yellow = this view owns the next command · gray = idle
                draw_viewport_active_frame(&painter, rect, self.active_view == ActiveView::ThreeD);

                // ---- CURSOR — the SAME glyphs as the 2D canvas ---------------
                // Reused via `draw_select_cursor` / `draw_draft_cursor`, so the two
                // views can never drift. Which one is showing tells you what the LEFT
                // button will do, exactly as in 2D:
                //   orbiting            → nothing (the OS arrow; you're moving the view)
                //   drafting on a plane → square + cross (a click places a POINT)
                //   otherwise           → "^" pickbox   (a click selects an OBJECT)
                if !orbiting {
                    if let Some(p) = resp.hover_pos() {
                        // a running 3D op is a POINT-PICK phase → drafting glyph,
                        // exactly as `in_click_only_phase` gates it in 2D
                        if self.factory.session.is_some() || self.factory.modify.is_some() {
                            draw_draft_cursor(&painter, p);
                        } else {
                            draw_select_cursor(&painter, p);
                        }
                        ui.ctx().set_cursor_icon(egui::CursorIcon::None); // ours replaces it
                    }
                }
                if resp.dragged()
                    || (resp.hovered() && ui.input(|i| i.smooth_scroll_delta.y != 0.0))
                {
                    ui.ctx().request_repaint();
                }
                // applied outside the context-menu closure (it can't borrow self mutably)
                if let Some(f) = want_sketch {
                    self.factory_enter_sketch(f);
                }
                if want_finish {
                    self.factory_exit_sketch();
                }
            });
        if !open && self.factory.open {
            self.active_view = ActiveView::TwoD; // the 3D view is gone → 2D is active
        }
        self.factory.open = open;
    }

    fn render_light_3d_panel(&mut self, ctx: &egui::Context) {
        // SIMLUX workspace mode force-shows this as the right HALF of the window
        // and keeps it in sync with the 2D drawing; else it's the toggled panel.
        let split = self.light.simlux_mode;
        if !self.light.view3d_open && !split {
            return;
        }
        if split {
            // Live: re-extrude the current room so the 3D tracks the 2D plan.
            self.light.rebuild_live_meshes(&self.doc);
        }
        let half = ctx.screen_rect().width() * 0.5;
        let mut open = self.light.view3d_open;
        let mut leave_workspace = false;
        let base = egui::SidePanel::right("simlux_3d_panel").min_width(220.0);
        let base = if split {
            base.exact_width(half)
        } else {
            base.resizable(true).default_width(360.0)
        };
        base
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(if split { "SIMLUX — 3D  (live)" } else { "SIMLUX — 3D" });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let tip = if split { "Exit SIMLUX workspace" } else { "Close 3D view" };
                        if ui.button("✕").on_hover_text(tip).clicked() {
                            if split { leave_workspace = true; } else { open = false; }
                        }
                        ui.label(egui::RichText::new("drag: orbit · scroll: zoom").small().weak());
                    });
                });
                ui.separator();

                if let Some(g) = self.light.grid.as_ref() {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(format!("avg {:.0}", g.avg)).small());
                        ui.label(egui::RichText::new(format!("· min {:.0}", g.min)).small().weak());
                        ui.label(egui::RichText::new(format!("· max {:.0} lx", g.max)).small().weak());
                    });
                    crate::light::legend_bar(ui, self.light.scale_ceiling());
                    ui.separator();
                }

                let size = ui.available_size();
                let (resp, painter) = ui.allocate_painter(size, egui::Sense::drag());
                let rect = resp.rect;

                // ---- orbit + zoom ------------------------------------------
                if resp.dragged() {
                    let d = resp.drag_delta();
                    self.light.cam_yaw -= d.x * 0.01;
                    self.light.cam_pitch = (self.light.cam_pitch + d.y * 0.01).clamp(-1.45, 1.45);
                }
                if resp.hovered() {
                    let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                    if scroll.abs() > 0.0 {
                        self.light.cam_dist =
                            (self.light.cam_dist * (1.0 - scroll * 0.0015)).clamp(0.5, 500.0);
                    }
                }

                // ---- scene + camera ----------------------------------------
                let aspect = if rect.height() > 0.0 { rect.width() / rect.height() } else { 1.0 };
                let mvp = crate::light3d::mvp(
                    self.light.cam_yaw,
                    self.light.cam_pitch,
                    self.light.cam_dist,
                    self.light.cam_target,
                    aspect,
                    false, // SIMLUX room view keeps perspective
                );
                let verts = self.build_scene3d_verts();

                if verts.is_empty() {
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "Draw a room, then press Calculate",
                        egui::FontId::proportional(13.0),
                        egui::Color32::from_gray(150),
                    );
                } else {
                    let renderer = self.light3d_renderer.clone();
                    let cb = egui::PaintCallback {
                        rect,
                        callback: StdArc::new(egui_glow::CallbackFn::new(move |info, gp| {
                            let gl = gp.gl();
                            let vp = info.viewport_in_pixels();
                            let s = info.screen_size_px;
                            if let Ok(mut r) = renderer.lock() {
                                r.render(
                                    gl, &verts, &[], &[], &mvp,
                                    vp.left_px, vp.from_bottom_px, vp.width_px, vp.height_px,
                                    s[0] as i32, s[1] as i32,
                                );
                            }
                        })),
                    };
                    painter.add(egui::Shape::Callback(cb));
                }
                if resp.dragged() || (resp.hovered() && ui.input(|i| i.smooth_scroll_delta.y != 0.0)) {
                    ui.ctx().request_repaint();
                }
            });
        if leave_workspace {
            // ✕ in workspace mode exits the split entirely.
            self.light.simlux_mode = false;
            self.light.view3d_open = false;
        } else {
            self.light.view3d_open = open;
        }
    }
    // ===== end SIMLUX lighting ==========================================
}
// ===========================================================================
// The plugin façade — how the 3D Factory attaches to the app.
//
// Everything above is 3D behaviour on `CadApp`, ported verbatim. This is the
// ONLY thing the host knows about: a `Plugin` impl whose hooks forward to those
// methods. Adding a new 3D surface = a method above + one line here; `app.rs`
// never changes again. See `plugin.rs`.
// ===========================================================================

/// The 3D Factory / SIMLUX extension. Zero-sized: all state lives on `CadApp`
/// (`factory`, `light`, `light3d_renderer`, `active_view`), because the 3D layer
/// needs the app's document and its full 2D toolset.
#[derive(Default)]
pub struct Factory3dPlugin {
    /// The startup unit question. Owner's rule: the app ASKS at the beginning —
    /// "1 unit = 1mm / 1cm / 1m". Metres needs nothing; anything else offers the
    /// conversion. Living on the PLUGIN rather than on `CadApp` means this
    /// feature costs `app.rs` exactly zero lines.
    unit_prompt: UnitPrompt,
}

/// The two-step startup unit flow.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum UnitPrompt {
    /// Step 1 — "what is one drawing unit?" Shown once, at the beginning.
    #[default]
    Ask,
    /// Step 2 — the unit is NOT metres, so `factor` metres-per-unit is offered:
    /// rescale the drawing about the origin, or keep the authored numbers.
    Offer { factor: f64 },
    /// Answered; never asked again this session.
    Done,
}

impl crate::plugin::Plugin for Factory3dPlugin {
    fn id(&self) -> &'static str { "hsi.factory3d" }

    /// The panels/dialogs. These are dead code until this hook runs.
    fn panels(&mut self, app: &mut CadApp, ctx: &egui::Context) {
        self.render_unit_prompt(app, ctx);
        app.render_light_panel(ctx);
        app.render_light_3d_panel(ctx);
        app.render_factory_panel(ctx);
        app.render_draw3d_dialog(ctx);
    }

    /// The plugin's own top-level menu; the 2D menu bar knows nothing about it.
    fn menu(&mut self, app: &mut CadApp, ui: &mut egui::Ui) {
        super::custom_menu(ui, "3D Factory", |ui| {
            ui.set_min_width(248.0);
            ui.add_space(4.0);
            if ui
                .checkbox(&mut app.factory.open, "  ◧  3D Factory view")
                .on_hover_text("Parametric CSG solids (csgrs) — docked right")
                .changed()
                && app.factory.open
                && app.factory.dirty
            {
                app.factory.recompute();
            }
            ui.separator();
            if ui.button("  ▦  Draw on the ground plane")
                .on_hover_text("Sketch with the FULL 2D toolset; re-entering reopens the same sketch")
                .clicked()
            {
                app.factory_enter_sketch(crate::factory::FactoryState::ground_frame());
                ui.close_menu();
            }
            if app.factory.session.is_some() && ui.button("  ✓  Finish sketch").clicked() {
                app.factory_exit_sketch();
                ui.close_menu();
            }
        });
    }

    /// Esc closes an open sketch — but only once the 2D side is idle, so the
    /// first Esc still cancels whatever tool is mid-flight on the plane.
    /// One Esc, one transition.
    fn key(&mut self, app: &mut CadApp, key: crate::plugin::PluginKey) -> bool {
        match key {
            crate::plugin::PluginKey::Escape
                if app.factory.session.is_some()
                    && app.tool == Tool::None
                    && !app.any_command_active() =>
            {
                app.factory_exit_sketch();
                true
            }
            _ => false,
        }
    }
}
// ==== ported helpers from dokkandar/3D-factory app.rs (3D-only) ====


/// One reversible step.
///
/// The 2D document and the 3D model are separate state, and a step records only the one
/// it is about to change — so a 2D edit never clones the building, and a 3D edit never
/// clones the drawing. That matters: `snapshot_doc` runs on all 44 editing paths, and a
/// combined snapshot would put a full CSG model into every one of them.
///
/// Both kinds share ONE chronological stack, because UNDO is UNDO (rule 4): Ctrl+Z
/// reverts the last thing you did, whichever viewport you did it in. Two parallel stacks
/// would force the user to know which history they were in.
#[derive(Clone)]
pub enum UndoStep {
    Doc(Document),
    Factory(FactorySnap),
}

/// Default slab thickness, metres. A floor slab is structure, not a surface — 0 would
/// give the light calc a zero-volume solid.
const SLAB_THICKNESS: f32 = 0.2;

/// Which 2D geometry can become a 3D wall.
///
/// ONE source of that answer, read by BOTH the right-click gate and the promotion
/// itself — otherwise the menu could offer "Make 3D wall" on a selection that promotion
/// then silently refuses.
///
/// Included: `Wall` (carries its own thickness) plus the bare centerlines an **imported
/// or traced plan** consists of — DXF has no wall entity, so a real floor plan arrives as
/// lines, polylines and arcs. Closed shapes (circle / ellipse) promote as rings.
///
/// Excluded: text, dimensions, hatches and points (nothing to extrude), and splines —
/// `cad_solid::geom_outlines` has no sampler for them, so accepting one here would
/// promise a wall that could not be built.
fn is_promotable_to_wall(g: &Geom) -> bool {
    matches!(
        g,
        Geom::Wall(_)
            | Geom::Line(_)
            | Geom::Polyline(_)
            | Geom::Arc(_)
            | Geom::Circle(_)
            | Geom::Ellipse(_)
            | Geom::EllipseArc(_)
    )
}

/// Which viewport the user is currently working in.
///
/// **This is the signal the modifiers dispatch on** — `move` is ONE command; the
/// active view decides which algorithm runs behind it (owner's rule: "knowing the
/// active one, you get move command, check 2d or 3d, take the right move in the
/// background").
///
/// ⚠️ It is deliberately NOT "which panel is open". A panel can be OPEN while you
/// work in the other view — gating on `factory.open` is precisely what hijacked `m`
/// out of the 2D drawing. ACTIVE means *last interacted with*: it only changes when
/// you actually click/drag inside a viewport.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum ActiveView {
    /// The 2D plan — the default, and where every established command lives.
    #[default]
    TwoD,
    /// The 3D Factory viewport.
    ThreeD,
}

/// Pickbox half-edge, px. (`PkBxSz` is the user-facing SYSVAR for the 2D pick
/// tolerance; these are the on-screen glyph dimensions.)
const CUR_PICK_HALF: f32 = 7.0;

/// Crosshair arm half-length, px.
const CUR_ARM: f32 = 14.0;

/// DRAFTING cursor — square + cross. Drawn iff `in_click_only_phase`; it is the
/// visual cue that press-fires-click is in effect ("I'm in a command, click to
/// place a point"), exactly as AutoCAD does.
pub fn draw_draft_cursor(painter: &egui::Painter, p: egui::Pos2) {
    let stroke = egui::Stroke::new(1.0, CUR_COL);
    let sq = egui::Rect::from_center_size(p, egui::vec2(CUR_PICK_HALF * 2.0, CUR_PICK_HALF * 2.0));
    painter.rect_stroke(sq, 0.0, stroke);
    painter.line_segment([egui::pos2(p.x - CUR_ARM, p.y), egui::pos2(p.x + CUR_ARM, p.y)], stroke);
    painter.line_segment([egui::pos2(p.x, p.y - CUR_ARM), egui::pos2(p.x, p.y + CUR_ARM)], stroke);
}

/// SELECTION cursor — pickbox + a "^" arrow pointing up-left out of it.
/// Deliberately NOT a crosshair: selection picks an OBJECT, drafting places a
/// POINT, and the two must be distinguishable at a glance.
pub fn draw_select_cursor(painter: &egui::Painter, p: egui::Pos2) {
    let stroke = egui::Stroke::new(1.0, CUR_COL);
    let sq = egui::Rect::from_center_size(p, egui::vec2(CUR_PICK_HALF * 2.0, CUR_PICK_HALF * 2.0));
    painter.rect_stroke(sq, 0.0, stroke);
    // "^" — an arrowhead above-left of the box, its tip AT the hot spot side so
    // the box still reads as the pick aperture.
    let tip = egui::pos2(p.x - CUR_PICK_HALF - 2.0, p.y - CUR_PICK_HALF - 2.0);
    let len = 9.0_f32;
    painter.line_segment([tip, egui::pos2(tip.x + len, tip.y)], stroke);
    painter.line_segment([tip, egui::pos2(tip.x, tip.y + len)], stroke);
    painter.line_segment([tip, egui::pos2(tip.x + len * 0.75, tip.y + len * 0.75)], stroke);
}


/// The 3D-Factory nav-cube gizmo (the "VIEW" icon): a glowing wireframe cube shown in the
/// LIVE camera orientation, inside an orbit ring with a heading dot. Purely painted — the
/// caller senses the drag (horizontal = yaw, vertical = pitch) and orbits the camera.
pub fn draw_nav_cube(
    painter: &egui::Painter,
    rect: egui::Rect,
    yaw: f32,
    pitch: f32,
    highlight: Option<crate::factory::StdView>,
) {
    use glam::Vec3;
    let c = rect.center();
    let radius = (rect.width().min(rect.height()) * 0.5) - 3.0;

    // Camera basis → orthographic projection of the cube as the eye sees it (so the cube
    // turns exactly as you orbit — a true orientation indicator).
    let (cp, sp) = (pitch.cos(), pitch.sin());
    let (cy, sy) = (yaw.cos(), yaw.sin());
    let f = Vec3::new(cp * cy, cp * sy, sp);
    let r = { let x = f.cross(Vec3::Z); if x.length() < 1e-4 { Vec3::X } else { x.normalize() } };
    let u = r.cross(f).normalize();

    // Orbit ring + heading dot.
    let ring = egui::Color32::from_rgba_unmultiplied(120, 200, 255, 170);
    painter.circle_stroke(c, radius, egui::Stroke::new(1.6, ring));
    let ha = -yaw - std::f32::consts::FRAC_PI_2;
    let dot = egui::pos2(c.x + radius * ha.cos(), c.y + radius * ha.sin());
    painter.circle_filled(dot, 3.0, egui::Color32::from_rgb(150, 215, 255));

    // Wireframe cube.
    let s = radius * 0.60;
    let corners = [
        Vec3::new(-1., -1., -1.), Vec3::new(1., -1., -1.), Vec3::new(1., 1., -1.), Vec3::new(-1., 1., -1.),
        Vec3::new(-1., -1.,  1.), Vec3::new(1., -1.,  1.), Vec3::new(1., 1.,  1.), Vec3::new(-1., 1.,  1.),
    ];
    let p: Vec<(egui::Pos2, f32)> = corners
        .iter()
        .map(|&v| (egui::pos2(c.x + v.dot(r) * s, c.y - v.dot(u) * s), v.dot(f)))
        .collect();
    // Hover highlight — fill the face the cursor is over, so it reads as clickable.
    if let Some(hv) = highlight {
        use crate::factory::StdView as V;
        let fc: &[usize] = match hv {
            V::Top => &[4, 5, 6, 7], V::Bottom => &[0, 1, 2, 3],
            V::Front => &[0, 1, 5, 4], V::Back => &[3, 2, 6, 7],
            V::Right => &[1, 2, 6, 5], V::Left => &[0, 3, 7, 4],
            V::Iso => &[],
        };
        if !fc.is_empty() {
            let poly: Vec<egui::Pos2> = fc.iter().map(|&k| p[k].0).collect();
            painter.add(egui::Shape::convex_polygon(
                poly,
                egui::Color32::from_rgba_unmultiplied(120, 200, 255, 70),
                egui::Stroke::NONE,
            ));
        }
    }

    // Face visibility: a face is front-facing when its outward normal points toward the
    // eye (`normal · f > 0`, `f` = target→eye). An edge is VISIBLE if EITHER of its two
    // faces is front-facing; HIDDEN only when both face away.
    // Face order: 0=-Z 1=+Z 2=-Y 3=+Y 4=-X 5=+X.
    let face_n = [
        Vec3::new(0., 0., -1.), Vec3::new(0., 0., 1.),
        Vec3::new(0., -1., 0.), Vec3::new(0., 1., 0.),
        Vec3::new(-1., 0., 0.), Vec3::new(1., 0., 0.),
    ];
    let front = |k: usize| face_n[k].dot(f) > 0.0;
    // ((corner_i, corner_j), (face_a, face_b))
    let edges: [((usize, usize), (usize, usize)); 12] = [
        ((0, 1), (0, 2)), ((1, 2), (0, 5)), ((2, 3), (0, 3)), ((3, 0), (0, 4)),
        ((4, 5), (1, 2)), ((5, 6), (1, 5)), ((6, 7), (1, 3)), ((7, 4), (1, 4)),
        ((0, 4), (2, 4)), ((1, 5), (2, 5)), ((2, 6), (3, 5)), ((3, 7), (3, 4)),
    ];
    // Draw HIDDEN first (thin gray), so the VISIBLE (thick, bright) sit on top.
    for pass_visible in [false, true] {
        for ((i, j), (fa, fb)) in edges {
            let visible = front(fa) || front(fb);
            if visible != pass_visible { continue; }
            let (a, _) = p[i];
            let (b, _) = p[j];
            if visible {
                painter.line_segment([a, b], egui::Stroke::new(4.0,
                    egui::Color32::from_rgba_unmultiplied(60, 140, 230, 90))); // soft glow
                painter.line_segment([a, b], egui::Stroke::new(2.2,
                    egui::Color32::from_rgb(150, 215, 255)));                  // thick bright core
            } else {
                painter.line_segment([a, b], egui::Stroke::new(1.0,
                    egui::Color32::from_rgb(110, 120, 135)));                  // thin gray
            }
        }
    }

    // Face labels — so the cube reads as an orientation, not just a wireframe. Drawn on
    // the FRONT-facing faces only (a label on a back face would show through the cube and
    // read backwards). Normal · f gives how square-on the face is; fade the label as it
    // turns edge-on so it doesn't smear across the silhouette. The label→normal pairing
    // is IDENTICAL to `nav_cube_pick`, so what you read is what you click.
    let labels = [
        (Vec3::new(0., 0., 1.), "TOP"),
        (Vec3::new(0., 0., -1.), "BOT"),
        (Vec3::new(0., -1., 0.), "FRONT"),
        (Vec3::new(0., 1., 0.), "BACK"),
        (Vec3::new(1., 0., 0.), "RIGHT"),
        (Vec3::new(-1., 0., 0.), "LEFT"),
    ];
    for (n, txt) in labels {
        let facing = n.dot(f);
        if facing <= 0.15 {
            continue; // edge-on or hidden
        }
        // Push the label slightly off the cube face toward the eye so it sits ON the face
        // rather than being swallowed by the bright edges.
        let ctr = egui::pos2(c.x + n.dot(r) * s, c.y - n.dot(u) * s);
        let alpha = (facing.powf(0.5) * 255.0).clamp(70.0, 255.0) as u8;
        painter.text(
            ctr,
            egui::Align2::CENTER_CENTER,
            txt,
            egui::FontId::proportional(9.0),
            egui::Color32::from_rgba_unmultiplied(235, 245, 255, alpha),
        );
    }
}

/// Which standard view a point over the nav cube lands on — the nearest FRONT-facing face
/// whose projected centre the point is near, or `None` if it misses the faces (ring / gap).
/// Used for both the click (snap) and the hover highlight, and mirrors `draw_nav_cube`'s
/// projection so the pick lines up with what's drawn.
pub fn nav_cube_pick(
    rect: egui::Rect,
    yaw: f32,
    pitch: f32,
    at: egui::Pos2,
) -> Option<crate::factory::StdView> {
    use glam::Vec3;
    use crate::factory::StdView;
    let c = rect.center();
    let radius = (rect.width().min(rect.height()) * 0.5) - 3.0;
    let (cp, sp) = (pitch.cos(), pitch.sin());
    let (cy, sy) = (yaw.cos(), yaw.sin());
    let f = Vec3::new(cp * cy, cp * sy, sp);
    let r = { let x = f.cross(Vec3::Z); if x.length() < 1e-4 { Vec3::X } else { x.normalize() } };
    let u = r.cross(f).normalize();
    let s = radius * 0.60;
    // (face outward normal, the view that looks straight at that face)
    let faces = [
        (Vec3::new(0., 0., 1.), StdView::Top),
        (Vec3::new(0., 0., -1.), StdView::Bottom),
        (Vec3::new(0., -1., 0.), StdView::Front),
        (Vec3::new(0., 1., 0.), StdView::Back),
        (Vec3::new(1., 0., 0.), StdView::Right),
        (Vec3::new(-1., 0., 0.), StdView::Left),
    ];
    let mut best: Option<(f32, StdView)> = None;
    for (n, v) in faces {
        if n.dot(f) <= 0.05 { continue; } // back-facing → not pickable
        let ctr = egui::pos2(c.x + n.dot(r) * s, c.y - n.dot(u) * s);
        let d = (at - ctr).length();
        if d <= s * 0.9 && best.map_or(true, |(bd, _)| d < bd) {
            best = Some((d, v));
        }
    }
    best.map(|(_, v)| v)
}impl CadApp {
    fn snapshot_factory(&mut self) {
        if self.undo_stack.len() >= UNDO_STACK_CAP {
            self.undo_stack.remove(0);
        }
        // OWED — 3D UNDO. Upstream's undo stack is `Vec<UndoStep>` (Doc | Factory);
        // ours is `Vec<Document>`, so a Factory snapshot has nowhere to go. Making
        // them compatible means changing the stable 2D undo type, so it is deferred
        // and stated rather than silently dropped: 3D edits are NOT undoable yet.
        let _ = (&self.factory.model, &self.factory.walls, &self.factory.storeys);
        self.redo_stack.clear();
    }
}

// ---- further ported helpers (FactorySnap / polygon_area / CUR_COL) ----


/// The 3D Factory state an undo step restores. Model + alive walls only: the camera,
/// the selection and any open dialog are VIEW state, and yanking the camera back on
/// Ctrl+Z would be disorienting rather than helpful.
#[derive(Clone)]
pub struct FactorySnap {
    model:  cad_solid::Model,
    walls:  Vec<crate::factory::WallInst>,
    /// The storey stack rides along: adding or deleting a level MOVES geometry, so
    /// restoring the model without restoring the levels it was positioned against would
    /// leave the building and its stack disagreeing about what sits where.
    storeys: Vec<crate::factory::Storey>,
    active_storey: usize,
    ceilings: std::collections::HashSet<u32>,
    furniture: Vec<crate::factory::FurnitureInst>,
    feature_color: std::collections::HashMap<u32, [f32; 3]>,
    surface_color: std::collections::HashMap<crate::factory::SurfaceKey, [f32; 3]>,
}

/// Signed area of a closed path (shoelace). Sign gives winding; callers here want the
/// magnitude, to pick the largest ring.
fn polygon_area(p: &[glam::Vec2]) -> f32 {
    let mut a = 0.0;
    for i in 0..p.len() {
        let q = p[(i + 1) % p.len()];
        a += p[i].x * q.y - q.x * p[i].y;
    }
    a * 0.5
}

const CUR_COL: egui::Color32 = egui::Color32::from_rgb(235, 235, 245);

impl CadApp {
    /// Move the current selection onto a dedicated **SIMLUX** layer (created if
    /// absent) and mark that layer for 3D — the "shift the room into a SIMLUX
    /// layer" step. Undoable.
    fn shift_selection_to_simlux_layer(&mut self) {
        if self.selection.is_empty() {
            self.history.push("  ! SIMLUX: select geometry first, then Move".into());
            return;
        }
        self.snapshot_doc();
        let lid = match self.doc.layers.find("SIMLUX") {
            Some(id) => id,
            None => self.doc.layers.add(Layer { name: "SIMLUX".into(), ..Layer::layer_zero() }),
        };
        let mut n = 0;
        for &i in &self.selection {
            if let Some(d) = self.doc.dobjects.get_mut(i) {
                d.style.layer = lid;
                n += 1;
            }
        }
        self.light.import_layer(&self.doc, lid); // use it for 3D straight away
        self.index_dirty = true;
        self.gpu_dirty = true;
        self.history.push(format!("  moved {n} object(s) to layer 'SIMLUX' (now used for 3D)"));
    }
}

/// ACTIVE-VIEWPORT indicator — drawn ON the viewport, where the eyes already are.
///
/// A 1px border plus a dot in the top-right corner: **yellow = active, gray = idle**.
/// The active viewport is the one that owns the next command (move/copy/rotate/… act on
/// ITS objects), so this must be readable without looking away from what you're drawing —
/// a pill up in the header is too far from the work.
///
/// Only drawn when there is genuinely a choice (both viewports visible). With 2D alone
/// there is nothing to disambiguate and a permanently-yellow frame would be noise.
pub fn draw_viewport_active_frame(painter: &egui::Painter, rect: egui::Rect, active: bool) {
    let col = if active {
        egui::Color32::from_rgb(0xf2, 0xb5, 0x3d) // yellow — this view owns the command
    } else {
        egui::Color32::from_rgb(0x5a, 0x63, 0x6d) // gray — idle
    };
    // shrink by half a pixel so the 1px stroke lands ON the boundary, not straddling it
    painter.rect_stroke(rect.shrink(0.5), 0.0, egui::Stroke::new(1.0, col));
    let c = egui::pos2(rect.right() - 11.0, rect.top() + 11.0);
    painter.circle_filled(c, 4.0, col);
    if active {
        // a soft ring so the live one reads at a glance in peripheral vision
        painter.circle_stroke(c, 6.5, egui::Stroke::new(1.0, col.gamma_multiply(0.5)));
    }
}

impl Factory3dPlugin {
    /// **The startup unit question** (owner's rule, 2026-08-11):
    ///
    /// > *"at the beginning app ask user: 1 unit = 1mm or 1cm, or 1m. If a unit is
    /// > 1 metre it's OK; if not, we calculate the scale conversion and ask that
    /// > you scale — or we scale all based on 0,0."*
    ///
    /// Two steps, and **nothing is ever rescaled without an explicit answer**:
    ///
    /// 1. *What is one unit?* — mm / cm / m.
    /// 2. If it is not metres, the factor is computed and offered. **Scale** rewrites
    ///    every coordinate about the world origin, leaving a true-metre drawing.
    ///    **Keep** leaves the numbers exactly as authored and records the unit, so the
    ///    2D→3D boundary converts instead. Both give a correct 3D model; they differ
    ///    only in which numbers the user sees on the 2D canvas.
    fn render_unit_prompt(&mut self, app: &mut CadApp, ctx: &egui::Context) {
        if self.unit_prompt == UnitPrompt::Done { return; }
        let mut open = true;
        egui::Window::new("Drawing units")
            .id(egui::Id::new("factory3d_unit_prompt"))
            .collapsible(false).resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .open(&mut open)
            .show(ctx, |ui| {
                match self.unit_prompt {
                    UnitPrompt::Ask => {
                        ui.label("What does ONE drawing unit represent?");
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(
                            "3D is metric. Telling it the unit is what keeps a 3000-unit \
                             wall from becoming 3 km.").small().weak());
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            for (label, mpu) in [
                                ("1 unit = 1 mm", cad_kernel::DocUnits::MM),
                                ("1 unit = 1 cm", cad_kernel::DocUnits::CM),
                                ("1 unit = 1 m",  cad_kernel::DocUnits::M),
                            ] {
                                if ui.button(label).clicked() {
                                    if (mpu - cad_kernel::DocUnits::M).abs() < 1e-12 {
                                        // Already metres — nothing to convert.
                                        app.doc.units = cad_kernel::DocUnits::new(
                                            mpu, cad_kernel::UnitSource::User);
                                        app.history.push("  ⬓ units: 1 unit = 1 m".into());
                                        self.unit_prompt = UnitPrompt::Done;
                                    } else {
                                        self.unit_prompt = UnitPrompt::Offer { factor: mpu };
                                    }
                                }
                            }
                        });
                    }
                    UnitPrompt::Offer { factor } => {
                        let label = cad_kernel::DocUnits::new(
                            factor, cad_kernel::UnitSource::User).label();
                        ui.label(format!("1 unit = 1 {label} — that is {factor} m per unit."));
                        ui.add_space(2.0);
                        ui.label(egui::RichText::new(format!(
                            "A wall drawn 3000 units long is {:.3} m.",
                            3000.0 * factor)).small().weak());
                        ui.separator();
                        ui.label("Convert the drawing, or keep the numbers as drawn?");
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui.button(format!("Scale ×{factor} about 0,0"))
                                .on_hover_text("Rewrites every coordinate. \
                                    The drawing becomes true metres; 3000 becomes 3.")
                                .clicked()
                            {
                                let n = app.units_rescale_about_origin(factor);
                                app.history.push(format!(
                                    "  ⬓ units: scaled {n} object(s) ×{factor} about (0,0) — \
                                     the drawing is now metres"));
                                self.unit_prompt = UnitPrompt::Done;
                            }
                            if ui.button("Keep the numbers")
                                .on_hover_text("Leaves the drawing exactly as authored. \
                                    3D converts at the boundary instead.")
                                .clicked()
                            {
                                app.doc.units = cad_kernel::DocUnits::new(
                                    factor, cad_kernel::UnitSource::User);
                                app.history.push(format!(
                                    "  ⬓ units: 1 unit = 1 {label} (numbers kept; \
                                     3D converts at the boundary)"));
                                self.unit_prompt = UnitPrompt::Done;
                            }
                        });
                        ui.add_space(4.0);
                        if ui.small_button("← back").clicked() {
                            self.unit_prompt = UnitPrompt::Ask;
                        }
                    }
                    UnitPrompt::Done => {}
                }
            });
        // Dismissing the window is a valid answer: assume metres and stop asking.
        if !open { self.unit_prompt = UnitPrompt::Done; }
    }
}

impl CadApp {
    /// Rescale the WHOLE drawing about the world origin by `factor`, leaving a
    /// true-metre document.
    ///
    /// The origin is the fixed point on purpose (owner: *"we scale all based on
    /// 0,0"*) — it is the one reference every drawing shares, so the conversion
    /// is reproducible and a second pass with the inverse factor restores the
    /// original coordinates exactly.
    ///
    /// Afterwards `units` is **1 m / User**: the geometry IS metres now, so any
    /// further boundary conversion must be a no-op. Undoable.
    /// Returns how many dobjects were scaled.
    pub(crate) fn units_rescale_about_origin(&mut self, factor: f64) -> usize {
        if (factor - 1.0).abs() < 1e-12 || factor.abs() < 1e-12 { return 0; }
        self.snapshot_doc();
        let origin = Vec2::new(0.0, 0.0);
        let n = self.doc.dobjects.len();
        for d in self.doc.dobjects.iter_mut() {
            d.geom = d.geom.scaled(origin, factor);
        }
        self.doc.units = cad_kernel::DocUnits::new(
            cad_kernel::DocUnits::M, cad_kernel::UnitSource::User);
        self.intersections.clear();
        self.index_dirty = true;
        self.gpu_dirty = true;
        n
    }
}

#[cfg(test)]
mod units_rescale_tests {
    use super::*;

    fn app_with_wall(len: f64) -> CadApp {
        let mut a = CadApp::default();
        a.doc.dobjects.clear();   // default() seeds demo geometry
        a.doc.push(DObject::new(Geom::Line(Line {
            a: Vec2::new(0.0, 0.0), b: Vec2::new(len, 0.0) })));
        a
    }

    /// THE case: a 3000-unit wall in a millimetre drawing, scaled about the
    /// origin, becomes a 3-metre wall — and the document is then genuinely
    /// metres, so no further conversion may be applied.
    #[test]
    fn scaling_a_millimetre_drawing_yields_true_metres() {
        let mut app = app_with_wall(3000.0);
        let n = app.units_rescale_about_origin(cad_kernel::DocUnits::MM);
        assert_eq!(n, 1);
        let Geom::Line(l) = app.doc.dobjects[0].geom else { panic!("line") };
        assert!((l.b.x - 3.0).abs() < 1e-9, "3000 mm -> 3.0 m, got {}", l.b.x);
        assert_eq!(app.doc.units.metres_per_unit, cad_kernel::DocUnits::M,
            "after scaling the drawing IS metres — boundary conversion must be a no-op");
        assert!((app.doc.units.to_metres(3.0) - 3.0).abs() < 1e-12);
    }

    /// The origin is the fixed point, so the conversion is reproducible and
    /// exactly invertible — geometry ON the origin does not move.
    #[test]
    fn the_origin_is_the_fixed_point_and_the_scale_is_invertible() {
        let mut app = app_with_wall(3000.0);
        app.units_rescale_about_origin(0.001);
        let Geom::Line(l) = app.doc.dobjects[0].geom else { panic!("line") };
        assert_eq!(l.a, Vec2::new(0.0, 0.0), "a point at the origin must not move");
        app.units_rescale_about_origin(1000.0);          // the inverse
        let Geom::Line(l2) = app.doc.dobjects[0].geom else { panic!("line") };
        assert!((l2.b.x - 3000.0).abs() < 1e-6, "inverse restores the original, got {}", l2.b.x);
    }

    /// "Keep the numbers" is the other valid answer: the drawing is untouched and
    /// the unit is recorded, so 3D converts at the boundary instead. Both answers
    /// must yield the SAME real-world size — that is the whole point.
    #[test]
    fn keeping_the_numbers_gives_the_same_real_world_size() {
        let scaled = {
            let mut a = app_with_wall(3000.0);
            a.units_rescale_about_origin(cad_kernel::DocUnits::MM);
            let Geom::Line(l) = a.doc.dobjects[0].geom else { panic!("line") };
            a.doc.units.to_metres(l.b.x)
        };
        let kept = {
            let mut a = app_with_wall(3000.0);
            a.doc.units = cad_kernel::DocUnits::new(
                cad_kernel::DocUnits::MM, cad_kernel::UnitSource::User);
            let Geom::Line(l) = a.doc.dobjects[0].geom else { panic!("line") };
            assert_eq!(l.b.x, 3000.0, "the authored number is untouched");
            a.doc.units.to_metres(l.b.x)
        };
        assert!((scaled - kept).abs() < 1e-9,
            "scale and keep must agree on the real size: {scaled} vs {kept}");
        assert!((scaled - 3.0).abs() < 1e-9);
    }

    /// A metre drawing needs no conversion, and a degenerate factor is refused
    /// rather than destroying the drawing.
    #[test]
    fn metres_and_degenerate_factors_are_no_ops() {
        let mut app = app_with_wall(3.0);
        assert_eq!(app.units_rescale_about_origin(1.0), 0, "already metres");
        assert_eq!(app.units_rescale_about_origin(0.0), 0, "a zero factor is refused");
        let Geom::Line(l) = app.doc.dobjects[0].geom else { panic!("line") };
        assert_eq!(l.b.x, 3.0, "the drawing is untouched");
    }
}
