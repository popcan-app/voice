use speak::{protocol::Head, server, voices::Voice, Engine, Loader, Result};
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Tone {
    pause: Duration,
}

impl Engine for Tone {
    fn rate(&self) -> u32 {
        1000
    }
    fn say(&mut self, s: &str, _: f32, out: &mut dyn FnMut(&[f32]) -> bool) -> Result<()> {
        std::thread::sleep(self.pause);
        if s.contains("panic") {
            panic!("engine");
        }
        if s.contains("fail") {
            return Err("the voice failed".into());
        }
        out(&vec![0.5; s.chars().count() * 10]);
        Ok(())
    }
}

struct Tones {
    loads: Arc<AtomicUsize>,
    pause: Duration,
}

impl Loader for Tones {
    fn load(&self, _: &Voice) -> Result<Box<dyn Engine>> {
        self.loads.fetch_add(1, Ordering::SeqCst);
        Ok(Box::new(Tone { pause: self.pause }))
    }
}

struct Place {
    dir: PathBuf,
    loads: Arc<AtomicUsize>,
    server: Option<std::thread::JoinHandle<Result<()>>>,
}

impl Place {
    fn new(name: &str, pause: u64, limits: server::Limits) -> Self {
        let dir = std::env::temp_dir().join(format!("speak-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("m.onnx"), b"x").unwrap();
        for (id, l) in [("anna", "en"), ("olga", "ru")] {
            let card = format!(r#"{{"engine":"piper","language":"{l}","name":"{id}","model":"m.onnx"}}"#);
            std::fs::write(dir.join(format!("{id}.voice.json")), card).unwrap();
        }
        let loads = Arc::new(AtomicUsize::new(0));
        let listener = UnixListener::bind(dir.join("s")).unwrap();
        let loader = Tones { loads: loads.clone(), pause: Duration::from_millis(pause) };
        let root = dir.clone();
        let server = Some(std::thread::spawn(move || server::serve(listener, root, Box::new(loader), limits)));
        Self { dir, loads, server }
    }

    fn open(&self, request: &str) -> UnixStream {
        let mut s = UnixStream::connect(self.dir.join("s")).unwrap();
        s.write_all(request.as_bytes()).unwrap();
        s
    }

    fn ask(&self, request: &str) -> (Head, usize, Option<Head>) {
        let mut all = Vec::new();
        self.open(request).read_to_end(&mut all).unwrap();
        let at = all.iter().position(|b| *b == b'\n').unwrap();
        let head: Head = serde_json::from_slice(&all[..at]).unwrap();
        let (mut rest, mut sound) = (&all[at + 1..], 0);
        while rest.len() >= 4 {
            let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
            rest = &rest[4..];
            if n == 0 {
                return (head, sound, Some(serde_json::from_slice(rest).unwrap()));
            }
            sound += n / 2;
            rest = &rest[n..];
        }
        (head, sound, None)
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn limits() -> server::Limits {
    server::Limits { idle: Duration::ZERO, ..Default::default() }
}

#[test]
fn speaks_and_finds_the_voice() {
    let p = Place::new("speaks", 0, limits());
    let (head, sound, end) = p.ask("{\"text\":\"Hello. World.\"}\n");
    assert_eq!((head.voice.as_deref(), head.rate), (Some("anna"), Some(1000)));
    assert_eq!((sound, end), (120 + 300, Some(Head::default())));
    let (head, ..) = p.ask("{\"text\":\"Откройте Settings\"}\n");
    assert_eq!(head.language.as_deref(), Some("ru"));
    let (head, ..) = p.ask("{\"text\":\"สวัสดีครับ\"}\n");
    assert_eq!(head.error.as_deref(), Some("language"));
    let (head, ..) = p.ask("{\"text\":\"x\",\"language\":\"en-US\"}\n");
    assert_eq!(head.voice.as_deref(), Some("anna"));
}

#[test]
fn keeps_one_voice_loaded() {
    let p = Place::new("keeps", 0, limits());
    for v in ["anna", "anna", "olga", "olga", "anna"] {
        p.ask(&format!("{{\"text\":\"x\",\"voice\":\"{v}\"}}\n"));
    }
    assert_eq!(p.loads.load(Ordering::SeqCst), 3);
}

#[test]
fn reports_errors_and_lives_on() {
    let p = Place::new("errors", 0, limits());
    let (_, sound, end) = p.ask("{\"text\":\"Good. This will fail. Never.\"}\n");
    assert_eq!((sound, end.unwrap().error.as_deref()), (50 + 150, Some("internal")));
    let (_, _, end) = p.ask("{\"text\":\"panic\",\"voice\":\"anna\"}\n");
    assert_eq!(end.unwrap().error.as_deref(), Some("internal"));
    assert_eq!(p.ask("{\"text\":\"Good.\"}\n").2, Some(Head::default()));
    assert_eq!(p.ask("nonsense\n").0.error.as_deref(), Some("request"));
    assert_eq!(p.ask("{\"text\":\" \"}\n").0.error.as_deref(), Some("empty"));
    assert_eq!(p.ask("{\"text\":\"x\",\"voice\":\"../x\"}\n").0.error.as_deref(), Some("voice"));
}

#[test]
fn first_sound_comes_before_the_last_sentence() {
    let p = Place::new("first", 200, limits());
    let start = Instant::now();
    let mut s = p.open("{\"text\":\"One. Two. Three. Four. Five.\",\"voice\":\"anna\"}\n");
    let mut line = Vec::new();
    let mut b = [0u8; 1];
    while b[0] != b'\n' {
        s.read_exact(&mut b).unwrap();
        line.push(b[0]);
    }
    s.read_exact(&mut [0u8; 4]).unwrap();
    let first = start.elapsed();
    s.read_to_end(&mut line).unwrap();
    assert!(first + Duration::from_millis(600) < start.elapsed(), "{first:?}");
}

#[test]
fn refuses_when_too_many_wait_and_stops_for_a_client_that_left() {
    let p = Place::new("many", 300, server::Limits { waiting: 2, ..limits() });
    let first = p.open("{\"text\":\"One. Two. Three. Four. Five. Six. Seven. Eight.\",\"voice\":\"anna\"}\n");
    let _second = p.open("{\"text\":\"Two\",\"voice\":\"anna\"}\n");
    assert_eq!(p.ask("{\"text\":\"Three\"}\n").0.error.as_deref(), Some("busy"));
    drop(first);
    std::thread::sleep(Duration::from_millis(1500));
    let start = Instant::now();
    assert_eq!(p.ask("{\"text\":\"Four\",\"voice\":\"anna\"}\n").2, Some(Head::default()));
    assert!(start.elapsed() < Duration::from_millis(900));
}

#[test]
fn limits_the_length_of_the_sound() {
    let p = Place::new("length", 0, server::Limits { seconds: 0.5, ..limits() });
    let (_, sound, end) =
        p.ask("{\"text\":\"Good good. Good good. Good good. Good good. Good good.\",\"voice\":\"anna\"}\n");
    assert!(sound <= 1000, "{sound}");
    assert_eq!(end.unwrap().error.as_deref(), Some("length"));
}

#[test]
fn ends_when_idle() {
    let mut p = Place::new("idle", 0, server::Limits { idle: Duration::from_millis(300), ..Default::default() });
    p.ask("{\"text\":\"x\",\"voice\":\"anna\"}\n");
    let start = Instant::now();
    p.server.take().unwrap().join().unwrap().unwrap();
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn a_long_run_of_signs_takes_no_time() {
    let start = Instant::now();
    for language in ["no", "ru", "en"] {
        for s in speak::split::sentences(&("a".to_string() + &"-".repeat(7000))) {
            speak::numbers::spell(&s, language);
        }
    }
    assert!(start.elapsed() < Duration::from_secs(10), "{:?}", start.elapsed());
}
