use crate::Result;
use regex_lite::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use unicode_normalization::UnicodeNormalization;

const LONGEST_PHRASE: usize = 8;
const INITIALS: &[&str] = &[
    "zh", "ch", "sh", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "j", "q", "x", "r", "z", "c", "s", "y",
    "w",
];

pub struct Pinyin {
    table: HashMap<Vec<char>, Vec<String>>,
}

impl Pinyin {
    pub fn read(table: &str) -> Self {
        let lines = table.lines().filter_map(|l| l.split_once('\t'));
        let table = lines.map(|(w, p)| (w.chars().collect(), p.split(' ').map(String::from).collect())).collect();
        Self { table }
    }

    pub fn sounds(&self, sentence: &str) -> Vec<String> {
        let text: Vec<char> = chinese_numbers(sentence).chars().collect();
        let (mut out, mut i) = (Vec::new(), 0);
        while i < text.len() {
            let found = (1..=LONGEST_PHRASE.min(text.len() - i))
                .rev()
                .find_map(|n| self.table.get(&text[i..i + n]).map(|p| (n, p)));
            let Some((n, syllables)) = found else {
                if text[i].is_ascii_alphabetic() || "。？！.?!—…、，,：:；;".contains(text[i]) {
                    out.push(text[i].to_ascii_lowercase().to_string());
                }
                i += 1;
                continue;
            };
            let mut before = i.checked_sub(1).map(|p| text[p]);
            for (k, s) in syllables.iter().enumerate() {
                let next = syllables
                    .get(k + 1)
                    .or_else(|| text.get(i + n..i + n + 1).and_then(|c| self.table.get(c)).and_then(|p| p.first()));
                let tone = turned(text[i + k], before, s, next.and_then(|s| s.chars().last()));
                before = Some(text[i + k]);
                let base = &s[..s.len() - 1];
                let initial = INITIALS.iter().find(|x| base.starts_with(**x)).copied().unwrap_or("");
                out.push(if initial.is_empty() { "Ø".into() } else { initial.into() });
                out.push(base[initial.len()..].to_string());
                out.push(tone.to_string());
            }
            i += n;
        }
        out
    }
}

fn turned(c: char, before: Option<char>, syllable: &str, next: Option<char>) -> char {
    let own = syllable.chars().last().unwrap_or('5');
    match (c, next) {
        ('不', Some('4')) => '2',
        ('一', _) if before.is_some_and(|b| "第十百千万零〇一二三四五六七八九点".contains(b)) => own,
        ('一', Some('4')) => '2',
        ('一', Some('1'..='3')) => '4',
        _ => own,
    }
}

fn chinese_number(digits: &str) -> String {
    const D: [char; 10] = ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'];
    let values: Vec<usize> = digits.bytes().map(|b| (b - b'0') as usize).collect();
    if values.len() > 12 || (values.len() > 1 && values[0] == 0) {
        return values.iter().map(|v| D[*v]).collect();
    }
    let mut out = String::new();
    let (mut zero, mut group) = (false, false);
    for (i, v) in values.iter().enumerate() {
        let left = values.len() - 1 - i;
        if *v == 0 {
            zero = true;
        } else {
            if zero && !out.is_empty() {
                out.push('零');
            }
            zero = false;
            group = true;
            if !(*v == 1 && left % 4 == 1 && out.is_empty()) {
                out.push(D[*v]);
            }
            out.push_str(["", "十", "百", "千"][left % 4]);
        }
        if left.is_multiple_of(4) {
            if group {
                out.push_str(["", "万", "亿"][left / 4]);
            }
            group = false;
        }
    }
    if out.is_empty() {
        "零".into()
    } else {
        out
    }
}

pub fn chinese_numbers(text: &str) -> String {
    let rule = |r: &str| Regex::new(r).expect("rule");
    let plain = |d: &str| d.chars().map(|c| chinese_number(&c.to_string())).collect::<String>();
    let amount = |n: &str| match n.split_once('.') {
        Some((a, b)) => format!("{}点{}", chinese_number(a), plain(b)),
        None => chinese_number(n),
    };
    let mut t = rule(r"(\d),(\d{3})").replace_all(text, "$1$2").into_owned();
    t = rule(r"(\d{4})年").replace_all(&t, |c: &regex_lite::Captures| format!("{}年", plain(&c[1]))).into_owned();
    t = rule(r"(\d{1,2}):(\d{2})")
        .replace_all(&t, |c: &regex_lite::Captures| match &c[2] {
            "00" => format!("{}点", chinese_number(&c[1])),
            m => format!("{}点{}分", chinese_number(c[1].trim_start_matches('0')), chinese_number(m)),
        })
        .into_owned();
    t = rule(r"[-−](\d+(?:\.\d+)?) ?(?:°C|℃)").replace_all(&t, "零下$1度").into_owned();
    t = rule(r"(\d) ?(?:°C|℃)").replace_all(&t, "${1}度").into_owned();
    t = rule(r"(\d+(?:\.\d+)?) ?[%％]")
        .replace_all(&t, |c: &regex_lite::Captures| format!("百分之{}", amount(&c[1])))
        .into_owned();
    rule(r"\d+(?:\.\d+)?").replace_all(&t, |c: &regex_lite::Captures| amount(&c[0])).into_owned()
}

