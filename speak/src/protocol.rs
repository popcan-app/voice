use crate::{fail, Fail, Result};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::time::{Duration, Instant};

pub const LONGEST_REQUEST: u64 = 64 * 1024;
pub const LONGEST_TEXT: usize = 8000;
const LONGEST_WAIT: Duration = Duration::from_secs(10);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    #[serde(default)]
    pub list: bool,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub voice: String,
    #[serde(default)]
    pub language: String,
    #[serde(default)]
    pub prefer: Vec<String>,
    #[serde(default = "one")]
    pub speed: f32,
}

fn one() -> f32 {
    1.0
}

#[derive(Debug, Serialize, Deserialize, Default, PartialEq)]
pub struct Head {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<u32>,
}

impl From<Fail> for Head {
    fn from(f: Fail) -> Self {
        Self { error: Some(f.code.into()), message: Some(f.message), ..Self::default() }
    }
}

pub fn read_request(from: &mut dyn Read) -> Result<Request> {
    read_within(from, LONGEST_WAIT)
}

fn late() -> Fail {
    fail("timeout", "the request did not arrive in time")
}

fn read_within(from: &mut dyn Read, longest: Duration) -> Result<Request> {
    let mut line = Vec::new();
    let mut buf = [0u8; 4096];
    let start = Instant::now();
    loop {
        if start.elapsed() > longest {
            return Err(late());
        }
        let n = from.read(&mut buf).map_err(|_| late())?;
        if n == 0 {
            return Err(fail("request", "the request has no end"));
        }
        if let Some(at) = buf[..n].iter().position(|b| *b == b'\n') {
            line.extend_from_slice(&buf[..at]);
            break;
        }
        line.extend_from_slice(&buf[..n]);
        if line.len() as u64 > LONGEST_REQUEST {
            return Err(fail("request", "the request is too long"));
        }
    }
    let unclear = || fail("request", "the request is not understood");
    if line.first() != Some(&b'{') {
        return Err(unclear());
    }
    let mut r: Request = serde_json::from_slice(&line).map_err(|_| unclear())?;
    r.text = r.text.replace('\0', " ");
    if r.text.chars().count() > LONGEST_TEXT {
        return Err(fail("length", "the text is too long"));
    }
    if !(0.5..=2.0).contains(&r.speed) {
        return Err(fail("request", "the speed must be from 0.5 to 2"));
    }
    if !r.list && r.text.trim().is_empty() {
        return Err(fail("empty", "there is no text"));
    }
    Ok(r)
}

pub fn write_head(to: &mut dyn Write, head: &impl Serialize) -> std::io::Result<()> {
    let mut line = serde_json::to_vec(head)?;
    line.push(b'\n');
    to.write_all(&line)
}

pub fn write_sound(to: &mut dyn Write, samples: &[f32]) -> std::io::Result<()> {
    if samples.is_empty() {
        return Ok(());
    }
    let mut out = Vec::with_capacity(4 + samples.len() * 2);
    out.extend_from_slice(&((samples.len() * 2) as u32).to_le_bytes());
    for s in samples {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    to.write_all(&out)
}

pub fn write_end(to: &mut dyn Write, error: Option<Fail>) -> std::io::Result<()> {
    to.write_all(&0u32.to_le_bytes())?;
    write_head(to, &error.map(Head::from).unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(s: &str) -> Result<Request> {
        read_request(&mut s.as_bytes())
    }

    #[test]
    fn accepts_and_refuses() {
        assert_eq!(read("{\"text\":\"hi\",\"voice\":\"a\"}\nrest").unwrap().text, "hi");
        assert!(read("{\"list\":true}\n").unwrap().list);
        assert_eq!(read("{\"text\":\"a\\u0000b\"}\n").unwrap().text, "a b");
        for bad in [
            "{\"text\":\"hi\"}",
            "x\n",
            "[true]\n",
            "{\"text\":\" \"}\n",
            "{\"text\":\"a\",\"speed\":9}\n",
            "{\"text\":\"a\",\"x\":1}\n",
        ] {
            assert!(read(bad).is_err(), "{bad}");
        }
        assert!(read(&format!("{{\"text\":\"{}\"}}\n", "a".repeat(LONGEST_TEXT + 1))).is_err());
        assert!(read(&"a".repeat(LONGEST_REQUEST as usize + 5000)).is_err());
    }

    #[test]
    fn a_request_that_trickles_in_is_cut_off() {
        struct Slow;
        impl Read for Slow {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                std::thread::sleep(Duration::from_millis(20));
                buf[0] = b'a';
                Ok(1)
            }
        }
        let start = Instant::now();
        assert!(read_within(&mut Slow, Duration::from_millis(100)).is_err());
        assert!(start.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn sound_is_clamped_and_framed() {
        let mut b = Vec::new();
        write_sound(&mut b, &[0.0, 2.0, -2.0]).unwrap();
        assert_eq!(b, [6, 0, 0, 0, 0, 0, 255, 127, 1, 128]);
    }
}
