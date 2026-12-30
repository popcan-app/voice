use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tinyasr::{Files, Models, lid};

use crate::manifest::{Entry, Kind, Manifest, read};

pub struct Engine {
    dir: PathBuf,
    manifest: Manifest,
    threads: usize,
    keep: usize,
    speech: Vec<u8>,
    guess: lid::Model,
    loaded: Mutex<Vec<(String, Arc<Models>)>>,
}

fn base(code: &str) -> String {
    code.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase()
}

pub fn fits(languages: &[String], code: &str) -> bool {
    languages.iter().any(|l| l.eq_ignore_ascii_case(code) || base(l) == code.to_ascii_lowercase())
}

fn has(e: &Entry, code: &str) -> bool {
    fits(&e.languages, code)
}

pub fn choose<'a>(packs: &[&'a Entry], language: &str, among: &[String], loaded: &[String]) -> Option<&'a Entry> {
    packs
        .iter()
        .filter(|e| has(e, language))
        .enumerate()
        .max_by_key(|(i, e)| {
            let covers = among.iter().filter(|l| has(e, l)).count();
            (covers, loaded.contains(&e.name), std::cmp::Reverse(*i))
        })
        .map(|(_, e)| *e)
}

impl Engine {
    pub fn open(dir: PathBuf, manifest: Manifest, threads: usize, keep: usize) -> Result<Engine, String> {
        let speech = read(&dir, manifest.only(Kind::Speech))?;
        let mut guess = lid::Model::from_bytes(&read(&dir, manifest.only(Kind::Language))?)?;
        guess.set_vad(&speech)?;
        guess.set_threads(threads);
        let e = Engine { dir, manifest, threads, keep: keep.max(1), speech, guess, loaded: Mutex::new(Vec::new()) };
        if e.installed().is_empty() {
            return Err("no recognizer is installed in the folder of the models".into());
        }
        Ok(e)
    }

    pub fn installed(&self) -> Vec<&Entry> {
        self.manifest.files.iter().filter(|e| e.kind == Kind::Recognizer && self.dir.join(&e.file).is_file()).collect()
    }

    pub fn languages(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for l in self.installed().iter().flat_map(|e| &e.languages) {
            if !v.contains(l) {
                v.push(l.clone());
            }
        }
        v
    }

    pub fn known(&self, code: &str) -> bool {
        self.installed().iter().any(|e| has(e, code))
    }

    pub fn guess(&self, sound: &[f32], among: &[String]) -> Option<(String, f32)> {
        let among: Vec<&str> = among.iter().map(String::as_str).collect();
        self.guess.detect(sound, &among)
    }

    pub fn speech(&self, sound: &[f32]) -> Vec<(usize, usize)> {
        self.guess.speech_ranges(sound).unwrap_or_default()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<(String, Arc<Models>)>> {
        self.loaded.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn models(&self, language: &str, among: &[String]) -> Result<Arc<Models>, String> {
        let mut loaded = self.lock();
        let names: Vec<String> = loaded.iter().map(|(n, _)| n.clone()).collect();
        let e = choose(&self.installed(), language, among, &names).ok_or("no installed model has this language")?;
        if let Some(i) = loaded.iter().position(|(n, _)| *n == e.name) {
            let m = loaded.remove(i);
            let models = m.1.clone();
            loaded.push(m);
            return Ok(models);
        }
        while loaded.len() >= self.keep {
            loaded.remove(0);
        }
        let mut m = Models::load(Files { asr: &read(&self.dir, e)?, vad: &self.speech })?;
        m.set_threads(self.threads);
        let m = Arc::new(m);
        loaded.push((e.name.clone(), m.clone()));
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::BUILT_IN;

    fn pick(language: &str, among: &[&str], loaded: &[&str], installed: &[&str]) -> Option<String> {
        let m = Manifest::parse(BUILT_IN).unwrap();
        let packs: Vec<&Entry> = m.files.iter().filter(|e| installed.contains(&e.name.as_str())).collect();
        let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        choose(&packs, language, &own(among), &own(loaded)).map(|e| e.name.clone())
    }

    #[test]
    fn a_language_in_several_packs_takes_the_one_that_covers_most() {
        let all = ["en-es-it-pt", "en-ru-uk", "lt-lv"];
        assert_eq!(pick("en", &["en", "ru", "uk"], &[], &all).unwrap(), "en-ru-uk");
        assert_eq!(pick("en", &["en", "es"], &["en-ru-uk"], &all).unwrap(), "en-es-it-pt");
        assert_eq!(pick("en", &[], &["en-ru-uk"], &all).unwrap(), "en-ru-uk");
        assert_eq!(pick("LT", &[], &[], &all).unwrap(), "lt-lv");
        assert_eq!(pick("de", &[], &[], &all), None);
    }

    #[test]
    fn a_plain_code_finds_its_variants() {
        assert!(pick("uz", &[], &[], &["uz"]).is_some());
        assert!(pick("uz-Cyrl", &[], &[], &["uz"]).is_some());
    }
}
