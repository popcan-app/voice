use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use voice_recognize::wire::{Code, Reply, Request, Start, read_reply, write_request};

struct Server {
    child: Child,
    dir: PathBuf,
}

impl Server {
    fn start(name: &str, more: &[&str]) -> Option<Server> {
        let Some(models) = std::env::var_os("VOICE_MODELS") else {
            eprintln!("VOICE_MODELS is not set, skipped");
            return None;
        };
        let dir = std::env::temp_dir().join(format!("voice-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let child = Command::new(env!("CARGO_BIN_EXE_voice-recognize"))
            .args(["serve", "--threads", "2", "--socket"])
            .arg(dir.join("s"))
            .arg("--models")
            .arg(models)
            .args(more)
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let s = Server { child, dir };
        let until = Instant::now() + Duration::from_secs(20);
        while UnixStream::connect(s.dir.join("s")).is_err() {
            assert!(Instant::now() < until, "the server did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        Some(s)
    }

    fn peer(&self) -> UnixStream {
        let s = UnixStream::connect(self.dir.join("s")).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(60))).unwrap();
        s
    }

    fn hear(&self, start: Start, pcm: &[u8]) -> Vec<Reply> {
        hear(&mut self.peer(), start, pcm)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn hear(s: &mut UnixStream, start: Start, pcm: &[u8]) -> Vec<Reply> {
    let mut w = s.try_clone().unwrap();
    std::thread::scope(|t| {
        t.spawn(move || {
            let _ = write_request(&mut w, &Request::Start(start));
            for c in pcm.chunks(6400) {
                if write_request(&mut w, &Request::Audio(c.to_vec())).is_err() {
                    return;
                }
            }
            let _ = write_request(&mut w, &Request::End);
        });
        let mut all = Vec::new();
        loop {
            let r = read_reply(s).unwrap();
            let end = matches!(r, Reply::Done { .. } | Reply::Error { .. });
            all.push(r);
            if end {
                return all;
            }
        }
    })
}

fn clip(name: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sound").join(name)).unwrap()
}

fn done(r: &[Reply]) -> (&str, Option<&str>) {
    match r.last() {
        Some(Reply::Done { text, language, .. }) => (text, language.as_deref()),
        other => panic!("{other:?}"),
    }
}

fn code(r: &[Reply]) -> Code {
    match r.last() {
        Some(Reply::Error { code, .. }) => *code,
        other => panic!("{other:?}"),
    }
}

fn among(l: &[&str]) -> Vec<String> {
    l.iter().map(|s| s.to_string()).collect()
}

#[test]
fn phrases_in_two_languages_whole_and_live() {
    let Some(s) = Server::start("speech", &[]) else {
        return;
    };
    for partial in [false, true] {
        for (file, language, word) in [("en.s16", "en", "hospital"), ("ru.s16", "ru", "аристотеля")] {
            let r = s.hear(Start { among: among(&["en", "ru", "uk"]), partial, ..Start::default() }, &clip(file));
            let (text, heard) = done(&r);
            assert_eq!(heard, Some(language));
            assert!(text.to_lowercase().contains(word), "{text}");
            assert_eq!(r.iter().any(|r| matches!(r, Reply::Partial { .. })), partial);
            let phrases: Vec<&str> =
                r.iter().filter_map(|r| if let Reply::Phrase { text, .. } = r { Some(text.as_str()) } else { None }).collect();
            assert_eq!(phrases.join(" "), text);
        }
    }
}

#[test]
fn the_clips_of_the_browser_say_what_their_list_says() {
    let Some(models) = std::env::var_os("VOICE_MODELS").map(PathBuf::from) else {
        return;
    };
    let browser = Path::new(env!("CARGO_MANIFEST_DIR")).join("../browser");
    let list: serde_json::Value = serde_json::from_slice(&std::fs::read(browser.join("clips.json")).unwrap()).unwrap();
    for c in list.as_array().unwrap() {
        let (model, language) = (c["model"].as_str().unwrap(), c["language"].as_str().unwrap());
        let file = format!("{model}.tzf");
        if !models.join(&file).is_file() {
            continue;
        }
        let one = std::env::temp_dir().join(format!("voice-only-{model}-{}", std::process::id()));
        std::fs::create_dir_all(&one).unwrap();
        for f in ["silero_vad.onnx", "tinylid.bin", &file] {
            std::os::unix::fs::symlink(std::fs::canonicalize(models.join(f)).unwrap(), one.join(f)).unwrap();
        }
        let s = Server::start("clips", &["--models", one.to_str().unwrap()]).unwrap();
        let sound = std::fs::read(browser.join(format!("clips/{model}.s16"))).unwrap();
        let r = s.hear(Start { language: Some(language.into()), ..Start::default() }, &sound);
        std::fs::remove_dir_all(&one).unwrap();
        assert_eq!(done(&r).0, c["text"].as_str().unwrap(), "{model}");
    }
}

#[test]
fn telephone_sound() {
    let Some(s) = Server::start("phone", &[]) else {
        return;
    };
    let half: Vec<u8> = clip("en.s16")
        .chunks_exact(4)
        .flat_map(|b| {
            ((i32::from(i16::from_le_bytes([b[0], b[1]])) + i32::from(i16::from_le_bytes([b[2], b[3]]))) / 2).to_le_bytes()[..2].to_vec()
        })
        .collect();
    let r = s.hear(Start { language: Some("en".into()), rate: Some(8000), ..Start::default() }, &half);
    assert!(done(&r).0.to_lowercase().contains("hospital"), "{r:?}");
}

#[test]
fn one_connection_hears_several_phrases_and_silence_is_nothing() {
    let Some(s) = Server::start("many", &[]) else {
        return;
    };
    let mut p = s.peer();
    for partial in [false, true] {
        let r = hear(&mut p, Start { partial, ..Start::default() }, &vec![0; 32_000 * 12]);
        assert_eq!(done(&r), ("", None));
        let r = hear(&mut p, Start { language: Some("en".into()), partial, ..Start::default() }, &clip("en.s16"));
        assert!(!done(&r).0.is_empty());
        write_request(&mut p, &Request::Start(Start { partial, ..Start::default() })).unwrap();
        write_request(&mut p, &Request::Audio(vec![0; 640])).unwrap();
        write_request(&mut p, &Request::Cancel).unwrap();
        assert_eq!(read_reply(&mut p).unwrap(), Reply::Ready);
    }
}

#[test]
fn a_short_word_is_heard_without_waiting_for_the_end() {
    let Some(s) = Server::start("short", &[]) else {
        return;
    };
    let mut p = s.peer();
    let word = &clip("en.s16")[38_400..51_200];
    write_request(&mut p, &Request::Start(Start { among: among(&["en", "ru"]), partial: true, ..Start::default() })).unwrap();
    assert_eq!(read_reply(&mut p).unwrap(), Reply::Ready);
    for c in [&vec![0; 16_000], word, &vec![0; 96_000]].concat().chunks(6400) {
        write_request(&mut p, &Request::Audio(c.to_vec())).unwrap();
    }
    assert!(matches!(read_reply(&mut p).unwrap(), Reply::Language { .. }));
}

#[test]
fn what_is_refused() {
    let Some(s) = Server::start("limits", &["--longest", "5", "--silent", "1"]) else {
        return;
    };
    let start = |l: &str| Start { language: Some(l.into()), ..Start::default() };
    assert_eq!(code(&s.hear(start("xx"), &[])), Code::Language);
    assert_eq!(code(&s.hear(start("en,ru"), &[])), Code::Language);
    assert_eq!(code(&s.hear(Start { rate: Some(44_100), ..start("en") }, &[])), Code::Input);
    assert_eq!(code(&s.hear(Start { among: among(&["ru"]), ..start("en") }, &[])), Code::Input);
    for partial in [false, true] {
        assert_eq!(code(&s.hear(Start { partial, ..start("en") }, &vec![0; 32_000 * 6])), Code::Limit);
    }
    let mut p = s.peer();
    p.write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
    assert!(matches!(read_reply(&mut p).unwrap(), Reply::Error { code: Code::Input, .. }));
    let mut p = s.peer();
    write_request(&mut p, &Request::Start(start("en"))).unwrap();
    assert_eq!(read_reply(&mut p).unwrap(), Reply::Ready);
    assert!(matches!(read_reply(&mut p).unwrap(), Reply::Error { code: Code::Timeout, .. }));
    assert_eq!(p.read(&mut [0; 1]).unwrap(), 0);
}

#[test]
fn one_peer_too_many_is_told_so() {
    let Some(s) = Server::start("busy", &["--peers", "2"]) else {
        return;
    };
    let until = Instant::now() + Duration::from_secs(20);
    let mut kept = Vec::new();
    while kept.len() < 2 {
        assert!(Instant::now() < until);
        let mut p = s.peer();
        let _ = write_request(&mut p, &Request::Start(Start { language: Some("en".into()), ..Start::default() }));
        if matches!(read_reply(&mut p), Ok(Reply::Ready)) {
            kept.push(p);
        }
    }
    assert!(matches!(read_reply(&mut s.peer()).unwrap(), Reply::Error { code: Code::Busy, .. }));
}

#[test]
fn it_ends_when_idle_and_takes_its_socket_along() {
    let Some(mut s) = Server::start("idle", &["--idle", "1"]) else {
        return;
    };
    let r = s.hear(Start { language: Some("en".into()), ..Start::default() }, &clip("en.s16"));
    assert!(!done(&r).0.is_empty());
    assert!(s.child.wait().unwrap().success());
    assert!(!s.dir.join("s").exists());
}

#[test]
fn a_file_in_the_place_of_the_socket_stays() {
    let dir = std::env::temp_dir().join(format!("voice-taken-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("s"), "mine").unwrap();
    let Some(models) = std::env::var_os("VOICE_MODELS") else {
        return;
    };
    let out = Command::new(env!("CARGO_BIN_EXE_voice-recognize"))
        .args(["serve", "--socket"])
        .arg(dir.join("s"))
        .arg("--models")
        .arg(models)
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert_eq!(std::fs::read(dir.join("s")).unwrap(), b"mine");
    std::fs::remove_dir_all(&dir).unwrap();
}
