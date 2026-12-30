use ort::environment::Environment;
use speak::{server, voices::Kind, voices::Voice, Engine, Loader, Result};
use std::os::unix::{fs::PermissionsExt, net::UnixListener};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

struct Engines {
    threads: usize,
    steps: usize,
    runtime: PathBuf,
    environment: Mutex<Option<Environment>>,
    espeak: PathBuf,
}

impl Engines {
    fn environment(&self) -> Result<Environment> {
        let mut slot = self.environment.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            let fail = |e: String| format!("onnxruntime: {e}");
            let runtime = ort::init_from(&self.runtime).map_err(|e| fail(e.to_string()))?;
            *slot = Some(runtime.with_telemetry(false).build().map_err(|e| fail(e.to_string()))?);
        }
        slot.clone().ok_or_else(|| "onnxruntime".into())
    }
}

impl Loader for Engines {
    fn load(&self, voice: &Voice) -> Result<Box<dyn Engine>> {
        match voice.card.engine {
            Kind::Piper => {
                Ok(Box::new(speak::vits::Vits::load(&self.environment()?, voice, &self.espeak, self.threads)?))
            }
            Kind::Supertonic => Ok(Box::new(speak::supertonic::Supertonic::load(
                &self.environment()?,
                voice,
                self.threads,
                self.steps,
            )?)),
        }
    }
}

fn run() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let (mut socket, mut voices) = (None, None);
    let mut engines = Engines {
        threads: 0,
        steps: 8,
        runtime: "lib/libonnxruntime.so".into(),
        environment: Mutex::new(None),
        espeak: "espeak-ng-data".into(),
    };
    let mut limits = server::Limits::default();
    while let Some(name) = args.next() {
        let value = args.next().ok_or(format!("{name} needs a value"))?;
        let number = || value.parse::<u64>().map_err(|_| format!("{name} needs a number"));
        match name.as_str() {
            "--socket" => socket = Some(PathBuf::from(&value)),
            "--voices" => voices = Some(PathBuf::from(&value)),
            "--espeak" => engines.espeak = PathBuf::from(&value),
            "--runtime" => engines.runtime = PathBuf::from(&value),
            "--threads" => engines.threads = number()? as usize,
            "--steps" => engines.steps = number()?.clamp(2, 16) as usize,
            "--idle" => limits.idle = Duration::from_secs(number()?),
            _ => return Err(format!("unknown option {name}")),
        }
    }
    let socket = socket.ok_or("--socket is missing")?;
    let voices = voices.ok_or("--voices is missing")?;
    if engines.threads == 0 {
        engines.threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(4);
    }
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket).map_err(|e| format!("socket: {e}"))?;
    std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o660)).map_err(|e| e.to_string())?;
    let end = server::serve(listener, voices, Box::new(engines), limits);
    let _ = std::fs::remove_file(&socket);
    end
}

fn main() {
    if let Err(e) = run() {
        eprintln!("speak: {e}");
        std::process::exit(1);
    }
    std::process::exit(0);
}
