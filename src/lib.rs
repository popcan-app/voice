pub mod language;
pub mod numbers;
pub mod protocol;
pub mod server;
pub mod sounds;
pub mod split;
pub mod vits;
pub mod voices;
pub mod words;

#[cfg(feature = "espeak")]
pub mod espeak;
pub mod supertonic;

pub type Result<T> = std::result::Result<T, String>;

pub trait Engine: Send {
    fn rate(&self) -> u32;
    fn turn_to(&mut self, _: &voices::Voice) -> bool {
        false
    }
    fn say(&mut self, sentence: &str, speed: f32, out: &mut dyn FnMut(&[f32]) -> bool) -> Result<()>;
}

pub trait Loader: Send + Sync {
    fn load(&self, voice: &voices::Voice) -> Result<Box<dyn Engine>>;
}