#[derive(Deserialize)]
struct Table {
    graphemes: HashMap<String, String>,
    #[serde(default)]
    rules: Vec<Context>,
}

#[derive(Deserialize)]
struct Context {
    grapheme: String,
    left: Option<String>,
    right: Option<String>,
    ipa: String,
}

struct Rule {
    grapheme: String,
    left: Option<Regex>,
    right: Option<Regex>,
    ipa: String,
}

pub struct Rules {
    graphemes: HashMap<String, String>,
    rules: Vec<Rule>,
    longest: usize,
}

fn apart(s: &str) -> String {
    s.nfd().filter(|c| !"\u{361}\u{35c} ".contains(*c)).collect()
}

impl Rules {
    pub fn read(table: &str) -> Result<Self> {
        let table: Table = serde_json::from_str(table).map_err(|e| format!("table of sounds: {e}"))?;
        let regex = |r: String| Regex::new(&r).map_err(|e| format!("table of sounds: {e}"));
        let mut rules = Vec::new();
        for r in table.rules {
            rules.push(Rule {
                grapheme: apart(&r.grapheme),
                left: r.left.map(|x| regex(format!("(?:{})$", apart(&x)))).transpose()?,
                right: r.right.map(|x| regex(format!("^(?:{})", apart(&x)))).transpose()?,
                ipa: apart(&r.ipa),
            });
        }
        let graphemes: HashMap<_, _> = table.graphemes.iter().map(|(g, i)| (apart(g), apart(i))).collect();
        let longest = graphemes.keys().map(|g| g.chars().count()).max().unwrap_or(1);
        Ok(Self { graphemes, rules, longest })
    }

    pub fn sounds(&self, sentence: &str) -> String {
        let mut out: Vec<String> = Vec::new();
        for token in sentence.split(|c: char| c.is_whitespace() || "-–—‑".contains(c)) {
            let marks: String = token.chars().filter(|c| ".,!?:;".contains(*c)).collect();
            let token = token.to_lowercase().replace(['’', 'ʼ', '‘'], "'");
            let word: Vec<char> = token
                .nfd()
                .filter(|c| c.is_alphabetic() || *c == '\'' || unicode_normalization::char::is_combining_mark(*c))
                .collect();
            let ipa = self.word(&word);
            match out.last_mut() {
                Some(last) if ipa.is_empty() => last.push_str(&marks),
                _ if ipa.is_empty() => {}
                _ => out.push(ipa + &marks),
            }
        }
        out.join(" ")
    }

    fn word(&self, word: &[char]) -> String {
        let (mut out, mut i) = (String::new(), 0);
        while i < word.len() {
            let found = (1..=self.longest.min(word.len() - i)).rev().find_map(|n| {
                let g: String = word[i..i + n].iter().collect();
                let left: String = word[..i].iter().collect();
                let right: String = word[i + n..].iter().collect();
                let fits = |r: &&Rule| {
                    r.grapheme == g
                        && r.left.as_ref().is_none_or(|x| x.is_match(&left))
                        && r.right.as_ref().is_none_or(|x| x.is_match(&right))
                };
                self.rules.iter().find(fits).map(|r| &r.ipa).or_else(|| self.graphemes.get(&g)).map(|ipa| (n, ipa))
            });
            match found {
                Some((n, ipa)) => {
                    out.push_str(ipa);
                    i += n;
                }
                None => i += 1,
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_chinese_with_phrases_and_tones() {
        let p = Pinyin::read(include_str!("../sounds/zh.pinyin"));
        let say = |s: &str| {
            let v = p.sounds(s);
            let mut out = String::new();
            for x in v {
                out.push_str(x.trim_start_matches('Ø'));
                if x.chars().all(|c| !c.is_alphabetic()) {
                    out.push(' ');
                }
            }
            out.trim_end().to_string()
        };
        assert_eq!(say("你好。"), "ni3 hao3 。");
        assert_eq!(say("银行很长"), "yin2 hang2 hen3 chang2");
        assert_eq!(say("不是"), "bu2 shi4");
        assert_eq!(say("女儿"), "nv3 er2");
    }

    #[test]
    fn spells_chinese_numbers() {
        for (n, w) in [
            ("0", "零"),
            ("10", "十"),
            ("105", "一百零五"),
            ("1250", "一千二百五十"),
            ("20000", "二万"),
            ("10010", "一万零一十"),
            ("100000000", "一亿"),
            ("4,071", "四千零七十一"),
            ("2026年", "二零二六年"),
            ("14:30", "十四点三十分"),
            ("15%", "百分之十五"),
            ("-5°C", "零下五度"),
            ("3.5", "三点五"),
        ] {
            assert_eq!(chinese_numbers(n), w, "{n}");
        }
    }

    #[test]
    fn follows_the_table_of_rules() {
        let r = Rules::read(include_str!("../sounds/xh.json")).unwrap();
        assert_eq!(r.sounds("Molo, unjani?"), "mɔlɔ, undʒani?");
        assert_eq!(r.sounds("ngcono 5"), "ŋɡǀɔnɔ");
        let s = Rules::read(include_str!("../sounds/st.json")).unwrap();
        assert_eq!(s.sounds("ho nka"), "hʊ ŋka");
    }
}
