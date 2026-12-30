use crate::sounds::{Pinyin, Rules};
use crate::{voices::Voice, Engine, Result};
use ort::environment::Environment;
use ort::session::{builder::GraphOptimizationLevel, Session};
use ort::value::Tensor;
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

enum Reader {
    #[cfg(feature = "espeak")]
    Espeak {
        voice: String,
        clusters: Vec<String>,
    },
    Pinyin(Pinyin),
    Rules(Rules),
}

pub struct Vits {
    session: Session,
    reader: Reader,
    ids: HashMap<String, Vec<i64>>,
    scales: [f32; 3],
    speaker: Option<i64>,
    rate: u32,
}

fn fail(e: impl std::fmt::Display) -> crate::Fail {
    format!("engine: {e}").into()
}

#[cfg(feature = "espeak")]
fn espeak_reader(json: &Value, data: &Path) -> Result<Reader> {
    crate::espeak::start(data)?;
    let join = |c: &Value| c.as_array().map(|a| a.iter().filter_map(Value::as_str).collect::<String>());
    let clusters = json["vowel_clusters"].as_array().map(|a| a.iter().filter_map(join).collect()).unwrap_or_default();
    Ok(Reader::Espeak { voice: json["espeak"]["voice"].as_str().ok_or("no espeak voice")?.into(), clusters })
}

#[cfg(not(feature = "espeak"))]
fn espeak_reader(_: &Value, _: &Path) -> Result<Reader> {
    Err("this voice needs espeak-ng, which is not built in".into())
}

pub fn tokens(sounds: &str, clusters: &[String]) -> Vec<String> {
    let all: String = sounds.nfd().collect();
    let (mut rest, mut out) = (all.as_str(), Vec::new());
    while let Some(c) = rest.chars().next() {
        if c == '(' {
            rest = rest.split_once(')').map_or("", |(_, r)| r);
            continue;
        }
        let longest = clusters.iter().filter(|x| rest.starts_with(x.as_str())).map(|x| x.len()).max();
        let (token, more) = rest.split_at(longest.unwrap_or(0).max(c.len_utf8()));
        out.push(token.into());
        rest = more;
    }
    out
}

impl Vits {
    pub fn load(environment: &Environment, voice: &Voice, share: &Path, threads: usize) -> Result<Self> {
        let raw = std::fs::read(voice.root.join(format!("{}.json", voice.card.model))).map_err(fail)?;
        let json: Value = serde_json::from_slice(&raw).map_err(fail)?;
        let sounds = || std::fs::read_to_string(share.join("sounds").join(&voice.card.sounds)).map_err(fail);
        let reader = match json["phoneme_type"].as_str().unwrap_or("espeak") {
            "pinyin" => Reader::Pinyin(Pinyin::read(&sounds()?)),
            "rules" => Reader::Rules(Rules::read(&sounds()?)?),
            "espeak" => espeak_reader(&json, &share.join("espeak-ng-data"))?,
            kind => return Err(format!("this voice needs {kind}, which is not built in").into()),
        };
        let speakers = json["num_speakers"].as_u64().unwrap_or(1);
        if voice.card.speaker < 0 || voice.card.speaker as u64 >= speakers.max(1) {
            return Err("no such speaker".into());
        }
        let scale = |name: &str, usual: f64| json["inference"][name].as_f64().unwrap_or(usual) as f32;
        Ok(Self {
            session: Session::builder(environment)
                .map_err(fail)?
                .with_optimization_level(GraphOptimizationLevel::All)
                .map_err(fail)?
                .with_execution_providers([ort::ep::CPU::default().with_arena_allocator(false).build()])
                .map_err(fail)?
                .with_intra_threads(threads)
                .map_err(fail)?
                .commit_from_file(voice.root.join(&voice.card.model))
                .map_err(fail)?,
            reader,
            ids: serde_json::from_value(json["phoneme_id_map"].clone()).map_err(fail)?,
            scales: [scale("noise_scale", 0.667), scale("length_scale", 1.0), scale("noise_w", 0.8)],
            speaker: (speakers > 1).then_some(voice.card.speaker as i64),
            rate: json["audio"]["sample_rate"]
                .as_u64()
                .filter(|r| (8000..=48000).contains(r))
                .ok_or("no sample rate")? as u32,
        })
    }

    fn numbers(&self, sentence: &str) -> Result<Vec<i64>> {
        let of = |s: &str| self.ids.get(s).cloned().unwrap_or_default();
        let mut out = of("^");
        let mut spread = |tokens: Vec<String>| {
            out.extend(of("_"));
            for ids in tokens.iter().map(|t| of(t)).filter(|ids| !ids.is_empty()) {
                for id in ids {
                    out.push(id);
                    out.extend(of("_"));
                }
            }
        };
        match &self.reader {
            Reader::Pinyin(p) => {
                for s in p.sounds(sentence) {
                    let ids = of(&s);
                    if ids.is_empty() {
                        continue;
                    }
                    out.extend(ids);
                    if s.chars().all(|c| !c.is_alphabetic()) {
                        out.extend(of("_"));
                    }
                }
            }
            Reader::Rules(r) => spread(tokens(&r.sounds(sentence), &[])),
            #[cfg(feature = "espeak")]
            Reader::Espeak { voice, clusters } => spread(tokens(&crate::espeak::sounds(sentence, voice)?, clusters)),
        }
        out.extend(of("$"));
        Ok(out)
    }
}

impl Engine for Vits {
    fn rate(&self) -> u32 {
        self.rate
    }

    fn say(&mut self, sentence: &str, speed: f32, out: &mut dyn FnMut(&[f32]) -> bool) -> Result<()> {
        let ids = self.numbers(sentence)?;
        if ids.len() < 6 {
            return Ok(());
        }
        let n = ids.len() as i64;
        let mut inputs = ort::inputs! {
            "input" => Tensor::from_array((vec![1, n], ids)).map_err(fail)?,
            "input_lengths" => Tensor::from_array((vec![1i64], vec![n])).map_err(fail)?,
            "scales" => Tensor::from_array((vec![3i64], vec![self.scales[0], self.scales[1] / speed, self.scales[2]])).map_err(fail)?
        };
        if let Some(s) = self.speaker {
            inputs.push(("sid".into(), Tensor::from_array((vec![1i64], vec![s])).map_err(fail)?.into()));
        }
        let r = self.session.run(inputs).map_err(fail)?;
        let (_, wav) = r["output"].try_extract_tensor::<f32>().map_err(fail)?;
        out(wav);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::tokens;

    #[test]
    fn joins_clusters_and_drops_marks_of_a_language_change() {
        let c = ["aɪ".to_string()];
        assert_eq!(tokens("(en)haɪ(ru) da", &c), ["h", "aɪ", " ", "d", "a"]);
        assert_eq!(tokens("ç(", &[]), ["c", "\u{327}"]);
    }
}
