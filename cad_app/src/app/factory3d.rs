//! factory3d.rs — the 3D Factory / SIMLUX integration layer on `CadApp`.
//!
//! **Why this file exists (merge economics).** In the original 3D_Factory these
//! ~1,355 lines lived *inside* `app.rs`, which meant 78 `factory::` /
//! `cad_solid::` / `light3d::` touch-points in the one file upstream rewrites
//! hardest (`app.rs` grew ~12k lines in 7 weeks). Every touch-point is a future
//! merge conflict. Hoisting the whole block into a CHILD module of `app` (same
//! trick as `app/pedit.rs`) keeps `impl CadApp` legal — a child module sees its
//! ancestor's private items — while leaving `app.rs` with only struct fields and
//! a handful of hook calls. That is what keeps `git merge main` cheap.
//!
//! Everything below is the 3D block moved VERBATIM; behaviour is unchanged.

use super::*;
use crate::factory::ActiveView;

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
    ///
    /// PORT NOTE (3d-factory): 3D_Factory carried a bespoke `DbgEvent::ZoomOp`
    /// variant for this. We deliberately do NOT re-add it — `dbg_recorder.rs` is
    /// a SHARED file that upstream churns (+301 lines in the last merge alone),
    /// so a custom variant there would be permanent merge-conflict surface for a
    /// debug nicety. The existing `StateChange` carries the same five fields
    /// losslessly, so the dump reads the same and the shared file is untouched.
    fn dbg_zoom(&mut self, cmd: &str, choices: &str, action: String, before: String, after: String) {
        crate::dbg_event!(self, crate::dbg_recorder::DbgEvent::StateChange {
            state_name: "zoom3d".to_string(),
            before,
            after,
            cause: format!("{cmd}  [{choices}]  → {action}"),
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

    /// Promote every selected 2D wall into 3D Factory wall solids — the practical wall
    /// journey (owner, 2026-07-17): draft with the real 2D `wall` tool (snapping / ortho
    /// / corner-join), select, right-click → Make 3D wall. Each `Geom::Wall`'s centerline
    /// (straight OR curved, via `centerline_polyline`) becomes placed Boxes of the wall's
    /// OWN thickness, extruded to the Factory wall height, on the ground plane — the
    /// floor-plan → room journey. (Non-ground sketch planes are a follow-up.) Returns the
    /// number of walls promoted.
    fn make_3d_wall_from_selection(&mut self) -> (usize, &'static str) {
        let h = self.factory.wall_height;

        // WHICH PLANE (owner bug, 2026-07-23: "walls insert in the wrong plane").
        // While a sketch is open the app's `doc` IS the sketch's document, so the wall's 2D
        // coords are that sketch FRAME's (u,v) — NOT world ground x,y. A ground frame is
        // u = −Y, v = +X, so treating the two as the same both ROTATES the run 90° and drops
        // it to z=0. Convert through the frame, and target the plane the sketch actually
        // sits on. In model space there is no frame: 2D coords already ARE world XY.
        let sketch_frame: Option<cad_solid::Frame> = self
            .factory
            .session
            .as_ref()
            // Frame comes from the PLANE TABLE (the geometric authority), keyed
            // by the sketch's plane id — never stored on the sketch itself.
            .map(|s| {
                let pid = self.factory.model.sketches[s.idx].plane;
                self.factory.model.frame_of(pid)
            });
        let plane = match sketch_frame {
            Some(f) => match crate::factory::plane_from_frame(&f) {
                Some(p) => p,
                // A tilted sketch face can't be expressed as Feature.plane (XY/XZ/YZ only).
                // Refuse rather than silently flattening the run onto the ground.
                None => return (0, "tilted (unsupported)"),
            },
            None => cad_solid::Plane::default(),
        };
        let plane_label = match plane.kind {
            cad_solid::PlaneKind::XY => "XY",
            cad_solid::PlaneKind::XZ => "XZ",
            cad_solid::PlaneKind::YZ => "YZ",
        };

        // Each selected 2D wall contributes its centerline as a piece (straight = 2 pts,
        // curved = sampled polyline), mapped into the target plane's (u,v)...
        let mut pieces: Vec<(Vec<glam::Vec2>, f32)> = Vec::new();
        for &i in &self.selection {
            if let Some(Geom::Wall(w)) = self.doc.dobjects.get(i).map(|d| &d.geom) {
                let t = w.thickness as f32;
                let fp: Vec<glam::Vec2> = w
                    .centerline_polyline(16)
                    .iter()
                    .map(|p| {
                        let q = glam::Vec2::new(p.x as f32, p.y as f32);
                        match sketch_frame {
                            Some(f) => plane.to_uv(f.from_uv(q)), // sketch uv → world → plane uv
                            None => q,                            // model space: already world XY
                        }
                    })
                    .collect();
                if fp.len() >= 2 {
                    pieces.push((fp, t));
                }
            }
        }
        if pieces.is_empty() {
            return (0, plane_label);
        }
        // ...and connected pieces are STITCHED into one run first. A 2D run is N independent
        // dobjects sharing endpoints (the mitre is re-derived, never stored), so promoting
        // them separately would give disconnected 3D walls whose shared corner tears apart
        // when dragged. One run → one alive wall → a corner is ONE footprint vertex.
        let runs = crate::factory::chain_wall_runs(pieces);
        self.factory.open = true;
        let mut promoted = 0usize;
        for (fp, t) in runs {
            if self.factory.add_wall(fp, t, h, plane).is_some() {
                promoted += 1;
            }
        }
        self.factory.recompute();
        self.factory.fit();
        (promoted, plane_label)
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
    fn factory_enter_sketch(&mut self, frame: cad_solid::Frame) {
        if self.factory.session.is_some() {
            self.factory_exit_sketch();
        }
        // Resolve the picked frame to a NAMED PLANE (reusing the coincident one
        // if this is the same physical plane picked again), then open THAT
        // plane's single sketch.
        //
        // This previously did `sketches.push(Sketch::new(frame))` unconditionally,
        // so re-entering a plane created a second, empty sketch and silently
        // orphaned everything drawn on the first visit. `plane_for_frame` +
        // `sketch_for` make "one sketch per plane" an invariant instead.
        let plane = self.factory.model.plane_for_frame(frame);
        let idx = self.factory.model.sketch_for(plane);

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
        self.zoom_extents();
        self.set_prompt(
            "3D Factory — drafting on the picked plane. FULL 2D toolset (try: f → r → 10). \
             Finish in the 3D Factory panel.",
        );
    }

    /// Close the sketch: put the drawn document back into the model and restore the
    /// model-space document + its undo history.
    fn factory_exit_sketch(&mut self) {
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
        let edit_id: Option<u32> = match self.factory.selection.as_slice() {
            [only] if self.factory.model.features.iter().any(|f| f.id == *only) => Some(*only),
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
                            egui::RichText::new("drag: orbit · scroll: zoom").small().weak(),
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
                        });
                    ui.separator();
                }
                ui.horizontal(|ui| {
                    if ui.button("⬛ Box").clicked() {
                        self.factory.add_box();
                    }
                    if ui.button("⬤ Cylinder").clicked() {
                        self.factory.add_cylinder();
                    }
                    ui.separator();
                    if ui.button("⌖ Frame").clicked() {
                        if self.factory.dirty {
                            self.factory.recompute();
                        }
                        self.factory.fit();
                    }
                    if ui.button("🗑 Clear").clicked() {
                        self.factory.clear();
                    }
                });
                // 3D wall height — the one thing a 2D wall lacks. Draw walls in 2D, then
                // right-click a selection → "Make 3D wall"; they rise to this height and
                // keep their own thickness. Kept in the 3D layer, not cad_kernel's core.
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("wall height").small().weak());
                    ui.add(egui::Slider::new(&mut self.factory.wall_height, 0.5..=6.0).suffix(" m"));
                });
                if self.factory.zoom_mode != crate::factory::ZoomMode::Off
                    || self.factory.place_pending.is_some()
                {
                    ui.label(
                        egui::RichText::new(&self.factory.status)
                            .small()
                            .color(egui::Color32::from_rgb(120, 200, 255)),
                    );
                }
                // Selected wall — a live editor: promoted walls stay ALIVE, so re-select
                // one and its height re-derives on the fly. (Rake/lean waits on a kernel
                // tilt DOF — a Feature is axis-aligned today.)
                if self.factory.selection.len() == 1 {
                    let fid = self.factory.selection[0];
                    if let Some(wi) = self.factory.wall_index(fid) {
                        let mut h = self.factory.walls[wi].height;
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("▸ this wall")
                                    .small()
                                    .color(egui::Color32::from_rgb(120, 200, 140)),
                            );
                            if ui.add(egui::Slider::new(&mut h, 0.5..=6.0).suffix(" m")).changed() {
                                self.factory.set_wall_height(fid, h);
                            }
                        });
                    }
                }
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
                let mut return_after_click = false; // a running 3D op consumed the click
                let orbiting = resp.dragged_by(egui::PointerButton::Middle)
                    || (alt && resp.dragged_by(egui::PointerButton::Secondary));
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
                        self.factory.cam_dist =
                            (self.factory.cam_dist * (1.0 - scroll * 0.0015)).clamp(0.4, 400.0);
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
                            ));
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
                                self.factory.cam_dist =
                                    (self.factory.cam_dist * (1.0 + dy * 0.006)).clamp(0.4, 400.0);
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

                // ---- corner NAV GIZMO — THE VIEW CUBE ----
                // A foreground Area top-right of the viewport, so it takes clicks before the
                // orbit/select handler underneath. Click a FACE to snap to that view
                // (Top/Bottom/Front/Back/Left/Right — the face under the cursor lights up and
                // carries its name), DRAG to orbit, DOUBLE-CLICK for isometric. The ring + dot
                // show the live heading.
                //
                // Just the circle, floating (owner, 2026-07-23): no panel chrome and no button
                // row. Zoom is not lost — it lives on the `z` command (window / extents /
                // previous / scale) and the wheel dolly, exactly as in 2D.
                egui::Area::new(egui::Id::new("factory_nav_gizmo"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(egui::pos2(rect.right() - 128.0, rect.top() + 8.0))
                    .show(ui.ctx(), |ui| {
                        use crate::factory::StdView::*;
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
                // ---- LEFT CLICK = SELECT (never camera) ----------------------
                // Part B of the mouse rule: the left button is the selector. Shift
                // adds, a click on empty space clears. The camera is untouched.
                if resp.clicked() {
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
                if resp.clicked() && !return_after_click {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let add = ui.input(|i| i.modifiers.shift);
                        match self.factory.pick_feature(pos, rect, &mvp) {
                            Some(id) => {
                                if add {
                                    if !self.factory.selection.contains(&id) {
                                        self.factory.selection.push(id);
                                    }
                                } else {
                                    self.factory.selection = vec![id];
                                }
                            }
                            None => {
                                if !add {
                                    self.factory.selection.clear();
                                }
                            }
                        }
                        self.factory_note(format!(
                            "3D select → {:?}",
                            self.factory.selection
                        ));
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

                let verts = self.factory.scene_verts();
                let mut lines = self.factory.overlay_lines();
                lines.extend(self.factory.sketch_lines()); // 2D work, lifted onto its plane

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
// Shared 3D/viewport free functions — moved out of `app.rs` during the
// 3d-factory port (they are 3D-only, so they belong here, not in the 2D file).
// Verbatim from 3D_Factory app.rs.
// ===========================================================================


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

/// The 3D-Factory nav-cube gizmo (the "VIEW" icon): a glowing wireframe cube shown in the
/// LIVE camera orientation, inside an orbit ring with a heading dot. Purely painted — the
/// caller senses the drag (horizontal = yaw, vertical = pitch) and orbits the camera.
/// The nav cube's screen basis — `(f, right, up)`, where `f` points target→eye.
///
/// This MUST match `light3d::mvp`'s camera, or the cube shows a MIRROR IMAGE of the scene.
/// `mvp` builds `Mat4::look_at_rh`, whose screen-right is `cross(forward, up)` with
/// `forward = −f`. The cube used to compute `f × Z` — the **opposite sign** — so every view
/// was flipped left-for-right. On a bare wireframe that is invisible (a mirrored cube still
/// looks like a cube); it only became obvious once the faces were labelled and RIGHT showed
/// up on the left (owner, 2026-07-23). The `up` flip near the poles mirrors `mvp`'s own
/// look_at degeneracy guard, so Top and Bottom agree with the scene too.
fn nav_cube_basis(yaw: f32, pitch: f32) -> (glam::Vec3, glam::Vec3, glam::Vec3) {
    use glam::Vec3;
    let (cp, sp) = (pitch.cos(), pitch.sin());
    let (cy, sy) = (yaw.cos(), yaw.sin());
    let f = Vec3::new(cp * cy, cp * sy, sp); // target → eye
    let fwd = -f; // the direction the camera looks
    let up_ref = if sp.abs() > 0.999 { Vec3::Y } else { Vec3::Z }; // same guard as light3d::mvp
    let r = {
        let x = fwd.cross(up_ref);
        if x.length() < 1e-4 { Vec3::X } else { x.normalize() }
    };
    let u = r.cross(fwd).normalize();
    (f, r, u)
}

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
    let (f, r, u) = nav_cube_basis(yaw, pitch);

    // Orbit ring + heading dot.
    let ring = egui::Color32::from_rgba_unmultiplied(120, 200, 255, 170);
    painter.circle_stroke(c, radius, egui::Stroke::new(1.6, ring));
    // Mirrored along with the cube basis above, so the heading marker stays on the same side
    // as the face it belongs to.
    let ha = yaw - std::f32::consts::FRAC_PI_2;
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

    // FACE LABELS (owner, 2026-07-23) — the cube names the side you are looking at, so the
    // click target is unambiguous. Drawn LAST so they sit on top of the edges. Only
    // front-facing faces are labelled: you cannot read a hidden face, and a face that is
    // nearly edge-on is skipped because its projection is too thin to hold the text. The
    // face centre in cube-local space IS its unit normal (the cube spans [-1,1]³), so it
    // projects with the same basis as the corners — labels track the orbit exactly.
    let labels: [(usize, &str); 6] = [
        (1, "TOP"), (0, "BOTTOM"), (2, "FRONT"), (3, "BACK"), (5, "RIGHT"), (4, "LEFT"),
    ];
    let hl_face = highlight.map(|hv| {
        use crate::factory::StdView as V;
        match hv {
            V::Bottom => 0usize, V::Top => 1, V::Front => 2,
            V::Back => 3, V::Left => 4, V::Right => 5,
            V::Iso => usize::MAX,
        }
    });
    for (k, name) in labels {
        let d = face_n[k].dot(f);
        if d <= 0.30 {
            continue; // back-facing, or too oblique to read
        }
        let n = face_n[k];
        let pos = egui::pos2(c.x + n.dot(r) * s, c.y - n.dot(u) * s);
        // Shrink the longer names so they stay inside the face at this gizmo size.
        let fs = (s * 0.30).clamp(7.0, 12.0) * if name.len() > 4 { 0.82 } else { 1.0 };
        let col = if hl_face == Some(k) {
            egui::Color32::from_rgb(240, 250, 255) // the hovered face reads brightest
        } else {
            // Fade with obliquity so a face turning away dims out instead of popping.
            let a = (120.0 + 135.0 * d).min(255.0) as u8;
            egui::Color32::from_rgba_unmultiplied(190, 230, 255, a)
        };
        painter.text(pos, egui::Align2::CENTER_CENTER, name, egui::FontId::monospace(fs), col);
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
    // Same basis as `draw_nav_cube` (shared helper), so the pick lands on the face you see.
    let (f, r, u) = nav_cube_basis(yaw, pitch);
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
}

#[cfg(test)]
mod nav_cube_tests {
    use super::*;
    use crate::factory::StdView;

    #[test]
    fn clicking_the_front_face_centre_snaps_to_that_view() {
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(120.0, 120.0));
        // yaw=0, pitch=0 → camera on +X looking at the origin = the RIGHT view; the +X
        // face is the only front face and projects onto the cube centre.
        assert_eq!(nav_cube_pick(rect, 0.0, 0.0, rect.center()), Some(StdView::Right));
    }

    #[test]
    fn a_point_out_on_the_ring_picks_nothing() {
        let rect = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(120.0, 120.0));
        assert_eq!(nav_cube_pick(rect, 0.0, 0.0, egui::pos2(2.0, 2.0)), None);
    }

    /// The cube must not MIRROR the scene. Its basis has to match `light3d::mvp`
    /// (`look_at_rh`, screen-right = `cross(forward, up)`); the old `f × Z` was the opposite
    /// sign, which put RIGHT on the left in isometric (owner, 2026-07-23).
    #[test]
    fn basis_matches_the_scene_camera_not_its_mirror() {
        use glam::Vec3;
        for &(yaw, pitch) in &[(0.0f32, 0.0f32), (-0.785, 0.6155), (1.2, -0.4)] {
            let (f, r, u) = nav_cube_basis(yaw, pitch);
            // Reproduce mvp's camera independently.
            let fwd = -f;
            let up_ref = if f.z.abs() > 0.999 { Vec3::Y } else { Vec3::Z };
            let want_r = fwd.cross(up_ref).normalize();
            assert!((r - want_r).length() < 1e-5, "screen-right must match look_at_rh");
            assert!((u - want_r.cross(fwd).normalize()).length() < 1e-5, "screen-up too");
            assert!(r.dot(f).abs() < 1e-5, "right ⟂ view direction");
        }
    }

    /// In the default isometric, RIGHT sits on the RIGHT and FRONT on the LEFT — the
    /// standard SE-iso reading. This is the exact symptom that exposed the mirror.
    #[test]
    fn iso_puts_right_on_the_right_and_front_on_the_left() {
        use glam::Vec3;
        let mut st = crate::factory::FactoryState::default();
        st.set_view(StdView::Iso);
        let (f, r, _u) = nav_cube_basis(st.cam_yaw, st.cam_pitch);
        let screen_x = |n: Vec3| n.dot(r);
        // All three are front-facing in iso...
        for n in [Vec3::X, -Vec3::Y, Vec3::Z] {
            assert!(n.dot(f) > 0.0, "{n:?} should face the eye in iso");
        }
        // ...and RIGHT (+X) is to the right of FRONT (−Y).
        assert!(screen_x(Vec3::X) > 0.0, "RIGHT face must project to the right");
        assert!(screen_x(-Vec3::Y) < 0.0, "FRONT face must project to the left");
    }
}

// ---- shared cursor constants (moved out of app.rs with the cursor fns) ----

/// Pickbox half-edge, px. (`PkBxSz` is the user-facing SYSVAR for the 2D pick
/// tolerance; these are the on-screen glyph dimensions.)
const CUR_PICK_HALF: f32 = 7.0;
/// Crosshair arm half-length, px.
const CUR_ARM: f32 = 14.0;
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

// ===========================================================================
// The plugin façade — how the 3D Factory attaches to the app.
//
// Everything above is 3D behaviour on `CadApp`. This is the ONLY thing the host
// knows about: a `Plugin` impl whose hooks forward to those methods. Adding a
// new 3D surface means adding a method above and one line here — `app.rs` never
// changes again. See `plugin.rs` for the seam's rationale.
// ===========================================================================

/// The 3D Factory / SIMLUX extension. Zero-sized: all state lives on `CadApp`
/// (`factory`, `light`, `light3d_renderer`, `active_view`) because the 3D layer
/// needs the app's document and 2D toolset — a plugin-owned state blob would
/// just be an extra indirection to the same data.
#[derive(Default)]
pub struct Factory3dPlugin;

impl crate::plugin::Plugin for Factory3dPlugin {
    fn id(&self) -> &'static str { "hsi.factory3d" }

    /// The four already-ported panel renderers. These were dead code until this
    /// hook existed — the structural port landed them, this makes them reachable.
    fn panels(&mut self, app: &mut CadApp, ctx: &egui::Context) {
        app.render_light_panel(ctx);
        app.render_light_3d_panel(ctx);
        app.render_factory_panel(ctx);
        app.render_draw3d_dialog(ctx);
    }

    /// The plugin's own top-level menu. The 2D menu bar knows nothing about it —
    /// it just calls `menu()` on whatever is registered.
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
            app.factory_planes_menu(ui);
        });
    }

    /// Typed commands the 3D layer owns. Returning `true` means the 2D parser
    /// never sees the input — that is how a plugin adds behaviour without
    /// touching `run_command`'s match chain.
    fn command(&mut self, app: &mut CadApp, raw: &str) -> bool {
        let lc = raw.trim().to_ascii_lowercase();
        // `insert plane <name>` — flatten a plane's sketch into the flat model.
        if let Some(rest) = lc.strip_prefix("insert plane").or_else(|| lc.strip_prefix("insplane")) {
            let wanted = rest.trim();
            if wanted.is_empty() {
                let names: Vec<&str> = app.factory.model.planes.iter()
                    .map(|p| p.name.as_str()).collect();
                app.history.push(format!("  ! insert plane <name> — known planes: {}",
                    if names.is_empty() { "(none yet)".to_string() } else { names.join(", ") }));
                return true;
            }
            match app.factory.model.plane_by_name(wanted) {
                Some(id) => {
                    let (n, name) = app.factory_flatten_plane(id);
                    if n == 0 {
                        app.history.push(format!("  ! plane '{name}' has nothing drawn on it yet"));
                    }
                }
                None => app.history.push(format!("  ! no plane named '{wanted}'")),
            }
            return true;
        }
        // `plane <name>` — enter that plane's sketch (full 2D toolset on it).
        if let Some(rest) = lc.strip_prefix("plane ") {
            let wanted = rest.trim();
            if let Some(id) = app.factory.model.plane_by_name(wanted) {
                let frame = app.factory.model.frame_of(id);
                app.factory_enter_sketch(frame);
                return true;
            }
            app.history.push(format!("  ! no plane named '{wanted}'"));
            return true;
        }
        false
    }

    /// Persist planes + sketches into the `.simlux.json` sidecar.
    ///
    /// Sidecar, never the drawing: a file saved by the 3D build must stay
    /// perfectly readable by the stable 2D build, which knows nothing about
    /// planes. That is the same rule the rest of SIMLUX state follows.
    fn on_save(&mut self, app: &mut CadApp, path: &std::path::Path) {
        // Fold the live sketch back into the model first, or the drawing you are
        // *currently* on would be the one that fails to save.
        let reopen = app.factory.session.as_ref()
            .map(|s| app.factory.model.sketches[s.idx].plane);
        if reopen.is_some() { app.factory_exit_sketch(); }

        let mut cfg = crate::simlux_io::load(path).ok().flatten().unwrap_or_default();
        cfg.planes = app.factory.model.planes.clone();
        cfg.next_plane_id = app.factory.model.next_plane_id;
        cfg.sketches.clear();
        for sk in &app.factory.model.sketches {
            if sk.doc.dobjects.is_empty() { continue; }   // don't persist empties
            let bytes = cad_io::rsm::write_rsm(&sk.doc);
            cfg.sketches.insert(sk.plane, crate::simlux_io::to_hex(&bytes));
        }
        let n = cfg.sketches.len();
        match crate::simlux_io::save(path, &cfg) {
            Ok(p) => if n > 0 || !cfg.planes.is_empty() {
                app.history.push(format!(
                    "  ⬓ 3D: {} plane(s), {} sketch(es) → {}",
                    cfg.planes.len(), n, p.display()));
            },
            Err(e) => app.history.push(format!("  ! 3D sidecar save failed: {e}")),
        }
        if let Some(pid) = reopen {
            let f = app.factory.model.frame_of(pid);
            app.factory_enter_sketch(f);
        }
    }

    /// Reload planes + sketches from the sidecar.
    fn on_open(&mut self, app: &mut CadApp, path: &std::path::Path) {
        app.factory.model.planes.clear();
        app.factory.model.sketches.clear();
        let Ok(Some(cfg)) = crate::simlux_io::load(path) else { return; };
        app.factory.model.planes = cfg.planes;
        // Never let the counter fall behind what was loaded, or a new plane
        // could be handed an id a loaded plane already owns.
        let max_id = app.factory.model.planes.iter().map(|p| p.id).max().unwrap_or(0);
        app.factory.model.next_plane_id = cfg.next_plane_id.max(max_id + 1);
        let mut loaded = 0usize;
        for (pid, hex) in &cfg.sketches {
            let Some(bytes) = crate::simlux_io::from_hex(hex) else {
                app.history.push(format!("  ! 3D: sketch for plane {pid} is corrupt — skipped"));
                continue;
            };
            match cad_io::rsm::read_rsm(&bytes) {
                Ok(doc) => {
                    let i = app.factory.model.sketch_for(*pid);
                    app.factory.model.sketches[i].doc = doc;
                    loaded += 1;
                }
                Err(e) => app.history.push(format!("  ! 3D: sketch for plane {pid}: {e}")),
            }
        }
        if !app.factory.model.planes.is_empty() {
            app.history.push(format!(
                "  ⬓ 3D: restored {} plane(s), {loaded} sketch(es)",
                app.factory.model.planes.len()));
            app.factory.dirty = true;
        }
    }

    /// Esc / Enter, offered before the app's own cascade.
    fn key(&mut self, app: &mut CadApp, key: crate::plugin::PluginKey) -> bool {
        match key {
            // Esc closes an open sketch — but ONLY once the 2D side is idle, so
            // the first Esc still cancels whatever tool/command is mid-flight on
            // the plane and a second one leaves the sketch. One Esc, one
            // transition (`feedback_rust_cad_user_terminates_sessions`).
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

impl CadApp {
    /// **Flatten a plane's sketch into the pure-2D model.**
    ///
    /// "If we want to insert into a pure 2D model we just insert the plane — we
    /// flatten it onto our 2D general plane."
    ///
    /// Sketch geometry is ALREADY 2D: it lives in the plane's own `(u, v)`
    /// space. So flattening is a **copy, not a projection** — no transform, no
    /// precision loss, no distortion. The plane's 3D tilt is simply dropped,
    /// which is the whole point: the flat model has no planes.
    ///
    /// The inserted geometry lands on a 2D **layer named after the plane**, so
    /// the flat drawing keeps a human-readable record of where it came from —
    /// reusing the layer system that already exists rather than teaching 2D
    /// about planes. Handles are freshly minted (`duplicate_dobjects`), so
    /// inserted geometry can never collide with what is already in the document
    /// and any hatch keeps its boundary references.
    ///
    /// Returns `(inserted_count, layer_name)`.
    pub(crate) fn factory_flatten_plane(&mut self, plane: cad_solid::PlaneId) -> (usize, String) {
        let Some(np) = self.factory.model.plane(plane) else {
            return (0, String::new());
        };
        let name = np.name.clone();
        let Some(sk) = self.factory.model.sketch_of(plane) else {
            return (0, name);
        };
        let sources: Vec<DObject> = sk.doc.dobjects.clone();
        if sources.is_empty() { return (0, name); }

        self.snapshot_doc();
        // A layer per plane — created on first insert, reused afterwards.
        let layer = self.doc.layers.find(&name).unwrap_or_else(|| {
            // `layer_zero()` is the kernel's canonical "fresh layer" constructor
            // (there is no Default impl); rename it to the plane.
            let mut l = cad_kernel::Layer::layer_zero();
            l.name = name.clone();
            self.doc.layers.add(l)
        });
        // Identity transform: uv IS xy. (This is why flatten is cheap.)
        let copies = duplicate_dobjects(&sources, |g| g.clone());
        let n = copies.len();
        for mut d in copies {
            d.style.layer = layer;
            self.doc.push(d);
        }
        self.intersections.clear();
        self.index_dirty = true;
        self.gpu_dirty = true;
        self.history.push(format!(
            "  ⬓ insert plane '{name}' → {n} object(s) flattened onto layer '{name}'"));
        (n, name)
    }

    /// The PLANES section of the 3D Factory menu — where named planes become
    /// visible and pickable.
    ///
    /// This is the human half of the plane model: the geometry (`Frame`) does all
    /// the maths, while this list is how a plane is *chosen*. Entering one opens
    /// that plane's single sketch, so the drawing you left is the drawing you
    /// come back to.
    fn factory_planes_menu(&mut self, ui: &mut egui::Ui) {
        ui.label(egui::RichText::new("PLANES").small().weak());
        // Seed the three world planes on first use so there is always something
        // to draw on (named, so they read as places rather than equations).
        if self.factory.model.planes.is_empty() {
            for (name, normal) in [
                ("Ground",     glam::Vec3::Z),
                ("Front wall", glam::Vec3::Y),
                ("Side wall",  glam::Vec3::X),
            ] {
                let f = cad_solid::Frame::from_point_normal(glam::Vec3::ZERO, normal);
                self.factory.model.add_plane(name, f.canonical());
            }
        }
        let active_plane = self.factory.session.as_ref()
            .map(|s| self.factory.model.sketches[s.idx].plane);
        let mut enter: Option<cad_solid::PlaneId> = None;
        let planes: Vec<(cad_solid::PlaneId, String, usize)> = self.factory.model.planes.iter()
            .map(|p| {
                let n = self.factory.model.sketch_of(p.id)
                    .map_or(0, |s| s.doc.dobjects.len());
                (p.id, p.name.clone(), n)
            })
            .collect();
        for (id, name, count) in planes {
            let is_active = active_plane == Some(id);
            // "· 4" = objects already drawn on that plane, so an occupied plane
            // is obvious before you enter it.
            let label = if count > 0 { format!("  {name}   · {count}") } else { format!("  {name}") };
            if ui.selectable_label(is_active, label)
                .on_hover_text("Draw on this plane with the FULL 2D toolset")
                .clicked()
            {
                enter = Some(id);
            }
        }
        if let Some(id) = enter {
            let frame = self.factory.model.frame_of(id);
            self.factory_enter_sketch(frame);
            ui.close_menu();
        }
        if self.factory.session.is_some() {
            ui.separator();
            if ui.button("  ✓  Finish sketch").clicked() {
                self.factory_exit_sketch();
                ui.close_menu();
            }
        }
    }
}
