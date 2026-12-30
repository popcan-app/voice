use whatlang::{Detector, Lang};

const NAMES: &[(&str, Lang)] = &[
    ("af", Lang::Afr),
    ("ar", Lang::Ara),
    ("bg", Lang::Bul),
    ("bn", Lang::Ben),
    ("ca", Lang::Cat),
    ("cs", Lang::Ces),
    ("cy", Lang::Cym),
    ("da", Lang::Dan),
    ("de", Lang::Deu),
    ("el", Lang::Ell),
    ("en", Lang::Eng),
    ("es", Lang::Spa),
    ("et", Lang::Est),
    ("fa", Lang::Pes),
    ("fi", Lang::Fin),
    ("fr", Lang::Fra),
    ("gu", Lang::Guj),
    ("he", Lang::Heb),
    ("hi", Lang::Hin),
    ("hr", Lang::Hrv),
    ("hu", Lang::Hun),
    ("hy", Lang::Hye),
    ("id", Lang::Ind),
    ("it", Lang::Ita),
    ("ja", Lang::Jpn),
    ("ka", Lang::Kat),
    ("kn", Lang::Kan),
    ("ko", Lang::Kor),
    ("lt", Lang::Lit),
    ("lv", Lang::Lav),
    ("ml", Lang::Mal),
    ("mr", Lang::Mar),
    ("ne", Lang::Nep),
    ("nl", Lang::Nld),
    ("no", Lang::Nob),
    ("or", Lang::Ori),
    ("pa", Lang::Pan),
    ("pl", Lang::Pol),
    ("pt", Lang::Por),
    ("ro", Lang::Ron),
    ("ru", Lang::Rus),
    ("si", Lang::Sin),
    ("sk", Lang::Slk),
    ("sl", Lang::Slv),
    ("sv", Lang::Swe),
    ("ta", Lang::Tam),
    ("te", Lang::Tel),
    ("th", Lang::Tha),
    ("tl", Lang::Tgl),
    ("tr", Lang::Tur),
    ("uk", Lang::Ukr),
    ("ur", Lang::Urd),
    ("vi", Lang::Vie),
    ("zh", Lang::Cmn),
];

const SCRIPTS: &[(u32, u32, &[&str])] = &[
    (0x0370, 0x03ff, &["el"]),
    (0x0400, 0x052f, &["ru", "uk", "bg", "kk", "tt"]),
    (0x0530, 0x058f, &["hy"]),
    (0x0590, 0x05ff, &["he"]),
    (0x0600, 0x06ff, &["ar", "fa", "ur"]),
    (0x0900, 0x097f, &["hi", "mr", "ne"]),
    (0x0980, 0x09ff, &["bn", "as"]),
    (0x0a00, 0x0a7f, &["pa"]),
    (0x0a80, 0x0aff, &["gu"]),
    (0x0b00, 0x0b7f, &["or"]),
    (0x0b80, 0x0bff, &["ta"]),
    (0x0c00, 0x0c7f, &["te"]),
    (0x0c80, 0x0cff, &["kn"]),
    (0x0d00, 0x0d7f, &["ml"]),
    (0x0d80, 0x0dff, &["si"]),
    (0x0e00, 0x0e7f, &["th"]),
    (0x10a0, 0x10ff, &["ka"]),
    (0x3040, 0x30ff, &["ja"]),
    (0x3400, 0x9fff, &["zh", "ja"]),
    (0xac00, 0xd7af, &["ko"]),
];

const LETTERS: &[(&str, &str)] = &[
    ("ӘәҚқҢңҒғҮүҰұҺһӨө", "kk"),
    ("ӘәҖҗҢңҮүҺһӨө", "tt"),
    ("ЄєІіЇїҐґ", "uk"),
    ("ЫыЭэЁё", "ru"),
    ("ৰৱ", "as"),
    ("ٹڈڑںےہھ", "ur"),
    ("پچژگکی", "fa"),
];

