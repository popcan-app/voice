use regex_lite::{Captures, Regex};

struct Words {
    small: &'static str,
    tens: &'static str,
    hundreds: &'static str,
    thousand: [&'static str; 3],
    million: [&'static str; 3],
    signs: [&'static str; 5],
}

fn words(language: &str) -> Option<Words> {
    Some(match language {
        "lt" => Words {
            small: "nulis vienas du trys keturi penki šeši septyni aštuoni devyni dešimt vienuolika dvylika trylika keturiolika penkiolika šešiolika septyniolika aštuoniolika devyniolika",
            tens: "dvidešimt trisdešimt keturiasdešimt penkiasdešimt šešiasdešimt septyniasdešimt aštuoniasdešimt devyniasdešimt",
            hundreds: "šimtas|du šimtai|trys šimtai|keturi šimtai|penki šimtai|šeši šimtai|septyni šimtai|aštuoni šimtai|devyni šimtai",
            thousand: ["tūkstantis", "tūkstančiai", "tūkstančių"],
            million: ["milijonas", "milijonai", "milijonų"],
            signs: ["minus", "kablelis", "procentų", "laipsnių", "eurų"],
        },
        "lv" => Words {
            small: "nulle viens divi trīs četri pieci seši septiņi astoņi deviņi desmit vienpadsmit divpadsmit trīspadsmit četrpadsmit piecpadsmit sešpadsmit septiņpadsmit astoņpadsmit deviņpadsmit",
            tens: "divdesmit trīsdesmit četrdesmit piecdesmit sešdesmit septiņdesmit astoņdesmit deviņdesmit",
            hundreds: "simts|divi simti|trīs simti|četri simti|pieci simti|seši simti|septiņi simti|astoņi simti|deviņi simti",
            thousand: ["tūkstotis", "tūkstoši", "tūkstoši"],
            million: ["miljons", "miljoni", "miljoni"],
            signs: ["mīnus", "komats", "procenti", "grādi", "eiro"],
        },
        "et" => Words {
            small: "null üks kaks kolm neli viis kuus seitse kaheksa üheksa kümme üksteist kaksteist kolmteist neliteist viisteist kuusteist seitseteist kaheksateist üheksateist",
            tens: "kakskümmend kolmkümmend nelikümmend viiskümmend kuuskümmend seitsekümmend kaheksakümmend üheksakümmend",
            hundreds: "sada|kakssada|kolmsada|nelisada|viissada|kuussada|seitsesada|kaheksasada|üheksasada",
            thousand: ["tuhat", "tuhat", "tuhat"],
            million: ["miljon", "miljonit", "miljonit"],
            signs: ["miinus", "koma", "protsenti", "kraadi", "eurot"],
        },
        "hr" => Words {
            small: "nula jedan dva tri četiri pet šest sedam osam devet deset jedanaest dvanaest trinaest četrnaest petnaest šesnaest sedamnaest osamnaest devetnaest",
            tens: "dvadeset trideset četrdeset pedeset šezdeset sedamdeset osamdeset devedeset",
            hundreds: "sto|dvjesto|tristo|četiristo|petsto|šeststo|sedamsto|osamsto|devetsto",
            thousand: ["tisuća", "tisuće", "tisuća"],
            million: ["milijun", "milijuna", "milijuna"],
            signs: ["minus", "zarez", "posto", "stupnjeva", "eura"],
        },
        "sl" => Words {
            small: "nič ena dva tri štiri pet šest sedem osem devet deset enajst dvanajst trinajst štirinajst petnajst šestnajst sedemnajst osemnajst devetnajst",
            tens: "dvajset trideset štirideset petdeset šestdeset sedemdeset osemdeset devetdeset",
            hundreds: "sto|dvesto|tristo|štiristo|petsto|šeststo|sedemsto|osemsto|devetsto",
            thousand: ["tisoč", "tisoč", "tisoč"],
            million: ["milijon", "milijone", "milijonov"],
            signs: ["minus", "vejica", "odstotkov", "stopinj", "evrov"],
        },
        _ => return None,
    })
}

fn form(n: usize, language: &str) -> usize {
    match (n % 10, n % 100, language) {
        (_, 11..=19, _) | (0, ..) => 2,
        (1, ..) => 0,
        (5.., _, "hr" | "sl") => 2,
        _ => 1,
    }
}

fn below_thousand(n: usize, w: &Words, language: &str, feminine: bool) -> String {
    let small = |i: usize| match (language, i) {
        ("hr", 1) if feminine => "jedna",
        ("hr", 2) if feminine => "dvije",
        _ => w.small.split(' ').nth(i).unwrap_or_default(),
    };
    let mut out = Vec::new();
    if n >= 100 {
        out.push(w.hundreds.split('|').nth(n / 100 - 1).unwrap_or_default().to_string());
    }
    let rest = n % 100;
    if rest >= 20 {
        let ten = w.tens.split(' ').nth(rest / 10 - 2).unwrap_or_default();
        match rest % 10 {
            0 => out.push(ten.into()),
            one if language == "sl" => out.push(format!("{}in{ten}", small(one))),
            one => out.push(format!("{ten} {}", small(one))),
        }
    } else if rest > 0 || n == 0 {
        out.push(small(rest).into());
    }
    out.join(" ")
}

fn number(digits: &str, w: &Words, language: &str) -> String {
    let long = digits.len() > 9 || (digits.len() > 1 && digits.starts_with('0'));
    let Some(n) = digits.parse::<usize>().ok().filter(|_| !long) else {
        let each = digits.bytes().map(|b| w.small.split(' ').nth((b - b'0') as usize).unwrap_or_default());
        return each.collect::<Vec<_>>().join(" ");
    };
    let mut out = Vec::new();
    for (part, names, feminine) in [(n / 1_000_000, &w.million, false), (n / 1000 % 1000, &w.thousand, true)] {
        if part > 1 {
            out.push(below_thousand(part, w, language, feminine));
        }
        if part > 0 {
            out.push(names[form(part, language)].into());
        }
    }
    if n % 1000 > 0 || n == 0 {
        out.push(below_thousand(n % 1000, w, language, false));
    }
    out.join(" ")
}

pub fn spell(text: &str, language: &str) -> Option<String> {
    let w = words(language)?;
    let rule = |r: &str| Regex::new(r).expect("rule");
    let [minus, comma, percent, degrees, euro] = w.signs;
    let mut t = rule(r"(\d)[ \u{a0}\u{202f}](\d{3})\b").replace_all(text, "$1$2").into_owned();
    if matches!(language, "hr" | "sl") {
        t = rule(r"\b(\d{1,3})\.(\d{3})\b").replace_all(&t, "$1$2").into_owned();
    }
    t = rule(r"(^|[\s(])[-−](\d)").replace_all(&t, format!("${{1}}{minus} $2")).into_owned();
    t = rule(r"(\d),(\d)").replace_all(&t, format!("$1 {comma} $2")).into_owned();
    t = rule(r"(\d)[-./:](\d)").replace_all(&t, "$1 $2").into_owned();
    t = rule(r"(\d)[-./:](\d)").replace_all(&t, "$1 $2").into_owned();
    for (sign, word) in [(r"%", percent), (r"°C?", degrees), (r"€", euro)] {
        t = rule(&format!(r"(\d) ?{sign}")).replace_all(&t, format!("$1 {word}")).into_owned();
    }
    Some(rule(r"\d+").replace_all(&t, |c: &Captures| number(&c[0], &w, language)).into_owned())
}

#[cfg(test)]
mod tests {
    use super::spell;

    #[test]
    fn spells_numbers() {
        for (l, text, want) in [
            (
                "lt",
                "Kaina 1 250 €, nuolaida 15 %.",
                "Kaina tūkstantis du šimtai penkiasdešimt eurų, nuolaida penkiolika procentų.",
            ),
            ("lt", "Šiandien −5 °C, 3,5 m", "Šiandien minus penki laipsnių, trys kablelis penki m"),
            ("lt", "Kodas 4071.", "Kodas keturi tūkstančiai septyniasdešimt vienas."),
            ("lt", "2026-12-25", "du tūkstančiai dvidešimt šeši dvylika dvidešimt penki"),
            ("lv", "21000", "divdesmit viens tūkstotis"),
            ("et", "345", "kolmsada nelikümmend viis"),
            ("hr", "2.000 i 0071", "dvije tisuće i nula nula sedam jedan"),
            ("sl", "25", "petindvajset"),
        ] {
            assert_eq!(spell(text, l).as_deref(), Some(want));
        }
        assert_eq!(spell("5", "ru"), None);
    }
}
