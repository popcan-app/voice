use std::io::Write;
use std::os::fd::{AsRawFd, OwnedFd};
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::time::{Duration, Instant};

const USAGE: &str = "voice --run DIR --models DIR [--idle 300] [--threads N] [--steps 8] [--mode 660]";
const TICK: Duration = Duration::from_millis(200);
const EARLY: Duration = Duration::from_secs(3);
const NOT_STARTED: &str = "the program does not start, its log says why";

type Fail = Box<dyn std::error::Error>;

struct Options {
    run: PathBuf,
    models: PathBuf,
    idle: Duration,
    threads: Option<u64>,
    steps: u64,
    mode: u32,
}

fn options(mut a: impl Iterator<Item = String>) -> Result<Options, Fail> {
    let mut o =
        Options { run: PathBuf::new(), models: PathBuf::new(), idle: Duration::from_secs(300), threads: None, steps: 8, mode: 0o660 };
    while let Some(k) = a.next() {
        let v = a.next().ok_or(USAGE)?;
        let number = |lo: u64, hi: u64| match v.parse() {
            Ok(n) if (lo..=hi).contains(&n) => Ok(n),
            _ => Err(format!("{k} is {lo} to {hi}")),
        };
        match k.as_str() {
            "--run" => o.run = v.into(),
            "--models" => o.models = v.into(),
            "--idle" => o.idle = Duration::from_secs(number(0, 86_400)?),
            "--threads" => o.threads = Some(number(1, 16)?),
            "--steps" => o.steps = number(2, 16)?,
            "--mode" => o.mode = u32::from_str_radix(&v, 8)? & 0o777,
            _ => return Err(USAGE.into()),
        }
    }
    if o.run.as_os_str().is_empty() || o.models.as_os_str().is_empty() {
        return Err(USAGE.into());
    }
    Ok(o)
}

struct Part {
    name: &'static str,
    path: PathBuf,
    listener: UnixListener,
    command: Command,
    refusal: Vec<u8>,
    child: Option<(Child, Instant)>,
}

#[derive(PartialEq)]
enum End {
    Rest,
    Failed,
}

impl Part {
    fn new(name: &'static str, path: PathBuf, mode: u32, command: Command, refusal: Vec<u8>) -> Result<Part, Fail> {
        match std::fs::symlink_metadata(&path) {
            Ok(m) if m.file_type().is_socket() => std::fs::remove_file(&path)?,
            Ok(_) => return Err(format!("{} is taken by something else", path.display()).into()),
            Err(_) => {}
        }
        let listener = UnixListener::bind(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))?;
        Ok(Part { name, path, listener, command, refusal, child: None })
    }

    fn wanted(&self) -> bool {
        let mut p = libc::pollfd { fd: self.listener.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one valid pollfd that lives through the call.
        unsafe { libc::poll(&mut p, 1, 0) > 0 }
    }

    fn start(&mut self) -> bool {
        let child = self.listener.try_clone().and_then(|l| self.command.stdin(Stdio::from(OwnedFd::from(l))).spawn());
        self.command.stdin(Stdio::null());
        match child {
            Ok(c) => self.child = Some((c, Instant::now())),
            Err(e) => {
                eprintln!("voice: {}: {e}", self.name);
                self.refuse();
            }
        }
        self.child.is_some()
    }

    fn refuse(&self) {
        while self.wanted() {
            let Ok((mut s, _)) = self.listener.accept() else { return };
            let _ = s.set_write_timeout(Some(Duration::from_secs(1)));
            let _ = s.write_all(&self.refusal);
        }
    }

    fn ended(&mut self) -> Option<End> {
        let (child, since) = self.child.as_mut()?;
        let status = child.try_wait().ok()??;
        let early = since.elapsed() < EARLY;
        self.child = None;
        if status.success() {
            return Some(End::Rest);
        }
        eprintln!("voice: {} ended: {status}", self.name);
        if early {
            self.refuse();
        }
        Some(End::Failed)
    }
}

fn serve(parts: &mut [Part], idle: Duration) {
    let mut rest = Instant::now() + idle;
    loop {
        for p in parts.iter_mut() {
            match p.ended() {
                Some(End::Rest) => rest = Instant::now(),
                Some(End::Failed) => rest = Instant::now() + idle,
                None => {}
            }
            if p.child.is_none() && p.wanted() && !p.start() {
                rest = Instant::now() + idle;
            }
        }
        if !idle.is_zero() && Instant::now() >= rest && parts.iter().all(|p| p.child.is_none()) {
            return;
        }
        std::thread::sleep(TICK);
    }
}

