use std::io::{Read, Write};
use std::time::{Duration, Instant};

use tinyasr::{DEFAULT_BEAM, Event, Models, Options, Session, Transcription, Word};

use crate::engine::Engine;
use crate::sound::{Input, RATE};
use crate::watch::Watch;
use crate::wire::{Code, Fault, Reply, Request, Start, read_request, write_reply};

const HINT_SCORE: f32 = 1.5;
const DECIDE: usize = 3 * RATE as usize;
const DECIDE_PAUSED: usize = RATE as usize / 2;
const PAUSE: usize = RATE as usize * 6 / 10;
const LOOK: usize = RATE as usize / 2;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub sound: Duration,
    pub wall: Duration,
}

#[derive(Debug)]
pub enum Stop {
    Gone,
    Fail(Code, String),
}

impl From<Fault> for Stop {
    fn from(f: Fault) -> Stop {
        match f {
            Fault::Closed | Fault::Io(_) => Stop::Gone,
            Fault::Timeout => Stop::Fail(Code::Timeout, "nothing came for too long".into()),
            Fault::Bad(m) => Stop::Fail(Code::Input, m.into()),
        }
    }
}

impl From<std::io::Error> for Stop {
    fn from(_: std::io::Error) -> Stop {
        Stop::Gone
    }
}

fn fail<T>(c: Code, m: &str) -> Result<T, Stop> {
    Err(Stop::Fail(c, m.into()))
}

pub fn text(words: &[Word]) -> String {
    let mut s = String::new();
    add(&mut s, words);
    s
}

fn add(s: &mut String, words: &[Word]) {
    for w in words {
        if !s.is_empty() && !w.join {
            s.push(' ');
        }
        s.push_str(&w.text);
    }
}

#[derive(Default)]
pub struct Opening {
    sound: Vec<f32>,
    looked: usize,
    dropped: usize,
}

impl Opening {
    pub fn push(&mut self, x: &[f32]) {
        self.sound.extend_from_slice(x);
    }

    pub fn look(&mut self, ended: bool, speech: impl FnOnce(&[f32]) -> Vec<(usize, usize)>) -> bool {
        if !ended && self.sound.len() < self.looked + LOOK {
            return false;
        }
        let ranges = speech(&self.sound);
        let spoken: usize = ranges.iter().map(|(a, b)| b - a).sum();
        let quiet = ranges.last().map_or(0, |(_, b)| self.sound.len() - b);
        if spoken == 0 && self.sound.len() > 4 * RATE as usize {
            let n = self.sound.len() - RATE as usize;
            self.sound.drain(..n);
            self.dropped += n;
        }
        self.looked = self.sound.len();
        ended || spoken >= DECIDE || (spoken >= DECIDE_PAUSED && quiet >= PAUSE)
    }

    pub fn sound(&self) -> &[f32] {
        &self.sound
    }
}

struct Heard {
    text: String,
    spent: Duration,
    offset: f32,
}

impl Heard {
    fn phrase(&mut self, words: &[Word]) -> Option<Reply> {
        let (first, last) = (words.first()?, words.last()?);
        add(&mut self.text, words);
        Some(Reply::Phrase { text: text(words), start: first.start + self.offset, end: last.end + self.offset })
    }

    fn event(&mut self, e: Event) -> Option<Reply> {
        match e {
            Event::Commit(w) => self.phrase(&w),
            Event::Partial { open, tail } => {
                let mut s = text(&open);
                add(&mut s, &tail);
                Some(Reply::Partial { text: s })
            }
            Event::Eou { at, p } => Some(Reply::Pause { at: at + self.offset, ended: p }),
            Event::Replace(_) => None,
        }
    }
}

pub struct Hearing<'a, S> {
    pub engine: &'a Engine,
    pub watch: &'a Watch,
    pub limits: Limits,
    pub peer: S,
}

struct Taken {
    input: Input,
    samples: usize,
    until: Instant,
}

