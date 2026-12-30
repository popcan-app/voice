use crate::protocol::{read_request, write_end, write_head, write_sound, Head, Request, LONGEST_REQUEST};
use crate::voices::{list, Voice};
use crate::{fail, language, numbers, split, Engine, Fail, Loader, Result};
use std::io::Read;
use std::net::Shutdown;
use std::os::unix::net::{UnixListener, UnixStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Limits {
    pub waiting: usize,
    pub idle: Duration,
    pub read: Duration,
    pub write: Duration,
    pub seconds: f32,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            waiting: 8,
            idle: Duration::from_secs(300),
            read: Duration::from_secs(5),
            write: Duration::from_secs(30),
            seconds: 900.0,
        }
    }
}

struct Loaded {
    id: String,
    engine: Box<dyn Engine>,
}

struct Shared {
    root: PathBuf,
    loader: Box<dyn Loader>,
    limits: Limits,
    engine: Mutex<Option<Loaded>>,
    open: AtomicUsize,
    last: Mutex<Instant>,
}

pub fn serve(listener: UnixListener, root: PathBuf, loader: Box<dyn Loader>, limits: Limits) -> Result<()> {
    listener.set_nonblocking(false).map_err(|e| e.to_string())?;
    let shared = Arc::new(Shared {
        root,
        loader,
        limits,
        engine: Mutex::new(None),
        open: AtomicUsize::new(0),
        last: Mutex::new(Instant::now()),
    });
    loop {
        if !ready(&listener, &shared)? {
            return Ok(());
        }
        let Ok((mut stream, _)) = listener.accept() else { continue };
        let _ = stream.set_read_timeout(Some(shared.limits.read));
        let _ = stream.set_write_timeout(Some(shared.limits.write));
        if shared.open.load(Ordering::SeqCst) >= shared.limits.waiting {
            let _ = write_head(&mut stream, &Head::from(fail("busy", "too many at once")));
            part(&mut stream);
            continue;
        }
        shared.open.fetch_add(1, Ordering::SeqCst);
        let s = shared.clone();
        std::thread::spawn(move || {
            struct Leave(Arc<Shared>);
            impl Drop for Leave {
                fn drop(&mut self) {
                    *self.0.last.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now();
                    self.0.open.fetch_sub(1, Ordering::SeqCst);
                }
            }
            let leave = Leave(s);
            let spoke = answer(stream, &leave.0);
            drop(leave);
            if spoke {
                give_back();
            }
        });
    }
}

fn give_back() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    unsafe {
        libc::malloc_trim(0);
    }
}

fn ready(listener: &UnixListener, shared: &Shared) -> Result<bool> {
    use std::os::fd::AsRawFd;
    loop {
        let mut wait = -1;
        if !shared.limits.idle.is_zero() {
            let spent = shared.last.lock().unwrap_or_else(|e| e.into_inner()).elapsed();
            let busy = shared.open.load(Ordering::SeqCst) > 0;
            if spent >= shared.limits.idle && !busy {
                return Ok(false);
            }
            let left = if busy { shared.limits.idle } else { shared.limits.idle - spent };
            wait = left.as_millis().clamp(1, 60_000) as i32;
        }
        let mut p = libc::pollfd { fd: listener.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        match unsafe { libc::poll(&mut p, 1, wait) } {
            n if n > 0 => return Ok(true),
            0 => {}
            _ if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted => {}
            _ => return Err("the socket failed".into()),
        }
    }
}

fn answer(mut stream: UnixStream, shared: &Shared) -> bool {
    let outcome =
        catch_unwind(AssertUnwindSafe(|| read_request(&mut stream).and_then(|r| respond(&mut stream, shared, r))))
            .unwrap_or_else(|_| Err("the request failed".into()));
    let Err(e) = outcome else { return true };
    eprintln!("speak: {}: {}", e.code, e.message);
    let _ = write_head(&mut stream, &Head::from(e));
    part(&mut stream);
    false
}

fn part(stream: &mut UnixStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(100)));
    let _ = std::io::copy(&mut stream.take(2 * LONGEST_REQUEST), &mut std::io::sink());
}

pub fn pick(voices: &[Voice], r: &Request) -> Result<Voice> {
    if !r.voice.is_empty() {
        return voices.iter().find(|v| v.id == r.voice).cloned().ok_or_else(|| fail("voice", "no such voice"));
    }
    let wanted = if r.language.is_empty() {
        let installed: Vec<String> = voices.iter().map(|v| v.card.language.clone()).collect();
        language::find(&r.text, &installed, &r.prefer)
    } else {
        Some(r.language.split(['-', '_']).next().unwrap_or_default().to_lowercase())
    };
    wanted
        .and_then(|l| voices.iter().find(|v| v.card.language == l).cloned())
        .ok_or_else(|| fail("language", "no voice for this language"))
}

fn respond(stream: &mut UnixStream, shared: &Shared, r: Request) -> Result<()> {
    let voices = list(&shared.root)?;
    if r.list {
        let all: Vec<_> = voices
            .iter()
            .map(|v| serde_json::json!({"voice": v.id, "language": v.card.language, "name": v.card.name}))
            .collect();
        return Ok(write_head(stream, &serde_json::json!({ "voices": all })).map_err(|e| e.to_string())?);
    }
    let voice = pick(&voices, &r)?;
    let mut slot = shared.engine.lock().unwrap_or_else(|e| {
        let mut slot = e.into_inner();
        *slot = None;
        slot
    });
    let ready = slot.as_mut().is_some_and(|l| l.id == voice.id || l.engine.turn_to(&voice));
    if !ready {
        *slot = None;
        give_back();
    }
    let engine = match slot.take() {
        Some(l) => l.engine,
        None => shared.loader.load(&voice).map_err(|e| fail("model", e.message))?,
    };
    *slot = Some(Loaded { id: voice.id.clone(), engine });
    let engine = &mut slot.as_mut().ok_or("no engine")?.engine;
    let rate = engine.rate();
    let head = Head {
        language: Some(voice.card.language.clone()),
        voice: Some(voice.id),
        rate: Some(rate),
        ..Head::default()
    };
    if write_head(stream, &head).is_err() {
        return Ok(());
    }
    let most = (shared.limits.seconds * rate as f32) as usize;
    let (mut sent, mut gone, mut full) = (0usize, false, false);
    let mut trouble: Option<Fail> = None;
    let spelled = split::sentences(&r.text).into_iter().map(|s| numbers::spell(&s, &voice.card.language));
    for s in spelled.flat_map(|s| split::sentences(&s)) {
        let done = catch_unwind(AssertUnwindSafe(|| {
            engine.say(&s, r.speed, &mut |samples| {
                full = sent + samples.len() > most;
                gone = !full && write_sound(stream, samples).is_err();
                sent += samples.len();
                !full && !gone
            })
        }))
        .unwrap_or_else(|_| Err("the voice failed".into()));
        if let Err(e) = done {
            trouble = Some(e);
        }
        if gone {
            return Ok(());
        }
        if full {
            trouble = Some(fail("length", "the sound is too long"));
        }
        if trouble.is_some() {
            break;
        }
        let pause = vec![0.0; rate as usize * 3 / 20];
        sent += pause.len();
        if write_sound(stream, &pause).is_err() {
            return Ok(());
        }
    }
    if let Some(e) = &trouble {
        eprintln!("speak: {}: {}", e.code, e.message);
    }
    if trouble.as_ref().is_some_and(|e| e.code == "internal") {
        *slot = None;
    }
    let _ = write_end(stream, trouble);
    Ok(())
}