pub fn find(text: &str, installed: &[String], prefer: &[String]) -> Option<String> {
    let has = |l: &str| installed.iter().any(|i| i == l);
    let mut counts = vec![0usize; SCRIPTS.len()];
    let mut latin = 0;
    for c in text.chars().filter(|c| c.is_alphabetic()) {
        match SCRIPTS.iter().position(|(a, b, _)| (*a..=*b).contains(&(c as u32))) {
            Some(i) => counts[i] += if (0x3040..=0x30ff).contains(&(c as u32)) { 20 } else { 2 },
            None => latin += 1,
        }
    }
    let (top, most) = counts.iter().enumerate().max_by_key(|(_, n)| **n)?;
    if *most > 0 && *most >= latin {
        let family = SCRIPTS[top].2;
        let able: Vec<&str> = family.iter().copied().filter(|l| has(l)).collect();
        for (letters, l) in LETTERS {
            if family.contains(l) && text.chars().any(|c| letters.contains(c)) {
                if able.contains(l) {
                    return Some((*l).into());
                }
                if *l != "tt" && *l != "kk" {
                    break;
                }
            }
        }
        return choose(text, &able, prefer);
    }
    if latin == 0 {
        return prefer.iter().find(|l| has(l)).cloned();
    }
    let able: Vec<&str> =
        installed.iter().map(String::as_str).filter(|l| !SCRIPTS.iter().any(|(_, _, f)| f.contains(l))).collect();
    if able.contains(&"is") && text.chars().any(|c| "ÞþÐð".contains(c)) {
        return Some("is".into());
    }
    choose(text, &able, prefer)
}

fn choose(text: &str, able: &[&str], prefer: &[String]) -> Option<String> {
    if able.len() < 2 {
        return able.first().map(|l| (*l).into());
    }
    let known: Vec<Lang> = NAMES.iter().filter(|(l, _)| able.contains(l)).map(|(_, w)| *w).collect();
    let guess = Detector::with_allowlist(known).detect(text);
    let named = guess.as_ref().and_then(|g| NAMES.iter().find(|(_, w)| *w == g.lang()).map(|(l, _)| *l));
    let liked = prefer.iter().find(|l| able.contains(&l.as_str()));
    let unknown = liked.is_some_and(|l| !NAMES.iter().any(|(n, _)| n == l));
    match (guess, named, liked) {
        (Some(g), Some(l), _) if g.is_reliable() && (l == "en" || !unknown) => Some(l.into()),
        (_, _, Some(l)) => Some(l.clone()),
        (_, _, None) if !prefer.is_empty() && able.contains(&"en") => Some("en".into()),
        (_, Some(l), None) => Some(l.into()),
        _ => Some(able[0].into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str, installed: &[&str], prefer: &[&str]) -> Option<String> {
        let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        find(text, &own(installed), &own(prefer))
    }

    #[test]
    fn script_decides_first() {
        let all = ["en", "ru", "uk", "ja", "zh", "ko", "ar", "ur", "kk"];
        for (text, l) in [
            ("Откройте Settings и нажмите Wi-Fi", "ru"),
            ("Доброго ранку, як її справи?", "uk"),
            ("今日は天気がいいです", "ja"),
            ("今天天气很好", "zh"),
            ("안녕하세요", "ko"),
            ("آج موسم بہت اچھا ہے", "ur"),
            ("Қайырлы таң", "kk"),
        ] {
            assert_eq!(at(text, &all, &["en"]).as_deref(), Some(l), "{text}");
        }
    }

    #[test]
    fn unsure_text_takes_the_preferred_language() {
        assert_eq!(at("OK", &["de", "en", "fr"], &["fr"]).as_deref(), Some("fr"));
        assert_eq!(at("OK", &["hu", "en", "uk"], &["uk"]).as_deref(), Some("en"));
        assert_eq!(at("12:30", &["de", "en"], &["de"]).as_deref(), Some("de"));
        let basque = "Kaixo! Zure ahots berria naiz. Egun ona izan!";
        assert_eq!(at(basque, &["en", "es", "eu"], &["eu"]).as_deref(), Some("eu"));
        assert_eq!(at("The weather is lovely this morning.", &["en", "es", "eu"], &["eu"]).as_deref(), Some("en"));
    }

    #[test]
    fn a_script_without_a_voice_gives_nothing() {
        assert_eq!(at("สวัสดีครับ", &["en", "ru"], &["en"]), None);
    }
}
