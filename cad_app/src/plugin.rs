//! plugin.rs — the extension seam.
//!
//! **Why this exists.** 2D is a stable product; 3D is ongoing research. Rather
//! than sprinkling 3D calls through `app.rs` (the file upstream rewrites
//! hardest), the app exposes ONE small host: a `Plugin` trait plus a
//! `Vec<Box<dyn Plugin>>` on `CadApp`, dispatched from a handful of one-line
//! call sites. After that seam exists, a plugin never touches `app.rs` again.
//!
//! This is `PLUGIN_API.md`'s **P2** step ("dogfood the Extension API in-tree"),
//! kept deliberately FFI-expressible (§5) so the P3 `.so` loader can be added
//! later without redesign: ids are stable strings, dispatch is by handle/`&str`
//! rather than Rust closures crossing a boundary.
//!
//! **This file is NOT feature-gated.** An empty plugin list costs nothing, and
//! keeping the host unconditional means the 2D build and the 3D build differ
//! only by *what registers*, never by whether the seam exists.
//!
//! **Borrow discipline.** Every hook takes `&mut CadApp` while the plugin
//! itself lives *in* `CadApp`. Call sites therefore use the take/iterate/restore
//! dance in [`CadApp::with_plugins`] — never borrow `self.plugins` and `self`
//! at once.

use crate::app::CadApp;

/// A key event a plugin may consume before the app's own handling.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PluginKey {
    /// Esc — cancel the innermost thing this plugin owns (one per press).
    Escape,
    /// Enter on an empty command line — confirm/advance.
    Enter,
}

/// An in-tree extension. Every hook has a default no-op, so a plugin implements
/// only what it needs and gains new hooks for free.
///
/// Hooks returning `bool` are **consumers**: `true` means "I handled this; stop".
#[allow(unused_variables)]
pub trait Plugin {
    /// Stable, unique id (`"hsi.factory3d"`). Reserved for the future
    /// per-source registration/unload of `PLUGIN_API.md` §2.
    fn id(&self) -> &'static str;

    /// Draw free-floating windows / dialogs. Called once per frame.
    fn panels(&mut self, app: &mut CadApp, ctx: &egui::Context) {}

    /// Contribute entries to the Tools menu.
    fn menu(&mut self, app: &mut CadApp, ui: &mut egui::Ui) {}

    /// Paint over the 2D canvas (overlays, viewport frames).
    fn canvas(&mut self, app: &mut CadApp, painter: &egui::Painter, rect: egui::Rect) {}

    /// Offer a typed command. Return `true` if consumed, so the 2D parser
    /// never sees it. This is the only way a plugin adds behaviour today —
    /// `CommandRegistry` is metadata-only and execution is a match chain.
    fn command(&mut self, app: &mut CadApp, raw: &str) -> bool { false }

    /// Offer Esc / Enter. Return `true` if consumed.
    fn key(&mut self, app: &mut CadApp, key: PluginKey) -> bool { false }

    /// The drawing was just saved to `path`. Persist plugin-owned state in a
    /// SIDECAR beside it — never inside the drawing, so a file written by the
    /// 3D build stays readable by the plain 2D build.
    fn on_save(&mut self, app: &mut CadApp, path: &std::path::Path) {}

    /// The drawing at `path` was just opened. Load the sidecar back.
    fn on_open(&mut self, app: &mut CadApp, path: &std::path::Path) {}
}

impl CadApp {
    /// Run `f` over every registered plugin with `&mut CadApp` available.
    ///
    /// Takes the plugin list out of `self` for the duration and puts it back
    /// afterwards, which is what makes `&mut CadApp` legal inside the loop.
    /// Restoration appends any plugins registered *during* the callback, so a
    /// plugin that registers another is not silently dropped.
    pub(crate) fn with_plugins<F: FnMut(&mut Box<dyn Plugin>, &mut CadApp)>(&mut self, mut f: F) {
        if self.plugins.is_empty() { return; }
        let mut taken = std::mem::take(&mut self.plugins);
        for p in taken.iter_mut() { f(p, self); }
        taken.append(&mut self.plugins);   // keep anything registered meanwhile
        self.plugins = taken;
    }

    /// Register the built-in plugins. Called once from `CadApp::default`.
    pub(crate) fn register_plugins(&mut self) {
        #[cfg(feature = "factory3d")]
        self.plugins.push(Box::new(crate::app::factory3d::Factory3dPlugin::default()));
    }
}
