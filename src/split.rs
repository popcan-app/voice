const LONGEST: usize = 300;
const ENDS: &str = ".!?…。！？।॥؟۔։";
const CLOSERS: &str = "\"'”’»)]）」』";
const SHORT: &[&str] = &[
    "mr", "mrs", "ms", "dr", "prof", "st", "vs", "etc", "e.g", "i.e", "no", "approx", "inc", "ltd", "bzw", "z.b",
    "d.h", "usw", "ca", "nr", "str", "т.е", "т.д", "т.п", "т.к", "и.о", "г", "гг", "ул", "д", "кв", "стр", "рис",
    "руб", "коп", "тыс", "млн", "млрд", "см", "им", "вул", "буд", "грн", "np", "tzn", "itd", "ul", "sr", "sra", "ud",
    "pág", "mme", "mlle", "m", "p.ex", "t.y", "pvz", "kt", "tj", "napr", "např", "atd", "tzv",
];

fn cjk(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30ff | 0x3400..=0x9fff | 0xff00..=0xff60)
}

fn is_short(word: &str) -> bool {
    let w = word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    if w.chars().count() == 1 && word.chars().next().is_some_and(char::is_uppercase) {
        return true;
    }
    SHORT.contains(&w.as_str())
}

pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let chars: Vec<char> = line.chars().collect();
        let (mut start, mut i) = (0, 0);
        while i < chars.len() {
            if !ENDS.contains(chars[i]) {
                i += 1;
                continue;
            }
            let dot = i;
            while i < chars.len() && (ENDS.contains(chars[i]) || CLOSERS.contains(chars[i])) {
                i += 1;
            }
            let wide = "。！？".contains(chars[dot]);
            if !wide && i < chars.len() && !chars[i].is_whitespace() {
                continue;
            }
            if chars[dot] == '.' && i == dot + 1 && i < chars.len() {
                let from = chars[start..dot].iter().rposition(|c| c.is_whitespace()).map_or(start, |p| start + p + 1);
                let word: String = chars[from..dot].iter().collect();
                let ordinal = word.len() <= 2 && word.chars().all(|c| c.is_ascii_digit());
                if is_short(&word) || ordinal {
                    continue;
                }
            }
            push(&mut out, &chars[start..i]);
            start = i;
        }
        push(&mut out, &chars[start..]);
    }
    out
}

fn push(out: &mut Vec<String>, chars: &[char]) {
    let mut rest = chars;
    while rest.len() > LONGEST {
        let head = &rest[..LONGEST];
        let at = head
            .iter()
            .rposition(|c| ",;:，、；،؛".contains(*c))
            .filter(|p| *p > LONGEST / 4)
            .or_else(|| head.iter().rposition(|c| c.is_whitespace()).filter(|p| *p > 0))
            .map_or(LONGEST, |p| p + 1);
        keep(out, &rest[..at]);
        rest = &rest[at..];
    }
    keep(out, rest);
}

fn keep(out: &mut Vec<String>, chars: &[char]) {
    let s: String = chars.iter().collect::<String>().trim().to_string();
    if s.chars().any(|c| c.is_alphanumeric() || cjk(c)) {
        out.push(s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuts_at_sentence_ends() {
        assert_eq!(sentences("One. Two! Three?"), ["One.", "Two!", "Three?"]);
        assert_eq!(sentences("こんにちは。元気ですか？はい"), ["こんにちは。", "元気ですか？", "はい"]);
        assert_eq!(sentences("यह एक है। यह दो है।"), ["यह एक है।", "यह दो है।"]);
        assert_eq!(sentences("مرحبا؟ نعم."), ["مرحبا؟", "نعم."]);
        assert_eq!(sentences("He said \"go.\" Then left."), ["He said \"go.\"", "Then left."]);
    }

    #[test]
    fn keeps_numbers_and_short_forms_whole() {
        assert_eq!(sentences("It is 3.5 km. Good."), ["It is 3.5 km.", "Good."]);
        assert_eq!(sentences("Dr. Smith is here."), ["Dr. Smith is here."]);
        assert_eq!(sentences("Встреча на ул. Ленина, т.е. рядом."), ["Встреча на ул. Ленина, т.е. рядом."]);
        assert_eq!(sentences("Am 3. März kommt er."), ["Am 3. März kommt er."]);
        assert_eq!(sentences("See popcan.app now."), ["See popcan.app now."]);
    }

    #[test]
    fn cuts_long_text_and_drops_empty_parts() {
        let long = "word ".repeat(200);
        let s = sentences(&long);
        assert!(s.len() > 3 && s.iter().all(|x| x.chars().count() <= LONGEST));
        assert_eq!(s.join(" "), long.trim());
        assert_eq!(sentences(&"字".repeat(700)).len(), 3);
        assert!(sentences("... \n\n --- \n").is_empty());
    }
}
