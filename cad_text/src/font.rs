//! Font discovery (Windows) + on-demand loading.
//!
//! Scans the system font directories once, mapping a lowercased family name to
//! its file path. Fonts are parsed lazily by `FontManager` when first requested.

use std::collections::HashMap;
use std::path::PathBuf;

/// A lazily-built index of installed fonts. Lookup is case-insensitive; display
/// keeps the font's original-case family name.
pub(crate) struct FontIndex {
    /// lowercased family name → file path (for resolution).
    pub map: HashMap<String, PathBuf>,
    /// lowercased family name → original-case display name (for the picker).
    pub display: HashMap<String, String>,
    /// Preferred default family key (lowercased) when a request names an unknown
    /// font — e.g. our current styles say "standard"/"monospace", not a real
    /// family.
    pub default_key: Option<String>,
}

impl FontIndex {
    /// Scan the Windows font directories. Reads + parses each `.ttf`/`.otf` once
    /// to extract its family name. Robust to missing dirs / unreadable files.
    pub fn scan() -> Self {
        let mut dirs: Vec<PathBuf> = Vec::new();
        if let Some(w) = std::env::var_os("WINDIR") {
            let mut p = PathBuf::from(w);
            p.push("Fonts");
            dirs.push(p);
        } else {
            dirs.push(PathBuf::from("C:/Windows/Fonts"));
        }
        if let Some(la) = std::env::var_os("LOCALAPPDATA") {
            let mut p = PathBuf::from(la);
            p.push("Microsoft");
            p.push("Windows");
            p.push("Fonts");
            dirs.push(p);
        }

        let mut map: HashMap<String, PathBuf> = HashMap::new();
        let mut display: HashMap<String, String> = HashMap::new();
        for dir in dirs {
            let rd = match std::fs::read_dir(&dir) {
                Ok(rd) => rd,
                Err(_) => continue,
            };
            for entry in rd.flatten() {
                let path = entry.path();
                let ext = path
                    .extension()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_ascii_lowercase());
                if !matches!(ext.as_deref(), Some("ttf") | Some("otf")) {
                    continue;
                }
                let bytes = match std::fs::read(&path) {
                    Ok(b) => b,
                    Err(_) => continue,
                };
                if let Ok(face) = ttf_parser::Face::parse(&bytes, 0) {
                    if let Some(name) = family_name(&face) {
                        let key = name.to_lowercase();
                        map.entry(key.clone()).or_insert(path.clone());
                        display.entry(key).or_insert(name);
                    }
                }
            }
        }

        // Pick a sensible default among what's actually installed.
        let default_key = ["arial", "segoe ui", "tahoma", "verdana", "calibri"]
            .iter()
            .find(|k| map.contains_key(**k))
            .map(|k| k.to_string())
            .or_else(|| {
                let mut keys: Vec<&String> = map.keys().collect();
                keys.sort();
                keys.first().map(|s| (*s).clone())
            });

        FontIndex { map, display, default_key }
    }

    /// Resolve a requested font name to a file path: exact family match, else
    /// the default. `None` only if no fonts were found at all.
    pub fn resolve(&self, requested: &str) -> Option<&PathBuf> {
        let key = requested.to_lowercase();
        if let Some(p) = self.map.get(&key) {
            return Some(p);
        }
        self.default_key.as_ref().and_then(|k| self.map.get(k))
    }

    /// Sorted list of available family names in their original case (for the
    /// font picker). Case-insensitive sort so "Arial" and "arial Narrow" order
    /// naturally.
    pub fn names(&self) -> Vec<String> {
        let mut v: Vec<String> = self.display.values().cloned().collect();
        v.sort_by_key(|s| s.to_lowercase());
        v
    }
}

/// Best family name from a face: typographic family (name id 16) preferred,
/// else the classic family (name id 1).
fn family_name(face: &ttf_parser::Face) -> Option<String> {
    let mut fam1: Option<String> = None;
    let mut fam16: Option<String> = None;
    for name in face.names() {
        // name.to_string() decodes only names in a Unicode-ish encoding.
        let s = match name.to_string() {
            Some(s) if !s.is_empty() => s,
            _ => continue,
        };
        match name.name_id {
            16 if fam16.is_none() => fam16 = Some(s),
            1 if fam1.is_none() => fam1 = Some(s),
            _ => {}
        }
    }
    fam16.or(fam1)
}
