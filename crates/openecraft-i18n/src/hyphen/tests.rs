use super::*;

fn split(word: &str, lang: Lang) -> String {
    let mut out = String::new();
    let points = hyphen_points(word, lang);
    for (i, c) in word.chars().enumerate() {
        if points.contains(&i) {
            out.push('|');
        }
        out.push(c);
    }
    out
}

/// Review R13 (N16): long words break between their syllables, by the rules of the language.
#[test]
fn words_break_between_syllables() {
    assert_eq!(split("Fehlerstromschutzschalter", Lang::De), "Feh|ler|strom|schutz|schal|ter");
    assert_eq!(split("Leitungsschutzschalter", Lang::De), "Lei|tungs|schutz|schal|ter");
    assert_eq!(split("Kasten", Lang::De), "Kas|ten");
    assert_eq!(split("Hauptverteilung", Lang::De), "Haupt|ver|tei|lung");
    assert_eq!(split("interruptor", Lang::Es), "in|te|rrup|tor");
    assert_eq!(split("diferencial", Lang::Es), "di|fe|ren|cial");
    assert_eq!(split("disjoncteur", Lang::Fr), "dis|jonc|teur");
    assert_eq!(split("différentiel", Lang::Fr), "dif|fé|ren|tiel");
    assert_eq!(split("distribution", Lang::En), "dis|tri|bu|tion");
}

/// A hyphen of the word is a break of its own; signs, digits and scripts without rules give none.
#[test]
fn hyphens_signs_and_other_scripts() {
    assert_eq!(split("Fehlerstrom-Schutzschalter", Lang::De), "Feh|ler|strom-|Schutz|schal|ter");
    assert!(hyphen_points("=HV+HWR-F12", Lang::De).iter().all(|&p| p == 8));
    assert!(hyphen_points("NYM3x1", Lang::De).is_empty());
    assert!(hyphen_points("Автомат", Lang::Ru).is_empty());
    assert!(hyphen_points("Schalter", Lang::Zh).is_empty());
}
