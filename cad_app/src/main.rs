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
mod plugin;       // plugin host (empty without `factory3d`; costs nothing)
// ---- 3D-FACTORY PLUGIN (feature-gated) --------------------------------------
// The 3D layer. ADDITIVE modules with no upstream counterpart, so they never
// conflict when `main` is merged down — and compiled ONLY with `--features
// factory3d`, so the stable 2D binary contains none of it. The `impl CadApp`
// half lives in `app/factory3d.rs` (a CHILD of `app`, so it can reach CadApp's
// private fields), keeping `app.rs` itself nearly untouched.
#[cfg(feature = "factory3d")] mod factory;      // planes, sketches, CSG state
#[cfg(feature = "factory3d")] mod light;        // SIMLUX lighting panel state
#[cfg(feature = "factory3d")] mod light3d;      // offscreen-FBO OpenGL 3D viewport
#[cfg(feature = "factory3d")] mod simlux_io;    // .simlux.json sidecar
#[cfg(feature = "factory3d")] mod mesh_io;      // OBJ / 3DS furniture import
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
