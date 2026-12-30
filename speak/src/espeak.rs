use crate::Result;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::Path;
use std::sync::OnceLock;

const SYNCHRONOUS: c_int = 2;
const UTF8: c_int = 1;
const IPA: c_int = 2;
const DONT_EXIT: c_int = 0x8000;
const SENTENCE: c_int = 0x80000;

extern "C" {
    fn espeak_Initialize(output: c_int, buffer: c_int, path: *const c_char, options: c_int) -> c_int;
    fn espeak_SetVoiceByName(name: *const c_char) -> c_int;
    fn espeak_TextToPhonemesWithTerminator(
        text: *mut *const c_void,
        encoding: c_int,
        mode: c_int,
        terminator: *mut c_int,
    ) -> *const c_char;
}

fn text(s: &str) -> Result<CString> {
    CString::new(s).map_err(|_| "the text holds a zero byte".into())
}

pub fn start(data: &Path) -> Result<()> {
    static STARTED: OnceLock<bool> = OnceLock::new();
    let path = text(data.to_str().unwrap_or_default())?;
    let ok = STARTED.get_or_init(|| unsafe { espeak_Initialize(SYNCHRONOUS, 0, path.as_ptr(), DONT_EXIT) } > 0);
    if *ok {
        Ok(())
    } else {
        Err("espeak-ng does not start".into())
    }
}

pub fn sounds(sentence: &str, voice: &str) -> Result<String> {
    let (sentence, voice) = (text(sentence)?, text(voice)?);
    if unsafe { espeak_SetVoiceByName(voice.as_ptr()) } != 0 {
        return Err("espeak-ng does not know this language".into());
    }
    let mut rest = sentence.as_ptr() as *const c_void;
    let mut out = String::new();
    while !rest.is_null() {
        let mut end = 0;
        let part = unsafe { espeak_TextToPhonemesWithTerminator(&mut rest, UTF8, IPA, &mut end) };
        if !part.is_null() {
            out.push_str(&unsafe { CStr::from_ptr(part) }.to_string_lossy());
        }
        out.push_str(match end & 0xfffff {
            0x80028 => ".",
            0x82028 => "?",
            0x8302d => "!",
            0x41014 => ", ",
            0x4001e => ": ",
            0x4101e => "; ",
            e if e & SENTENCE == 0 => " ",
            _ => "",
        });
    }
    Ok(out)
}
