use std::io::{self, Read, Write};

use serde::{Deserialize, Serialize};

pub const MAX_AUDIO: usize = 64 * 1024;
pub const MAX_START: usize = 16 * 1024;
pub const MAX_HINTS: usize = 32;
pub const MAX_HINT_CHARS: usize = 64;
pub const MAX_LANGUAGES: usize = 100;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Start {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub among: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<u32>,
    pub partial: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Request {
    Start(Start),
    Audio(Vec<u8>),
    End,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    Busy,
    Input,
    Language,
    Limit,
    Model,
    Timeout,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Reply {
    Ready,
    Language {
        language: String,
        probability: f32,
    },
    Partial {
        text: String,
    },
    Pause {
        at: f32,
        ended: f32,
    },
    Phrase {
        text: String,
        start: f32,
        end: f32,
    },
    Done {
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        language: Option<String>,
        seconds: f32,
        spent: f32,
    },
    Error {
        code: Code,
        message: String,
    },
}

#[derive(Debug)]
pub enum Fault {
    Closed,
    Timeout,
    Bad(&'static str),
    Io(io::Error),
}

impl From<io::Error> for Fault {
    fn from(e: io::Error) -> Fault {
        match e.kind() {
            io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe => Fault::Closed,
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => Fault::Timeout,
            _ => Fault::Io(e),
        }
    }
}

fn frame(w: &mut impl Write, kind: u8, body: &[u8]) -> io::Result<()> {
    let mut b = Vec::with_capacity(5 + body.len());
    b.push(kind);
    b.extend_from_slice(&(body.len() as u32).to_le_bytes());
    b.extend_from_slice(body);
    w.write_all(&b)
}

fn header(r: &mut impl Read) -> Result<(u8, usize), Fault> {
    let mut h = [0u8; 5];
    r.read_exact(&mut h)?;
    Ok((h[0], u32::from_le_bytes([h[1], h[2], h[3], h[4]]) as usize))
}

fn body(r: &mut impl Read, n: usize, max: usize) -> Result<Vec<u8>, Fault> {
    if n > max {
        return Err(Fault::Bad("the message is too long"));
    }
    let mut b = vec![0; n];
    r.read_exact(&mut b)?;
    Ok(b)
}

pub fn read_request(r: &mut impl Read) -> Result<Request, Fault> {
    let (kind, n) = header(r)?;
    match kind {
        b'S' => {
            let b = body(r, n, MAX_START)?;
            if b.first() != Some(&b'{') {
                return Err(Fault::Bad("start is not a JSON object"));
            }
            let s: Start = serde_json::from_slice(&b).map_err(|_| Fault::Bad("start is not the expected JSON"))?;
            if s.hints.len() > MAX_HINTS || s.hints.iter().any(|h| h.chars().count() > MAX_HINT_CHARS) {
                return Err(Fault::Bad("too many hints, or one too long"));
            }
            if s.among.len() > MAX_LANGUAGES {
                return Err(Fault::Bad("too many languages"));
            }
            Ok(Request::Start(s))
        }
        b'A' => {
            let b = body(r, n, MAX_AUDIO)?;
            if b.len() % 2 != 0 {
                return Err(Fault::Bad("sound is not whole 16-bit samples"));
            }
            Ok(Request::Audio(b))
        }
        b'E' if n == 0 => Ok(Request::End),
        b'C' if n == 0 => Ok(Request::Cancel),
        _ => Err(Fault::Bad("unknown message")),
    }
}

pub fn write_request(w: &mut impl Write, r: &Request) -> io::Result<()> {
    match r {
        Request::Start(s) => frame(w, b'S', &serde_json::to_vec(s)?),
        Request::Audio(b) => frame(w, b'A', b),
        Request::End => frame(w, b'E', &[]),
        Request::Cancel => frame(w, b'C', &[]),
    }
}

pub fn write_reply(w: &mut impl Write, r: &Reply) -> io::Result<()> {
    frame(w, b'J', &serde_json::to_vec(r)?)
}

pub fn read_reply(r: &mut impl Read) -> Result<Reply, Fault> {
    let (kind, n) = header(r)?;
    if kind != b'J' {
        return Err(Fault::Bad("unknown message"));
    }
    serde_json::from_slice(&body(r, n, 4 << 20)?).map_err(|_| Fault::Bad("the answer is not the expected JSON"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_survive_the_way() {
        let all = [
            Request::Start(Start { among: vec!["en".into(), "ru".into()], rate: Some(8000), partial: true, ..Start::default() }),
            Request::Audio(vec![1, 2, 3, 4]),
            Request::End,
            Request::Cancel,
        ];
        let mut b = Vec::new();
        all.iter().for_each(|r| write_request(&mut b, r).unwrap());
        let mut r = &b[..];
        for want in &all {
            assert_eq!(&read_request(&mut r).unwrap(), want);
        }
        assert!(matches!(read_request(&mut r), Err(Fault::Closed)));
    }

    #[test]
    fn hostile_frames_are_refused_before_they_are_read() {
        let huge = [b'A', 0xff, 0xff, 0xff, 0xff];
        assert!(matches!(read_request(&mut &huge[..]), Err(Fault::Bad(_))));
        for b in [&b"A\x01\0\0\0x"[..], b"S\x02\0\0\0[]", b"S\x0c\0\0\0{\"other\": 1}", b"Z\0\0\0\0", b"E\x01\0\0\0x"] {
            assert!(matches!(read_request(&mut &b[..]), Err(Fault::Bad(_))), "{b:?}");
        }
        assert!(matches!(read_request(&mut &b"A\x04\0\0\0x"[..]), Err(Fault::Closed)));
    }
}
