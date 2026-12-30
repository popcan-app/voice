pub fn spell(text: &str, language: &str) -> String {
    let code = if language == "no" { "nb" } else { language };
    if !zyphra_textnorm::supported(code) {
        return crate::words::spell(text, code).unwrap_or_else(|| text.into());
    }
    text.lines().map(|l| zyphra_textnorm::normalize(l, code)).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::spell;

    #[test]
    fn spells_numbers_and_keeps_lines() {
        assert_eq!(spell("It costs $5.32.\nGood.", "en"), "It costs five dollars thirty two cents.\nGood.");
        for (text, l) in [("Код 4071, скидка 15 %.", "ru"), ("Kl. 14:30", "no"), ("15% afsláttur", "is")] {
            let s = spell(text, l);
            assert_eq!(s.chars().any(|c| c.is_ascii_digit()), l == "is", "{s}");
        }
    }
}
