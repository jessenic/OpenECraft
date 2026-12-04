//! Where a word may be broken at the end of a line: between its syllables, by rules
//! of the language (a syllable starts with the longest group of consonants the
//! language lets a syllable start with; letters that stand for one sound stay
//! together). No dictionary: compounds are found by these rules only.

use crate::Lang;

/// The positions (in characters) at which `word` may be broken; at a position after a
/// hyphen of the word itself no further hyphen is written. Empty for words with
/// digits or signs and for languages written without hyphenation (Chinese, Japanese,
/// Korean) or in a script the rules do not know.
pub fn hyphen_points(word: &str, lang: Lang) -> Vec<usize> {
    let chars: Vec<char> = word.chars().collect();
    let mut out = Vec::new();
    let mut start = 0;
    for (i, c) in chars.iter().enumerate().chain(std::iter::once((chars.len(), &'-'))) {
        if *c == '-' {
            out.extend(syllables(&chars[start..i], lang).into_iter().map(|p| p + start));
            if i > 1 && i + 2 < chars.len() {
                out.push(i + 1);
            }
            start = i + 1;
        }
    }
    out
}

/// The rules of a language: letter groups that stand for one consonant, the groups a
/// syllable may start with (beside a single consonant), the shortest part left and
/// right of a break.
struct Rules {
    units: &'static [&'static str],
    onsets: &'static [&'static str],
    left: usize,
    right: usize,
}

const ROMANCE_ONSETS: &[&str] = &["bl", "br", "cl", "cr", "dr", "fl", "fr", "gl", "gr", "pl", "pr", "tr", "vr"];

fn rules(lang: Lang) -> Option<Rules> {
    Some(match lang {
        Lang::De => Rules {
            units: &["sch", "ch", "ck", "ph", "th", "qu"],
            onsets: &["schl", "schm", "schn", "schr", "schw", "spr", "str", "pfl", "pfr", "bl", "br", "dr", "fl", "fr", "gl", "gr", "kl", "kn", "kr", "pf", "pl", "pr", "tr", "zw"],
            left: 2,
            right: 2,
        },
        Lang::En => Rules {
            units: &["ch", "ck", "ph", "sh", "th", "wh", "qu"],
            onsets: &["bl", "br", "cl", "cr", "dr", "fl", "fr", "gl", "gr", "pl", "pr", "tr"],
            left: 2,
            right: 3,
        },
        Lang::Fr => Rules { units: &["ch", "gn", "ph", "th", "qu", "gu"], onsets: ROMANCE_ONSETS, left: 2, right: 3 },
        Lang::Es => Rules { units: &["ch", "ll", "rr", "qu", "gu"], onsets: ROMANCE_ONSETS, left: 2, right: 2 },
        Lang::Pt => Rules { units: &["ch", "lh", "nh", "qu", "gu"], onsets: ROMANCE_ONSETS, left: 2, right: 2 },
        Lang::It => Rules { units: &["ch", "gh", "gn", "sc", "qu", "gu"], onsets: ROMANCE_ONSETS, left: 2, right: 2 },
        Lang::Ro => Rules { units: &["ch", "gh"], onsets: ROMANCE_ONSETS, left: 2, right: 2 },
        Lang::Nl | Lang::Sv | Lang::Da | Lang::Fi | Lang::Hu | Lang::Pl | Lang::Cs | Lang::Tr => {
            Rules { units: &["ch", "sz", "cz", "rz", "sch"], onsets: &[], left: 2, right: 2 }
        }
        Lang::Ru | Lang::Uk | Lang::Zh | Lang::Ja | Lang::Ko => return None,
    })
}

fn is_vowel(c: char) -> bool {
    "aeiouyäöüàâæéèêëîïôœùûÿáíóúãõåøı".contains(c)
}

/// The breaks inside a word without hyphens.
fn syllables(word: &[char], lang: Lang) -> Vec<usize> {
    let Some(r) = rules(lang) else { return Vec::new() };
    if word.len() < r.left + r.right || !word.iter().all(|c| c.is_alphabetic()) {
        return Vec::new();
    }
    let lower: Vec<char> = word.iter().flat_map(|c| c.to_lowercase()).collect();
    if lower.len() != word.len() || !lower.iter().any(|c| is_vowel(*c)) {
        return Vec::new();
    }
    let s: String = lower.iter().collect();
    let at = |i: usize, g: &str| s.chars().skip(i).take(g.chars().count()).eq(g.chars());
    // The consonants as units (start, length); "qu" / "gu" count as one consonant.
    let mut units: Vec<(usize, usize, bool)> = Vec::new(); // (start, len, vowel)
    let mut i = 0;
    while i < lower.len() {
        if let Some(u) = r.units.iter().find(|u| at(i, u)) {
            let n = u.chars().count();
            units.push((i, n, false));
            i += n;
        } else {
            units.push((i, 1, is_vowel(lower[i])));
            i += 1;
        }
    }
    let mut out = Vec::new();
    let mut k = 0;
    while k < units.len() {
        // From a vowel group over the consonants to the next vowel.
        if !units[k].2 {
            k += 1;
            continue;
        }
        let mut c0 = k;
        while c0 < units.len() && units[c0].2 {
            c0 += 1;
        }
        let mut c1 = c0;
        while c1 < units.len() && !units[c1].2 {
            c1 += 1;
        }
        if c1 == units.len() {
            break;
        }
        // The consonants c0..c1: the next syllable takes the longest allowed start.
        let start = if c1 - c0 <= 1 {
            c0
        } else {
            (c0..c1 - 1)
                .find(|&f| {
                    let text: String = lower[units[f].0..units[c1].0].iter().collect();
                    r.onsets.contains(&text.as_str())
                })
                .unwrap_or(c1 - 1)
        };
        let pos = units[start].0;
        if pos >= r.left && word.len() - pos >= r.right {
            out.push(pos);
        }
        k = c1;
    }
    out
}

#[cfg(test)]
mod tests;
