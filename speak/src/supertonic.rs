use crate::voices::{Kind, Voice};
use crate::{Engine, Result};
use ort::environment::Environment;
use ort::session::{builder::GraphOptimizationLevel, Session};
use ort::value::Tensor;
use rand_distr::{Distribution, StandardNormal};
use serde_json::Value;
use std::path::{Path, PathBuf};
use unicode_normalization::UnicodeNormalization;

const LONGEST_SECONDS: f32 = 40.0;
pub const LANGUAGES: &[&str] = &[
    "en", "ko", "ja", "ar", "bg", "cs", "da", "de", "el", "es", "et", "fi", "fr", "hi", "hr", "hu", "id", "it", "lt",
    "lv", "nl", "pl", "pt", "ro", "ru", "sk", "sl", "sv", "tr", "uk", "vi",
];

struct Style {
    shape: Vec<i64>,
    data: Vec<f32>,
}

pub struct Supertonic {
    dir: PathBuf,
    duration: Session,
    encoder: Session,
    estimator: Session,
    vocoder: Session,
    index: Vec<i64>,
    language: String,
    voice: Style,
    pace: Style,
    rate: u32,
    chunk: usize,
    depth: usize,
    steps: usize,
}

fn fail(e: impl std::fmt::Display) -> crate::Fail {
    format!("engine: {e}").into()
}

fn json(path: &Path) -> Result<Value> {
    let raw = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(serde_json::from_slice(&raw).map_err(|e| format!("{}: {e}", path.display()))?)
}

fn style(v: &Value) -> Result<Style> {
    let shape: Vec<i64> = v["dims"].as_array().ok_or("style")?.iter().filter_map(Value::as_i64).collect();
    let mut data = Vec::new();
    fn walk(v: &Value, out: &mut Vec<f32>) {
        match v {
            Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            Value::Number(n) => out.push(n.as_f64().unwrap_or(0.0) as f32),
            _ => {}
        }
    }
    walk(&v["data"], &mut data);
    if shape.len() != 3 || shape.iter().product::<i64>() as usize != data.len() {
        return Err("the style file is broken".into());
    }
    Ok(Style { shape, data })
}

fn manner(dir: &Path, name: &str) -> Result<(Style, Style)> {
    let look = json(&dir.join(format!("{name}.json")))?;
    Ok((style(&look["style_ttl"])?, style(&look["style_dp"])?))
}

pub fn tidy(sentence: &str) -> String {
    let mut s = String::new();
    for c in sentence.nfkd() {
        match c {
            '–' | '‑' | '—' => s.push('-'),
            '“' | '”' | '«' | '»' => s.push('"'),
            '‘' | '’' | '´' | '`' => s.push('\''),
            '_' | '[' | ']' | '|' | '/' | '#' | '→' | '←' | '*' => s.push(' '),
            '♥' | '☆' | '♡' | '©' | '\\' | '<' | '>' => {}
            c if matches!(c as u32, 0x1f000..=0x1faff | 0x2600..=0x27bf | 0xfe00..=0xfe0f | 0x200b..=0x200f) => {}
            c if c.is_control() => s.push(' '),
            c => s.push(c),
        }
    }
    let mut s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().last().is_some_and(char::is_alphanumeric) {
        s.push('.');
    }
    s
}

impl Supertonic {
    pub fn load(environment: &Environment, voice: &Voice, threads: usize, steps: usize) -> Result<Self> {
        if !LANGUAGES.contains(&voice.card.language.as_str()) {
            return Err("the engine does not speak this language".into());
        }
        let dir = voice.root.join(&voice.card.model);
        let open = |name: &str| -> Result<Session> {
            Session::builder(environment)
                .map_err(fail)?
                .with_optimization_level(GraphOptimizationLevel::All)
                .map_err(fail)?
                .with_execution_providers([ort::ep::CPU::default().with_arena_allocator(false).build()])
                .map_err(fail)?
                .with_intra_threads(threads)
                .map_err(fail)?
                .with_memory_pattern(false)
                .map_err(fail)?
                .commit_from_file(dir.join(name))
                .map_err(fail)
        };
        let cfg = json(&dir.join("tts.json"))?;
        let number = |v: &Value| v.as_u64().filter(|n| *n > 0 && *n < 100_000).ok_or("tts.json");
        let factor = number(&cfg["ttl"]["chunk_compress_factor"])? as usize;
        let (look, pace) = manner(&dir, &voice.card.style)?;
        Ok(Self {
            duration: open("duration_predictor.onnx")?,
            encoder: open("text_encoder.onnx")?,
            estimator: open("vector_estimator.onnx")?,
            vocoder: open("vocoder.onnx")?,
            index: serde_json::from_value(json(&dir.join("unicode_indexer.json"))?).map_err(fail)?,
            language: voice.card.language.clone(),
            voice: look,
            pace,
            rate: number(&cfg["ae"]["sample_rate"])? as u32,
            chunk: number(&cfg["ae"]["base_chunk_size"])? as usize * factor,
            depth: number(&cfg["ttl"]["latent_dim"])? as usize * factor,
            dir,
            steps,
        })
    }
}