fn parts(o: &Options, programs: &Path) -> Result<Vec<Part>, Fail> {
    let share = programs.join("../share/voice");
    let idle = o.idle.as_secs().to_string();
    let mut hear = Command::new(programs.join("voice-recognize"));
    hear.args(["serve", "--socket", "-", "--idle", &idle, "--models"]).arg(&o.models);
    let mut speak = Command::new(programs.join("speak"));
    speak.args(["--socket", "-", "--idle", &idle, "--steps", &o.steps.to_string(), "--voices"]).arg(&o.models);
    speak.arg("--share").arg(share);
    if let Some(n) = o.threads {
        hear.args(["--threads", &n.to_string()]);
        speak.args(["--threads", &n.to_string()]);
    }
    let said = format!(r#"{{"type":"error","code":"start","message":"{NOT_STARTED}"}}"#);
    let framed = [&b"J"[..], &(said.len() as u32).to_le_bytes(), said.as_bytes()].concat();
    let line = format!("{{\"error\":\"start\",\"message\":\"{NOT_STARTED}\"}}\n").into_bytes();
    Ok(vec![
        Part::new("voice-recognize", o.run.join("recognize.sock"), o.mode, hear, framed)?,
        Part::new("speak", o.run.join("speak.sock"), o.mode, speak, line)?,
    ])
}

fn run() -> Result<(), Fail> {
    let o = options(std::env::args().skip(1))?;
    let own = std::env::current_exe()?;
    let mut parts = parts(&o, own.parent().ok_or("no folder of programs")?)?;
    serve(&mut parts, o.idle);
    for p in &parts {
        let _ = std::fs::remove_file(&p.path);
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("voice: {e}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::os::unix::net::UnixStream;

    fn part(name: &'static str, script: &str) -> Part {
        let dir = std::env::temp_dir().join(format!("voice-start-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut c = Command::new("/bin/sh");
        c.args(["-c", script]);
        Part::new(name, dir.join(name), 0o600, c, b"no".to_vec()).unwrap()
    }

    #[test]
    fn a_program_that_fails_at_once_is_answered_for() {
        let mut p = [part("fails", "exit 3")];
        let path = p[0].path.clone();
        let asking = std::thread::spawn(move || {
            let mut said = String::new();
            UnixStream::connect(path).unwrap().read_to_string(&mut said).unwrap();
            said
        });
        serve(&mut p, Duration::from_secs(1));
        assert_eq!(asking.join().unwrap(), "no");
    }

    #[test]
    fn a_missing_program_is_answered_for() {
        let mut p = part("missing", "");
        p.command = Command::new("/nowhere");
        let mut s = UnixStream::connect(&p.path).unwrap();
        assert!(!p.start());
        let mut said = String::new();
        s.read_to_string(&mut said).unwrap();
        assert_eq!(said, "no");
    }

    #[test]
    fn nothing_runs_until_somebody_connects_and_it_ends_with_its_last_program() {
        let mut p = [part("rests", "sleep 0.5"), part("unused", "exit 9")];
        let begin = Instant::now();
        serve(&mut p, Duration::from_secs(1));
        assert!(begin.elapsed() >= Duration::from_secs(1));
        assert!(p[0].start());
        let begin = Instant::now();
        serve(&mut p, Duration::from_secs(0).max(Duration::from_millis(100)));
        assert!(begin.elapsed() < Duration::from_secs(5));
        assert!(p.iter().all(|p| p.child.is_none()));
    }

    #[test]
    fn a_file_in_the_place_of_a_socket_stays() {
        let path = std::env::temp_dir().join(format!("voice-start-file-{}", std::process::id()));
        std::fs::write(&path, "mine").unwrap();
        assert!(Part::new("x", path.clone(), 0o600, Command::new("x"), Vec::new()).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"mine");
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn options_are_read() {
        let read = |s: &str| options(s.split_whitespace().map(String::from));
        let o = read("--run r --models m --idle 0 --mode 600 --threads 2").unwrap();
        assert_eq!((o.mode, o.threads, o.idle), (0o600, Some(2), Duration::ZERO));
        for bad in ["", "--run r", "--run r --models m --idle x", "--run r --models m --what 1", "--run r --models m --steps 1"] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }
}