impl<S: Read + Write> Hearing<'_, S> {
    pub fn serve(&mut self) -> Result<(), Stop> {
        loop {
            match read_request(&mut self.peer) {
                Ok(Request::Start(s)) => self.one(s)?,
                Ok(Request::Cancel) => {}
                Ok(_) => return fail(Code::Input, "sound before a start"),
                Err(Fault::Closed) => return Ok(()),
                Err(f) => return Err(f.into()),
            }
        }
    }

    fn one(&mut self, s: Start) -> Result<(), Stop> {
        let Some(input) = Input::new(s.rate.unwrap_or(RATE)) else {
            return fail(Code::Input, "the rate is 16000 or 8000");
        };
        if s.language.is_some() && !s.among.is_empty() {
            return fail(Code::Input, "either one language or several to choose among");
        }
        if let Some(l) = s.language.iter().find(|l| !self.engine.known(l)) {
            return fail(Code::Language, &format!("no installed model has the language {l:?}"));
        }
        let among: Vec<String> =
            if s.among.is_empty() { self.engine.languages() } else { s.among.iter().filter(|l| self.engine.known(l)).cloned().collect() };
        if among.is_empty() {
            return fail(Code::Language, "no installed model has any of these languages");
        }
        write_reply(&mut self.peer, &Reply::Ready)?;
        let mut taken = Taken { input, samples: 0, until: Instant::now() + self.limits.wall };
        let mut heard = Heard { text: String::new(), spent: Duration::ZERO, offset: 0.0 };
        let language =
            if s.partial { self.live(&s, &among, &mut taken, &mut heard)? } else { self.whole(&s, &among, &mut taken, &mut heard)? };
        let Some(language) = language else {
            return Ok(());
        };
        let done =
            Reply::Done { text: heard.text, language, seconds: taken.samples as f32 / RATE as f32, spent: heard.spent.as_secs_f32() };
        Ok(write_reply(&mut self.peer, &done)?)
    }

    fn sound(&mut self, t: &mut Taken) -> Result<Option<Option<Vec<f32>>>, Stop> {
        if Instant::now() > t.until {
            return fail(Code::Timeout, "the recognition took too long");
        }
        match read_request(&mut self.peer)? {
            Request::Audio(b) => {
                let x = t.input.push(&b);
                t.samples += x.len();
                if t.samples as f64 > self.limits.sound.as_secs_f64() * f64::from(RATE) {
                    return fail(Code::Limit, "the sound is too long");
                }
                Ok(Some(Some(x)))
            }
            Request::End => Ok(Some(None)),
            Request::Cancel => Ok(None),
            Request::Start(_) => fail(Code::Input, "a start inside a recognition"),
        }
    }

    fn work<T>(&self, h: &mut Heard, f: impl FnOnce() -> T) -> T {
        let _w = self.watch.enter();
        let t = Instant::now();
        let r = f();
        h.spent += t.elapsed();
        r
    }

    fn decide(&mut self, s: &Start, among: &[String], x: &[f32], h: &mut Heard) -> Result<Option<String>, Stop> {
        if let Some(l) = &s.language {
            return Ok(Some(l.clone()));
        }
        let engine = self.engine;
        let Some((language, probability)) = self.work(h, || engine.guess(x, among)) else {
            return Ok(None);
        };
        write_reply(&mut self.peer, &Reply::Language { language: language.clone(), probability })?;
        Ok(Some(language))
    }

    fn models(&self, language: &str, among: &[String], h: &mut Heard) -> Result<std::sync::Arc<Models>, Stop> {
        self.work(h, || self.engine.models(language, among)).map_err(|m| Stop::Fail(Code::Model, m))
    }

    fn whole(&mut self, s: &Start, among: &[String], t: &mut Taken, h: &mut Heard) -> Result<Option<Option<String>>, Stop> {
        let mut all = Vec::new();
        loop {
            match self.sound(t)? {
                None => return Ok(None),
                Some(None) => break,
                Some(Some(x)) => all.extend_from_slice(&x),
            }
        }
        let Some(language) = self.decide(s, among, &all, h)? else {
            return Ok(Some(None));
        };
        let m = self.models(&language, among, h)?;
        let mut r = Transcription::new(&m, &language, DEFAULT_BEAM).map_err(|e| Stop::Fail(Code::Language, e))?;
        r.set_context_phrases(&s.hints.iter().map(String::as_str).collect::<Vec<_>>(), HINT_SCORE);
        r.push(&all);
        drop(all);
        r.finish();
        while let Some(w) = self.work(h, || r.next()) {
            if let Some(p) = h.phrase(&w) {
                write_reply(&mut self.peer, &p)?;
            }
            if Instant::now() > t.until {
                return fail(Code::Timeout, "the recognition took too long");
            }
        }
        Ok(Some(Some(language)))
    }

    fn live(&mut self, s: &Start, among: &[String], t: &mut Taken, h: &mut Heard) -> Result<Option<Option<String>>, Stop> {
        let (mut opening, mut ended) = (Opening::default(), false);
        let mut language = s.language.clone();
        while language.is_none() && !ended {
            match self.sound(t)? {
                None => return Ok(None),
                Some(None) => ended = true,
                Some(Some(x)) => opening.push(&x),
            }
            let engine = self.engine;
            if opening.look(ended, |x| self.work(h, || engine.speech(x))) {
                language = self.decide(s, among, opening.sound(), h)?;
            }
        }
        let Some(language) = language else {
            return Ok(Some(None));
        };
        h.offset = opening.dropped as f32 / RATE as f32;
        let m = self.models(&language, among, h)?;
        let mut r = Session::new(&m, &language, Options::default()).map_err(|e| Stop::Fail(Code::Language, e))?;
        r.set_context_phrases(&s.hints.iter().map(String::as_str).collect::<Vec<_>>(), HINT_SCORE);
        let mut next = Some(opening.sound);
        loop {
            if let Some(x) = next.take() {
                for x in x.chunks(RATE as usize) {
                    let events = self.work(h, || r.push(x));
                    self.tell(events, h)?;
                }
            }
            if ended {
                break;
            }
            match self.sound(t)? {
                None => return Ok(None),
                Some(None) => ended = true,
                Some(Some(x)) => next = Some(x),
            }
        }
        let events = self.work(h, || r.finish());
        self.tell(events, h)?;
        Ok(Some(Some(language)))
    }

    fn tell(&mut self, events: Vec<Event>, h: &mut Heard) -> Result<(), Stop> {
        let mut partial = None;
        for e in events {
            match h.event(e) {
                Some(p @ Reply::Partial { .. }) => partial = Some(p),
                Some(r) => write_reply(&mut self.peer, &r)?,
                None => {}
            }
        }
        Ok(partial.map_or(Ok(()), |p| write_reply(&mut self.peer, &p))?)
    }
}
