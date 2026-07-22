//! cad_text — TTF text rendering engine for RUST-AutoRASM.
//!
//! Produces **world-space** glyph geometry (fill triangles + outline segments)
//! for a text string. The app packs these into the existing GPU fill
//! (`FillVertex`) and line (`LineInstance`) pipelines, so text rides the same
//! B25 render cache as every other primitive — no bespoke text pipeline.
//!
//! Design + rationale: `kernel mentor MD/TEXT_GPU_TTF_PLAN.md`.
//!
//! Kernel independence: nothing here is stored on `cad_kernel::Text`. The glyph
//! cache lives in the app layer (keyed by handle), so the kernel entity stays
//! pure `Send + Sync` data and there is no `cad_kernel ⇄ cad_text` cycle.
//!
//! **Phase 0 (this file): public API as compiling stubs.** The real engine
//! (font enumeration + shaping + tessellation) arrives in Phase 1.

use std::collections::HashMap;

use cad_kernel::Vec2;
// Reuse the kernel's alignment enums — one source of truth, no conversion.
pub use cad_kernel::text::{HAlign, VAlign};

mod font;
mod render;

use font::FontIndex;
use render::TextRenderer;

/// How a glyph is drawn: solid triangle fill, or stroked outline only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillMode {
    Fill,
    Outline,
}

impl Default for FillMode {
    fn default() -> Self {
        FillMode::Fill
    }
}

/// World-space glyph geometry for one rendered string — final coordinates with
/// position, height scale, rotation, and alignment already baked in. The app
/// only has to add `world_offset` and a packed color when emitting instances.
#[derive(Clone, Debug)]
pub struct RenderedGlyphs {
    /// Triangle soup: each entry is one filled triangle (3 world points).
    pub fills: Vec<[Vec2; 3]>,
    /// Glyph perimeter as CLOSED contours (each a world-space polyline; the
    /// caller closes it). Used to anti-alias the fill edge and to draw
    /// outline-mode / bold strokes with proper joins.
    pub outlines: Vec<Vec<Vec2>>,
    /// World-space bounding box `(min, max)` of the rendered text
    /// (`(ZERO, ZERO)` for empty input).
    pub bbox: (Vec2, Vec2),
    /// Widest line's shaped pen ADVANCE in world units (includes trailing-space
    /// advance, unlike `bbox` which is ink-only). Lets callers position text
    /// that follows — e.g. to trim an underline past a list marker.
    pub advance: f64,
}

impl Default for RenderedGlyphs {
    // `Vec2` has no `Default` derive, so the bbox tuple can't either — spell it.
    fn default() -> Self {
        RenderedGlyphs {
            fills: Vec::new(),
            outlines: Vec::new(),
            bbox: (Vec2::ZERO, Vec2::ZERO),
            advance: 0.0,
        }
    }
}

impl RenderedGlyphs {
    /// True when nothing was produced (empty string, missing font, or a
    /// height that rounds below the render threshold).
    pub fn is_empty(&self) -> bool {
        self.fills.is_empty() && self.outlines.is_empty()
    }
}

/// Everything needed to render one string. The app's per-handle cache key
/// mirrors these fields, so identical requests reuse cached geometry.
#[derive(Clone, Copy, Debug)]
pub struct TextRequest<'a> {
    pub text: &'a str,
    /// Font family name (as chosen in the text style / dialog). An unknown name
    /// falls back to the embedded font.
    pub font_name: &'a str,
    /// Anchor point in world coordinates.
    pub position: Vec2,
    /// Cap height in world units.
    pub height: f64,
    /// Rotation in radians, CCW about `position`.
    pub angle: f64,
    pub h_align: HAlign,
    pub v_align: VAlign,
    pub fill_mode: FillMode,
    /// Italic shear angle in radians (from the text style's `oblique`). 0 =
    /// upright. Applied as an x-shear proportional to height.
    pub slant: f64,
    /// Horizontal scale (the style's `width_factor`). 1.0 = normal.
    pub x_scale: f64,
}