fn floats(shape: Vec<i64>, data: Vec<f32>) -> Result<Tensor<f32>> {
    Tensor::from_array((shape, data)).map_err(fail)
}

impl Engine for Supertonic {
    fn rate(&self) -> u32 {
        self.rate
    }

    fn turn_to(&mut self, voice: &Voice) -> bool {
        let card = &voice.card;
        if card.engine != Kind::Supertonic
            || voice.root.join(&card.model) != self.dir
            || !LANGUAGES.contains(&card.language.as_str())
        {
            return false;
        }
        let Ok((look, pace)) = manner(&self.dir, &card.style) else { return false };
        (self.voice, self.pace, self.language) = (look, pace, card.language.clone());
        true
    }

    fn say(&mut self, sentence: &str, speed: f32, out: &mut dyn FnMut(&[f32]) -> bool) -> Result<()> {
        let l = &self.language;
        let marked = format!("<{l}>{}</{l}>", tidy(sentence));
        let ids: Vec<i64> = marked.chars().map(|c| self.index.get(c as usize).copied().unwrap_or(-1)).collect();
        let n = ids.len() as i64;
        let ids = Tensor::from_array((vec![1, n], ids)).map_err(fail)?;
        let mask = floats(vec![1, 1, n], vec![1.0; n as usize])?;
        let voice = floats(self.voice.shape.clone(), self.voice.data.clone())?;
        let pace = floats(self.pace.shape.clone(), self.pace.data.clone())?;
        let seconds = {
            let r = self
                .duration
                .run(ort::inputs! {"text_ids" => &ids, "style_dp" => &pace, "text_mask" => &mask})
                .map_err(fail)?;
            let (_, d) = r["duration"].try_extract_tensor::<f32>().map_err(fail)?;
            d.first().copied().unwrap_or(0.0) / speed
        };
        if !(0.0..=LONGEST_SECONDS).contains(&seconds) {
            return Err(crate::fail("length", "a sentence is too long to speak"));
        }
        let samples = (seconds * self.rate as f32) as usize;
        let frames = samples.div_ceil(self.chunk).max(1);
        let words = {
            let r = self
                .encoder
                .run(ort::inputs! {"text_ids" => &ids, "style_ttl" => &voice, "text_mask" => &mask})
                .map_err(fail)?;
            let (shape, d) = r["text_emb"].try_extract_tensor::<f32>().map_err(fail)?;
            floats(shape.to_vec(), d.to_vec())?
        };
        let shape = vec![1, self.depth as i64, frames as i64];
        let mut rng = rand::rng();
        let noise = (0..self.depth * frames).map(|_| StandardNormal.sample(&mut rng)).collect();
        let mut latent = floats(shape.clone(), noise)?;
        let room = floats(vec![1, 1, frames as i64], vec![1.0; frames])?;
        let total = floats(vec![1], vec![self.steps as f32])?;
        for step in 0..self.steps {
            let now = floats(vec![1], vec![step as f32])?;
            let r = self
                .estimator
                .run(ort::inputs! {
                    "noisy_latent" => &latent, "text_emb" => &words, "style_ttl" => &voice, "latent_mask" => &room,
                    "text_mask" => &mask, "current_step" => &now, "total_step" => &total
                })
                .map_err(fail)?;
            let next = r["denoised_latent"].try_extract_tensor::<f32>().map_err(fail)?.1.to_vec();
            drop(r);
            latent = floats(shape.clone(), next)?;
        }
        let r = self.vocoder.run(ort::inputs! {"latent" => &latent}).map_err(fail)?;
        let (_, wav) = r["wav_tts"].try_extract_tensor::<f32>().map_err(fail)?;
        out(&wav[..samples.min(wav.len())]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::tidy;

    #[test]
    fn tidies_text() {
        assert_eq!(tidy("«Да» — нет/да 😀"), "\"Да\" - нет да.");
        assert_eq!(tidy("<en>x</en>  y"), "enx en y.");
    }
}
