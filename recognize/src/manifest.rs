use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha256};

pub const BUILT_IN: &str = include_str!("../../models/recognize.json");
const MAX_BYTES: u64 = 256 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Recognizer,
    Language,
    Speech,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Packed {
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
    pub encoding: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub name: String,
    pub kind: Kind,
    #[serde(default)]
    pub languages: Vec<String>,
    pub file: String,
    pub bytes: u64,
    pub sha256: String,
    pub packed: Packed,
    pub licence: String,
    pub author: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format: u32,
    pub engine: String,
    pub engine_commit: String,
    pub files: Vec<Entry>,
}

impl Manifest {
    pub fn parse(s: &str) -> Result<Manifest, String> {
        let m: Manifest = serde_json::from_str(s).map_err(|e| format!("manifest: {e}"))?;
        if m.format != 1 {
            return Err(format!("manifest: format {} is not known", m.format));
        }
        for e in &m.files {
            let plain =
                |s: &str| !s.is_empty() && !s.starts_with('.') && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
            let sum = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            if !plain(&e.file) || !plain(&e.name) || !sum(&e.sha256) || !sum(&e.packed.sha256) || e.bytes == 0 || e.bytes > MAX_BYTES {
                return Err(format!("manifest: the entry {:?} is not valid", e.name));
            }
        }
        for k in [Kind::Language, Kind::Speech] {
            if m.files.iter().filter(|e| e.kind == k).count() != 1 {
                return Err(format!("manifest: exactly one file of the kind {k:?} is needed"));
            }
        }
        Ok(m)
    }

    pub fn only(&self, k: Kind) -> &Entry {
        self.files.iter().find(|e| e.kind == k).expect("checked in parse")
    }
}

pub fn read(dir: &Path, e: &Entry) -> Result<Vec<u8>, String> {
    let f = File::open(dir.join(&e.file)).map_err(|x| format!("{}: {x}", e.file))?;
    let mut b = Vec::with_capacity(e.bytes as usize + 1);
    f.take(e.bytes + 1).read_to_end(&mut b).map_err(|x| format!("{}: {x}", e.file))?;
    if b.len() as u64 != e.bytes {
        return Err(format!("{}: the size is not the one of the manifest", e.file));
    }
    let got: String = Sha256::digest(&b).iter().map(|b| format!("{b:02x}")).collect();
    if got != e.sha256 {
        return Err(format!("{}: the checksum is not the one of the manifest", e.file));
    }
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_manifest_is_valid() {
        let m = Manifest::parse(BUILT_IN).unwrap();
        for l in ["en", "ru", "uk", "lt", "de", "es", "fr", "pl", "tr", "zh-Hans", "ja", "hi"] {
            assert!(m.files.iter().any(|e| e.languages.iter().any(|x| x == l)), "{l}");
        }
        assert!(m.files.iter().all(|e| e.packed.url.starts_with("https://") && e.packed.encoding == "gzip"));
    }

    #[test]
    fn a_file_outside_the_folder_is_refused() {
        for bad in ["../x", "/etc/passwd", "a/b", "", ".hidden"] {
            let s = BUILT_IN.replacen("\"en-ru-uk.tzf\"", &format!("{bad:?}"), 1);
            assert_ne!(s, BUILT_IN);
            assert!(Manifest::parse(&s).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_changed_file_is_refused() {
        let d = std::env::temp_dir().join(format!("voice-manifest-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let mut e = Manifest::parse(BUILT_IN).unwrap().files[0].clone();
        (e.file, e.bytes, e.sha256) = ("x".into(), 3, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into());
        std::fs::write(d.join("x"), "abc").unwrap();
        assert_eq!(read(&d, &e).unwrap(), b"abc");
        std::fs::write(d.join("x"), "abd").unwrap();
        assert!(read(&d, &e).unwrap_err().contains("checksum"));
        std::fs::write(d.join("x"), "abcd").unwrap();
        assert!(read(&d, &e).unwrap_err().contains("size"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
