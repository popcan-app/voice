use crate::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Piper,
    Supertonic,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub engine: Kind,
    pub language: String,
    pub name: String,
    pub model: String,
    #[serde(default)]
    pub speaker: i32,
    #[serde(default)]
    pub style: String,
    #[serde(default)]
    pub sounds: String,
}

#[derive(Clone, Debug)]
pub struct Voice {
    pub id: String,
    pub card: Card,
    pub root: PathBuf,
}

fn plain(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 80
        && !name.starts_with('.')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

pub fn list(root: &Path) -> Result<Vec<Voice>> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(root).map_err(|e| format!("voices folder: {e}"))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let Some(id) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".voice.json")) else {
            continue;
        };
        match read(root, id) {
            Ok(v) => out.push(v),
            Err(e) => eprintln!("speak: voice {id:?} left out: {}", e.message),
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

fn read(root: &Path, id: &str) -> Result<Voice> {
    let raw = std::fs::read(root.join(format!("{id}.voice.json"))).map_err(|e| e.to_string())?;
    let card: Card = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    if !plain(id) || !plain(&card.model) || ![&card.style, &card.sounds].iter().all(|n| n.is_empty() || plain(n)) {
        return Err("bad name".into());
    }
    if !root.join(&card.model).exists() {
        return Err("its model is missing".into());
    }
    Ok(Voice { id: id.into(), card, root: root.into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_good_cards_and_leaves_bad_ones_out() {
        let dir = std::env::temp_dir().join(format!("speak-voices-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.onnx"), b"x").unwrap();
        let card = |m: &str| format!(r#"{{"engine":"piper","language":"en","name":"A","model":"{m}"}}"#);
        std::fs::write(dir.join("a.voice.json"), card("a.onnx")).unwrap();
        std::fs::write(dir.join("b.voice.json"), card("../a.onnx")).unwrap();
        std::fs::write(dir.join("c.voice.json"), card("none.onnx")).unwrap();
        std::fs::write(dir.join("d.voice.json"), "{").unwrap();
        let v = list(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(v.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(), ["a"]);
    }
}
