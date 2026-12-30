use std::cell::RefCell;

use tinyasr::{DEFAULT_BEAM, Event, Files, Models, Options, Session, Transcription, Word, lid};
use voice_recognize::engine::fits;
use voice_recognize::hear::{Opening, text};
use voice_recognize::sound::{Input, RATE};

const LONGEST: usize = 120 * RATE as usize;

mod page {
    #[cfg(target_arch = "wasm32")]
    unsafe extern "C" {
        pub safe fn clock() -> f64;
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn clock() -> f64 {
        0.0
    }
}

struct Ears {
    models: &'static Models,
    guess: Option<lid::Model>,
    languages: Vec<String>,
}

type Fail = (&'static str, String);

fn fail<T>(code: &'static str, message: &str) -> Result<T, Fail> {
    Err((code, message.into()))
}

impl Ears {
    fn load(parts: &[Vec<u8>]) -> Result<Ears, Fail> {
        let [speech, guess, model] = parts else {
            return fail("input", "three files are needed");
        };
        let wrong = |e: &str| ("model", e.to_string());
        let guess = if guess.is_empty() {
            None
        } else {
            let mut g = lid::Model::from_bytes(guess).map_err(wrong)?;
            g.set_vad(speech).map_err(wrong)?;
            Some(g)
        };
        let models: &'static Models = Box::leak(Box::new(Models::load(Files { asr: model, vad: speech }).map_err(wrong)?));
        Ok(Ears { models, guess, languages: models.langs().iter().map(|l| l.to_string()).collect() })
    }

    fn begin(&self, language: String, among: &str, live: bool) -> Result<Phrase, Fail> {
        let language = Some(language).filter(|l| !l.is_empty());
        let among: Vec<String> = among.split(',').filter(|l| fits(&self.languages, l)).map(str::to_string).collect();
        if let Some(l) = language.as_ref().filter(|l| !fits(&self.languages, l)) {
            return fail("language", &format!("the model does not have the language {l:?}"));
        }
        if language.is_none() && among.is_empty() {
            return fail("language", "the model has none of these languages");
        }
        if language.is_none() && self.guess.is_none() {
            return fail("language", "the file that guesses the language was not loaded");
        }
        Ok(Phrase { language, among, live, opening: Opening::default(), session: None, samples: 0, said: Said::default() })
    }

    fn guess(&self, sound: &[f32], among: &[String]) -> Option<String> {
        let among: Vec<&str> = among.iter().map(String::as_str).collect();
        self.guess.as_ref()?.detect(sound, &among).map(|(l, _)| l)
    }

    fn speech(&self, sound: &[f32]) -> Vec<(usize, usize)> {
        self.guess.as_ref().and_then(|g| g.speech_ranges(sound)).unwrap_or_default()
    }
}

struct Phrase {
    language: Option<String>,
    among: Vec<String>,
    live: bool,
    opening: Opening,
    session: Option<Session<'static>>,
    samples: usize,
    said: Said,
}

#[derive(Default)]
struct Said {
    words: String,
    shown: String,
}

fn add(s: &mut String, words: &[Word]) {
    if !s.is_empty() && words.first().is_some_and(|w| !w.join) {
        s.push(' ');
    }
    s.push_str(&text(words));
}

impl Phrase {
    fn push(&mut self, ears: &Ears, x: &[f32]) -> Result<(), Fail> {
        self.samples += x.len();
        if self.samples > LONGEST {
            return fail("limit", "the sound is too long");
        }
        match &mut self.session {
            Some(s) => {
                for x in x.chunks(RATE as usize) {
                    self.said.tell(s.push(x));
                }
            }
            None => {
                self.opening.push(x);
                if self.live {
                    self.open(ears, false)?;
                }
            }
        }
        Ok(())
    }

    fn open(&mut self, ears: &Ears, ended: bool) -> Result<(), Fail> {
        if self.language.is_none() && self.opening.look(ended, |x| ears.speech(x)) {
            self.language = ears.guess(self.opening.sound(), &self.among);
        }
        let Some(language) = &self.language else {
            return Ok(());
        };
        let options = Options { clock: Some(Box::new(|| page::clock())), ..Options::default() };
        let mut s = Session::new(ears.models, language, options).map_err(|e| ("language", e))?;
        let opening = std::mem::take(&mut self.opening);
        for x in opening.sound().chunks(RATE as usize) {
            self.said.tell(s.push(x));
        }
        self.session = Some(s);
        Ok(())
    }

    fn end(&mut self, ears: &Ears) -> Result<(), Fail> {
        if self.live {
            if self.session.is_none() {
                self.open(ears, true)?;
            }
            if let Some(mut s) = self.session.take() {
                self.said.tell(s.finish());
            }
            return Ok(());
        }
        let sound = self.opening.sound();
        let Some(language) = self.language.clone().or_else(|| ears.guess(sound, &self.among)) else {
            return Ok(());
        };
        let mut r = Transcription::new(ears.models, &language, DEFAULT_BEAM).map_err(|e| ("language", e))?;
        r.push(sound);
        r.finish();
        for words in r {
            add(&mut self.said.words, &words);
        }
        self.language = Some(language);
        Ok(())
    }
}

impl Said {
    fn tell(&mut self, events: Vec<Event>) {
        for e in events {
            match e {
                Event::Commit(words) => {
                    add(&mut self.words, &words);
                    self.shown.clone_from(&self.words);
                }
                Event::Partial { open, tail } => {
                    self.shown.clone_from(&self.words);
                    add(&mut self.shown, &open);
                    add(&mut self.shown, &tail);
                }
                Event::Eou { .. } | Event::Replace(_) => {}
            }
        }
    }
}

#[derive(Default)]
struct State {
    parts: Vec<Vec<u8>>,
    ears: Option<Ears>,
    phrase: Option<Phrase>,
    answer: String,
}

thread_local!(static STATE: RefCell<State> = RefCell::default());

fn step(f: impl FnOnce(&mut State, Vec<Vec<u8>>) -> Result<String, Fail>) -> usize {
    STATE.with_borrow_mut(|s| {
        let parts = std::mem::take(&mut s.parts);
        s.answer = f(s, parts).unwrap_or_else(|(code, message)| {
            s.phrase = None;
            format!("!{code}\n{message}")
        });
        s.answer.len()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn room(bytes: usize) -> *mut u8 {
    STATE.with_borrow_mut(|s| {
        s.parts.push(vec![0; bytes]);
        s.parts.last_mut().map_or(std::ptr::null_mut(), |p| p.as_mut_ptr())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn answer() -> *const u8 {
    STATE.with_borrow(|s| s.answer.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn load() -> usize {
    step(|s, parts| {
        if s.ears.is_some() {
            return fail("input", "a model is loaded already");
        }
        let ears = Ears::load(&parts)?;
        let languages = ears.languages.join(",");
        s.ears = Some(ears);
        Ok(languages)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn start(live: u32) -> usize {
    step(|s, parts| {
        s.phrase = None;
        let Some(ears) = &s.ears else {
            return fail("input", "no model is loaded");
        };
        let mut said = parts.into_iter().map(|p| String::from_utf8_lossy(&p).into_owned());
        let (language, among) = (said.next().unwrap_or_default(), said.next().unwrap_or_default());
        let among = if among.is_empty() { ears.languages.join(",") } else { among };
        s.phrase = Some(ears.begin(language, &among, live != 0)?);
        Ok(String::new())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn push() -> usize {
    step(|s, parts| {
        let (Some(ears), Some(phrase)) = (&s.ears, &mut s.phrase) else {
            return fail("input", "sound before a start");
        };
        for p in parts {
            phrase.push(ears, &Input::Whole.push(&p))?;
        }
        Ok(phrase.said.shown.clone())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn end() -> usize {
    step(|s, _| {
        let (Some(ears), Some(mut phrase)) = (&s.ears, s.phrase.take()) else {
            return fail("input", "an end before a start");
        };
        phrase.end(ears)?;
        Ok(format!("{}\n{}", phrase.language.unwrap_or_default(), phrase.said.words))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cancel() {
    STATE.with_borrow_mut(|s| s.phrase = None);
}
