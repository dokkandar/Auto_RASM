mod aci_picker;
mod app;
mod command;
mod dbg_recorder;
mod dock;
mod gpu;
mod hatch_trace;
mod layer_glyphs;
mod param_editor;
mod settings;
mod theme;
mod varreg;
// ---- 3D-FACTORY BRANCH ONLY -------------------------------------------------
// The 3D layer. These are ADDITIVE modules with no upstream counterpart, so they
// never conflict when `main` is merged down. The `impl CadApp` half of the
// integration lives in `app/factory3d.rs` (a CHILD of `app`, so it can reach
// CadApp's private fields) — keeping `app.rs` itself nearly untouched.
mod factory;      // 3D Factory — cad_solid wired into the app (planes, sketches, CSG)
mod light;        // SIMLUX lighting panel state
mod light3d;      // offscreen-FBO OpenGL 3D viewport
mod simlux_io;    // .simlux.json sidecar
// wall feature logic now lives in the `cad_wall` crate (see ARCHITECTURE.md).

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_title("AutoRASM 2026"),
        ..Default::default()
    };
    eframe::run_native(
        "rust_cad",
        options,
        Box::new(|cc| {
            // Load Geist + JetBrains Mono before the first frame (THEME_SYSTEM §5.7).
            theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(app::CadApp::default()))
        }),
    )
}
