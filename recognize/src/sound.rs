pub const RATE: u32 = 16_000;
const HALF: usize = 24;

pub enum Input {
    Whole,
    Double(Box<Doubler>),
}

impl Input {
    pub fn new(rate: u32) -> Option<Input> {
        match rate {
            16_000 => Some(Input::Whole),
            8_000 => Some(Input::Double(Box::new(Doubler::new()))),
            _ => None,
        }
    }

    pub fn push(&mut self, pcm: &[u8]) -> Vec<f32> {
        let x = pcm.chunks_exact(2).map(|b| f32::from(i16::from_le_bytes([b[0], b[1]])) / 32768.0);
        match self {
            Input::Whole => x.collect(),
            Input::Double(d) => d.push(x),
        }
    }
}

pub struct Doubler {
    taps: [f32; 2 * HALF],
    past: Vec<f32>,
}

impl Doubler {
    fn new() -> Doubler {
        let mut taps = [0.0; 2 * HALF];
        let mut sum = 0.0;
        for (i, t) in taps.iter_mut().enumerate() {
            let x = i as f64 - HALF as f64 + 0.5;
            let p = std::f64::consts::PI * x;
            let window = 0.5 + 0.5 * (p / HALF as f64).cos();
            *t = (p.sin() / p * window) as f32;
            sum += *t;
        }
        taps.iter_mut().for_each(|t| *t /= sum);
        Doubler { taps, past: vec![0.0; 2 * HALF - 1] }
    }

    fn push(&mut self, x: impl Iterator<Item = f32>) -> Vec<f32> {
        self.past.extend(x);
        let n = self.past.len() + 1 - 2 * HALF;
        let mut out = Vec::with_capacity(2 * n);
        for w in self.past.windows(2 * HALF) {
            out.push(w[HALF - 1]);
            out.push(w.iter().zip(&self.taps).map(|(a, b)| a * b).sum());
        }
        self.past.drain(..n);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f64, rate: f64, n: usize) -> Vec<u8> {
        (0..n).flat_map(|i| ((((i as f64) * hz / rate * std::f64::consts::TAU).sin() * 16000.0) as i16).to_le_bytes()).collect()
    }

    #[test]
    fn telephone_sound_is_doubled_without_an_image() {
        for hz in [300.0, 1000.0, 3400.0] {
            let mut i = Input::new(8000).unwrap();
            let y: Vec<f32> = tone(hz, 8000.0, 8000).chunks(334).flat_map(|c| i.push(c)).collect();
            assert_eq!(y.len(), 16000);
            let delay = 2.0 * HALF as f64;
            let off = y.iter().enumerate().skip(200).map(|(k, v)| {
                let want = ((k as f64 - delay) * hz / 16000.0 * std::f64::consts::TAU).sin() * 16000.0 / 32768.0;
                (f64::from(*v) - want).abs()
            });
            let worst = off.fold(0.0, f64::max);
            assert!(worst < 0.02, "{hz} Hz: off by {worst}");
        }
    }

    #[test]
    fn other_rates_are_refused() {
        assert!(Input::new(44_100).is_none() && Input::new(0).is_none());
    }
}