/// Global font registry + per-font renderers.
///
/// Scans the system font directories once, then lazily loads + caches a
/// `TextRenderer` per resolved font file. A requested family that isn't found
/// falls back to the system default (see `FontIndex`).
pub struct FontManager {
    index: FontIndex,
    /// Loaded renderers keyed by resolved file path (so two family names that
    /// resolve to the same file share one renderer + glyph cache).
    loaded: HashMap<std::path::PathBuf, Option<TextRenderer>>,
}

impl FontManager {
    /// Build the manager and enumerate available fonts (one-time scan).
    pub fn new() -> Self {
        FontManager {
            index: FontIndex::scan(),
            loaded: HashMap::new(),
        }
    }

    /// Family names available to the picker (sorted, lowercased in P1).
    pub fn names(&self) -> Vec<String> {
        self.index.names()
    }

    /// True when at least one usable system font was found. When false, callers
    /// should stay on the CPU `painter.text` fallback.
    pub fn is_ready(&self) -> bool {
        self.index.default_key.is_some()
    }

    /// Render `req` to world-space glyph geometry. Returns an empty result when
    /// no font is available (→ the app uses the CPU fallback) or the string is
    /// empty.
    pub fn render(&mut self, req: &TextRequest<'_>) -> RenderedGlyphs {
        let path = match self.index.resolve(req.font_name) {
            Some(p) => p.clone(),
            None => return RenderedGlyphs::default(),
        };
        // Lazily load + parse the font on first use; cache success OR failure so
        // we don't re-read a bad file every frame.
        if !self.loaded.contains_key(&path) {
            let renderer = std::fs::read(&path)
                .ok()
                .and_then(TextRenderer::from_bytes);
            self.loaded.insert(path.clone(), renderer);
        }
        match self.loaded.get_mut(&path) {
            Some(Some(r)) => r.render(req),
            _ => RenderedGlyphs::default(),
        }
    }
}

impl Default for FontManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req<'a>(text: &'a str, fill: FillMode) -> TextRequest<'a> {
        TextRequest {
            text,
            font_name: "standard", // unknown → default font
            position: Vec2::new(100.0, 50.0),
            height: 10.0,
            angle: 0.0,
            h_align: HAlign::Left,
            v_align: VAlign::Baseline,
            fill_mode: fill,
            slant: 0.0,
            x_scale: 1.0,
        }
    }

    #[test]
    fn empty_string_renders_nothing() {
        let mut fm = FontManager::new();
        assert!(fm.render(&req("", FillMode::Fill)).is_empty());
    }

    #[test]
    fn hello_produces_geometry_when_a_font_exists() {
        let mut fm = FontManager::new();
        if !fm.is_ready() {
            // No system fonts on this machine — nothing to assert.
            return;
        }
        let filled = fm.render(&req("Hello", FillMode::Fill));
        assert!(!filled.fills.is_empty(), "fill mode should emit triangles");
        // bbox should be near the anchor and non-degenerate.
        let (min, max) = filled.bbox;
        assert!(max.x > min.x && max.y > min.y, "bbox must be non-empty");

        let stroked = fm.render(&req("Hello", FillMode::Outline));
        assert!(
            !stroked.outlines.is_empty(),
            "outline mode should emit segments"
        );
    }

    #[test]
    fn curvy_glyph_is_smooth_not_faceted() {
        // A curvy glyph ('O') must flatten to MANY points — if curves were being
        // dropped (the faceting bug), a contour would have only a handful.
        let mut fm = FontManager::new();
        if !fm.is_ready() {
            return;
        }
        let g = fm.render(&req("O", FillMode::Outline));
        let max_pts = g.outlines.iter().map(|c| c.len()).max().unwrap_or(0);
        assert!(
            max_pts >= 32,
            "curve should flatten smoothly, got only {max_pts} points"
        );
    }
}
