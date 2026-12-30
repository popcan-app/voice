#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::fd::AsFd;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};

use voice_recognize::engine::Engine;
use voice_recognize::hear::{Hearing, Limits, Stop};
use voice_recognize::manifest::{BUILT_IN, Kind, Manifest, read};
use voice_recognize::watch::{Verdict, Watch};
use voice_recognize::wire::{Code, Reply, Request, Start, read_reply, write_reply, write_request};

const USAGE: &str = "voice-recognize serve --socket PATH --models DIR [--manifest FILE] [--mode 600] [--threads N] [--keep 1] [--peers 4]
                      [--idle 300] [--silent 30] [--longest 120] [--stuck 60]
                      PATH - takes the listening socket from the standard input
voice-recognize check --models DIR [--manifest FILE]
voice-recognize ask --socket PATH [--language L | --among L,L] [--rate 16000] [--partial] [--paced] [--hints W,W] FILE";

const EXIT_STUCK: i32 = 70;

type Fail = Box<dyn std::error::Error>;

struct Args {
    values: BTreeMap<String, String>,
    rest: Vec<String>,
}

impl Args {
    fn parse(mut a: impl Iterator<Item = String>) -> Result<Args, Fail> {
        let (mut values, mut rest) = (BTreeMap::new(), Vec::new());
        while let Some(k) = a.next() {
            match k.strip_prefix("--") {
                Some(f @ ("partial" | "paced")) => drop(values.insert(f.to_string(), String::new())),
                Some(f) => drop(values.insert(f.to_string(), a.next().ok_or(format!("--{f} needs a value"))?)),
                None => rest.push(k),
            }
        }
        Ok(Args { values, rest })
    }

    fn take(&mut self, k: &str) -> Option<String> {
        self.values.remove(k)
    }

    fn path(&mut self, k: &str) -> Result<PathBuf, Fail> {
        Ok(self.take(k).ok_or(format!("--{k} is needed"))?.into())
    }

    fn number(&mut self, k: &str, default: u64, lo: u64, hi: u64) -> Result<u64, Fail> {
        let v = self.take(k).map_or(Ok(default), |v| v.parse())?;
        if (lo..=hi).contains(&v) { Ok(v) } else { Err(format!("--{k} is {lo} to {hi}").into()) }
    }

    fn end(self) -> Result<Vec<String>, Fail> {
        match self.values.into_keys().next() {
            Some(k) => Err(format!("--{k} is not known").into()),
            None => Ok(self.rest),
        }
    }

    fn manifest(&mut self) -> Result<Manifest, Fail> {
        Ok(match self.take("manifest") {
            Some(p) => Manifest::parse(&std::fs::read_to_string(p)?)?,
            None => Manifest::parse(BUILT_IN)?,
        })
    }
}

