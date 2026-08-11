//! SIMLUX sidecar persistence — `<drawing>.simlux.json` beside the `.rsm`/`.dxf`.
//!
//! All SIMLUX-specific state (which layers extrude in 3D + their heights, the
//! load-once IES library, the LUX-block→IES map, materials, ray settings) lives
//! here, NOT in the (2D) `cad_kernel` document. Keyed by STABLE NAMES (layer
//! name, profile name, block-def name) so it survives save/reopen even though
//! layer/block ids are positional. `cad_kernel` / `cad_io` stay UNTOUCHED
//! (decision D5, SIMLUX_LUX_WORKFLOW.md).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use cad_light::{IesProfile, Material, RaySettings};
use serde::{Deserialize, Serialize};

/// Everything SIMLUX persists next to a drawing.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SimluxConfig {
    /// Layer NAME → extrude height (m). Presence ⇒ "use for 3D".
    #[serde(default)]
    pub layers_3d: BTreeMap<String, f32>,
    /// IES library — profile name → profile. Entered ONCE, referenced by name.
    #[serde(default)]
    pub ies_library: BTreeMap<String, IesProfile>,
    /// Selected / active IES profile name.
    #[serde(default)]
    pub active_profile: String,
    /// LUX block DEFINITION name → IES profile name (Slice 3; type-level D4).
    #[serde(default)]
    pub lux_block_ies: BTreeMap<String, String>,
    /// Surface materials [floor, wall, ceiling].
    #[serde(default)]
    pub materials: Vec<Material>,
    /// Ray-tracer controls.
    #[serde(default)]
    pub settings: RaySettings,
    /// Default room height + work-plane height + grid cell size (metres).
    #[serde(default)]
    pub room_height: f32,
    #[serde(default)]
    pub plane_height: f32,
    #[serde(default)]
    pub cell_size: f32,
    /// APP-LAYER wall-style extension: wall-style NAME → centerline linetype NAME.
    /// Keyed by name (like everything else here) so it survives save/reopen even though
    /// style/linetype ids are positional. Kept out of cad_kernel's `WallStyle` (D5).
    #[serde(default)]
    pub wall_centerline: BTreeMap<String, String>,

    // ---- 3D FACTORY: named planes + their per-plane 2D sketches ------------
    /// The named construction planes (id + name + frame). Plain serde.
    #[serde(default)]
    pub planes: Vec<cad_solid::NamedPlane>,
    /// Next free `PlaneId`. Persisted so ids stay monotonic across sessions and
    /// a reloaded plane can never collide with a newly created one.
    #[serde(default)]
    pub next_plane_id: u32,
    /// Per-plane sketch geometry, as **hex-encoded RSM bytes** keyed by PlaneId.
    ///
    /// Why not serde: `cad_kernel::Document` is deliberately NOT `Serialize`, so
    /// sketches go through the same `cad_io::rsm` writer the app already trusts
    /// for real drawings — one serializer, one set of bugs. Hex (rather than a
    /// JSON int array) keeps the sidecar ~2x the binary size instead of ~4x, with
    /// no extra dependency.
    #[serde(default)]
    pub sketches: BTreeMap<u32, String>,
}

/// Bytes → lowercase hex.
pub fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes { s.push_str(&format!("{b:02x}")); }
    s
}

/// Hex → bytes. `None` on any malformed input (odd length / non-hex digit), so a
/// corrupt sidecar drops that sketch instead of taking the drawing down with it.
pub fn from_hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

/// The sidecar path for a drawing: `foo.rsm` → `foo.simlux.json`.
pub fn sidecar_path(drawing: &Path) -> PathBuf {
    drawing.with_extension("simlux.json")
}

/// Read the sidecar for `drawing`, if present. `Ok(None)` = no sidecar there.
pub fn load(drawing: &Path) -> Result<Option<SimluxConfig>, String> {
    let p = sidecar_path(drawing);
    if !p.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
    let cfg: SimluxConfig = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    Ok(Some(cfg))
}

/// Write the sidecar for `drawing`. Returns the path written.
pub fn save(drawing: &Path, cfg: &SimluxConfig) -> Result<PathBuf, String> {
    let p = sidecar_path(drawing);
    let text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    std::fs::write(&p, text).map_err(|e| e.to_string())?;
    Ok(p)
}

#[cfg(test)]
mod hex_tests {
    use super::*;

    #[test]
    fn hex_round_trips_arbitrary_bytes() {
        let bytes: Vec<u8> = (0..=255u8).chain([0, 0, 255, 1]).collect();
        let hex = to_hex(&bytes);
        assert_eq!(hex.len(), bytes.len() * 2, "hex is exactly 2 chars per byte");
        assert_eq!(from_hex(&hex).as_deref(), Some(&bytes[..]));
    }

    #[test]
    fn empty_round_trips() {
        assert_eq!(to_hex(&[]), "");
        assert_eq!(from_hex(""), Some(Vec::new()));
    }

    /// A corrupt sidecar must lose ONE sketch, not take the drawing down.
    #[test]
    fn malformed_hex_is_rejected_not_panicked() {
        assert_eq!(from_hex("abc"), None, "odd length");
        assert_eq!(from_hex("zz"), None, "non-hex digit");
        assert_eq!(from_hex("00ff0g"), None, "non-hex digit late in the string");
    }
}
