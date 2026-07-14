mod aci_picker;
mod app;
mod command;
mod dbg_recorder;
mod dock;
mod gpu;
mod hatch_trace;
mod param_editor;
mod settings;
mod theme;
mod varreg;
// wall feature logic now lives in the `cad_wall` crate (see ARCHITECTURE.md).

fn main() -> Result<(), eframe::Error> {
    // Debug aid: capture any Rust panic (unwrap, index, egui debug-assert,
    // RefCell double-borrow, etc.) to a file next to the exe, even when stderr
    // isn't visible. Written before the default hook so we always get it.
    {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let bt = std::backtrace::Backtrace::force_capture();
            let msg = format!(
                "=== PANIC ===\n{}\nlocation: {:?}\n\nbacktrace:\n{}\n",
                info,
                info.location(),
                bt);
            let _ = std::fs::write("panic_log.txt", &msg);
            prev(info);
        }));
    }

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