fn main() -> ExitCode {
    let mut a = std::env::args().skip(1);
    let r = match (a.next().as_deref(), Args::parse(a)) {
        (_, Err(e)) => Err(e),
        (Some("serve"), Ok(a)) => serve(a),
        (Some("check"), Ok(a)) => check(a),
        (Some("ask"), Ok(a)) => ask(a),
        _ => Err(USAGE.into()),
    };
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

fn listen(socket: &Path, mode: u32) -> Result<UnixListener, Fail> {
    if socket == Path::new("-") {
        return Ok(std::io::stdin().as_fd().try_clone_to_owned()?.into());
    }
    match std::fs::symlink_metadata(socket) {
        Ok(m) if m.file_type().is_socket() => std::fs::remove_file(socket)?,
        Ok(_) => return Err("the path of the socket is taken by something else".into()),
        Err(_) => {}
    }
    let l = UnixListener::bind(socket)?;
    std::fs::set_permissions(socket, std::fs::Permissions::from_mode(mode))?;
    Ok(l)
}

fn serve(mut a: Args) -> Result<(), Fail> {
    let (socket, dir, manifest) = (a.path("socket")?, a.path("models")?, a.manifest()?);
    let mode = u32::from_str_radix(&a.take("mode").unwrap_or("600".into()), 8)? & 0o777;
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u64);
    let threads = a.number("threads", cores.min(4), 1, 16)? as usize;
    let keep = a.number("keep", 1, 1, 8)? as usize;
    let peers = a.number("peers", 4, 1, 32)? as usize;
    let idle = Duration::from_secs(a.number("idle", 300, 0, 86_400)?);
    let silent = Duration::from_secs(a.number("silent", 30, 1, 3600)?);
    let sound = Duration::from_secs(a.number("longest", 120, 1, 3600)?);
    let stuck = Duration::from_secs(a.number("stuck", 60, 5, 3600)?);
    a.end()?;
    let engine = Arc::new(Engine::open(dir, manifest, threads, keep)?);
    let watch = Arc::new(Watch::new(idle, stuck));
    let limits = Limits { sound, wall: sound * 2 + silent };
    let l = listen(&socket, mode)?;
    let w = watch.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(500));
            match w.verdict(Instant::now()) {
                Verdict::Go => {}
                Verdict::Idle => {
                    if socket != Path::new("-") {
                        let _ = std::fs::remove_file(&socket);
                    }
                    std::process::exit(0);
                }
                Verdict::Stuck => {
                    eprintln!("a step took longer than --stuck allows");
                    std::process::exit(EXIT_STUCK);
                }
            }
        }
    });
    for s in l.incoming() {
        let Ok(mut s) = s else {
            std::thread::sleep(Duration::from_millis(50));
            continue;
        };
        let _ = s.set_read_timeout(Some(silent));
        let _ = s.set_write_timeout(Some(Duration::from_secs(10)));
        let (engine, watch) = (engine.clone(), watch.clone());
        let spawned = std::thread::Builder::new().name("peer".into()).spawn(move || {
            let Some(_peer) = watch.peer(peers) else {
                let _ = write_reply(&mut s, &Reply::Error { code: Code::Busy, message: "too many at once".into() });
                return;
            };
            let mut h = Hearing { engine: &engine, watch: &watch, limits, peer: s };
            let end = catch_unwind(AssertUnwindSafe(|| h.serve()))
                .unwrap_or_else(|_| Err(Stop::Fail(Code::Internal, "the recognition failed".into())));
            if let Err(Stop::Fail(code, message)) = end {
                let _ = write_reply(&mut h.peer, &Reply::Error { code, message });
            }
        });
        if spawned.is_err() {
            eprintln!("no thread for a connection");
        }
    }
    Ok(())
}

fn check(mut a: Args) -> Result<(), Fail> {
    let (dir, manifest) = (a.path("models")?, a.manifest()?);
    a.end()?;
    let mut bad = 0;
    for e in &manifest.files {
        let there = dir.join(&e.file).exists();
        if !there && e.kind == Kind::Recognizer {
            continue;
        }
        match read(&dir, e) {
            Ok(_) => println!("ok {} {}", e.file, e.languages.join(",")),
            Err(m) => {
                bad += 1;
                println!("bad {m}");
            }
        }
    }
    if bad == 0 { Ok(()) } else { Err(format!("{bad} bad").into()) }
}

fn ask(mut a: Args) -> Result<(), Fail> {
    let list = |v: Option<String>| v.map(|v| v.split(',').map(str::to_string).collect()).unwrap_or_default();
    let socket = a.path("socket")?;
    let start = Start {
        language: a.take("language"),
        among: list(a.take("among")),
        rate: Some(a.number("rate", 16_000, 1, 192_000)? as u32),
        partial: a.take("partial").is_some(),
        hints: list(a.take("hints")),
    };
    let paced = a.take("paced").is_some();
    let rest = a.end()?;
    let [file] = rest.as_slice() else {
        return Err(USAGE.into());
    };
    let mut b = Vec::new();
    std::fs::File::open(file)?.read_to_end(&mut b)?;
    let mut s = UnixStream::connect(socket)?;
    let mut w = s.try_clone()?;
    let step = start.rate.unwrap_or(16_000) as usize / 5;
    write_request(&mut w, &Request::Start(start))?;
    let send = std::thread::spawn(move || {
        for c in b.chunks(step) {
            if write_request(&mut w, &Request::Audio(c.to_vec())).is_err() {
                return;
            }
            if paced {
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        let _ = write_request(&mut w, &Request::End);
    });
    let mut out = std::io::stdout().lock();
    loop {
        let r = read_reply(&mut s).map_err(|e| format!("{e:?}"))?;
        writeln!(out, "{}", serde_json::to_string(&r)?)?;
        match r {
            Reply::Done { .. } => break,
            Reply::Error { .. } => return Err("refused".into()),
            _ => {}
        }
    }
    let _ = send.join();
    Ok(())
}
