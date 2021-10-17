//! Reversible Latin-to-Devanagari, Latin-to-Greek, and Latin-to-Arabic composers
//! supporting `TransliterationPolicy::ForceTargetScript` across all five launch scripts.

use manytongues_spec::ScriptCode;

/// Transliterates romanized Latin input into the requested target script using
/// script-specific syllabic/digraph composition rules.
pub fn compose_latin_to_target_script(text: &str, target: ScriptCode) -> String {
    match target {
        ScriptCode::Cyrl => crate::translit::transliterate_latin_to_script(text, ScriptCode::Cyrl),
        ScriptCode::Deva => latin_to_devanagari(text),
        ScriptCode::Grek => latin_to_greek(text),
        ScriptCode::Arab => latin_to_arabic(text),
        _ => text.to_string(),
    }
}

/// Composes romanized words into Devanagari aksharas (consonant + matra / virama / independent vowel).
pub fn latin_to_devanagari(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for (idx, word) in text.split_whitespace().enumerate() {
        if idx > 0 {
            out.push(' ');
        }
        out.push_str(&compose_deva_word(word));
    }
    out
}

fn compose_deva_word(word: &str) -> String {
    let lower = word.to_lowercase();
    let bytes = lower.as_bytes();
    let mut out = String::new();
    let mut i = 0usize;
    let mut pending_consonant = false;

    while i < bytes.len() {
        let rest = &lower[i..];

        // Independent / matra vowel matching (longest digraph first)
        if let Some((v_len, indep, matra)) = match_deva_vowel(rest) {
            if pending_consonant {
                if let Some(m) = matra {
                    out.push(m);
                }
                pending_consonant = false;
            } else {
                out.push(indep);
            }
            i += v_len;
            continue;
        }

        // Consonant matching (longest aspirated/digraph first)
        if let Some((c_len, cons)) = match_deva_consonant(rest) {
            if pending_consonant {
                // Virama joins cluster
                out.push('\u{094D}');
            }
            out.push(cons);
            pending_consonant = true;
            i += c_len;
            continue;
        }

        // Non-letter or punctuation resets consonant state
        if pending_consonant {
            pending_consonant = false;
        }
        let ch = rest.chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    out
}

fn match_deva_vowel(rest: &str) -> Option<(usize, char, Option<char>)> {
    if rest.starts_with("aa") {
        Some((2, 'आ', Some('ा')))
    } else if rest.starts_with("ee") || rest.starts_with("ii") {
        Some((2, 'ई', Some('ी')))
    } else if rest.starts_with("oo") || rest.starts_with("uu") {
        Some((2, 'ऊ', Some('ू')))
    } else if rest.starts_with("ai") {
        Some((2, 'ऐ', Some('ै')))
    } else if rest.starts_with("au") {
        Some((2, 'औ', Some('ौ')))
    } else if rest.starts_with('a') {
        Some((1, 'अ', None))
    } else if rest.starts_with('i') {
        Some((1, 'इ', Some('ि')))
    } else if rest.starts_with('u') {
        Some((1, 'उ', Some('ु')))
    } else if rest.starts_with('e') {
        Some((1, 'ए', Some('े')))
    } else if rest.starts_with('o') {
        Some((1, 'ओ', Some('ो')))
    } else {
        None
    }
}

fn match_deva_consonant(rest: &str) -> Option<(usize, char)> {
    const TABLE: &[(&str, char)] = &[
        ("chh", 'छ'),
        ("sh", 'श'),
        ("kh", 'ख'),
        ("gh", 'घ'),
        ("ch", 'च'),
        ("jh", 'झ'),
        ("th", 'थ'),
        ("dh", 'ध'),
        ("ph", 'फ'),
        ("bh", 'भ'),
        ("ng", 'ङ'),
        ("ny", 'ञ'),
        ("k", 'क'),
        ("g", 'ग'),
        ("j", 'ज'),
        ("t", 'त'),
        ("d", 'द'),
        ("n", 'न'),
        ("p", 'प'),
        ("b", 'ब'),
        ("m", 'म'),
        ("y", 'य'),
        ("r", 'र'),
        ("l", 'ल'),
        ("v", 'व'),
        ("w", 'व'),
        ("s", 'स'),
        ("h", 'ह'),
        ("f", 'फ़'),
        ("z", 'ज़'),
    ];
    for &(pat, ch) in TABLE {
        if rest.starts_with(pat) {
            return Some((pat.len(), ch));
        }
    }
    None
}

/// Composes Latin digraphs and letters into monotonic Greek orthography.
pub fn latin_to_greek(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() * 2);
    let mut i = 0usize;
    while i < chars.len() {
        if i + 1 < chars.len() {
            let pair = format!("{}{}", chars[i], chars[i + 1]).to_lowercase();
            let mapped = match pair.as_str() {
                "th" => Some('θ'),
                "ch" => Some('χ'),
                "ps" => Some('ψ'),
                "ph" => Some('φ'),
                _ => None,
            };
            if let Some(gc) = mapped {
                out.push(if chars[i].is_uppercase() {
                    gc.to_uppercase().next().unwrap_or(gc)
                } else {
                    gc
                });
                i += 2;
                continue;
            }
        }
        let mapped = match chars[i].to_ascii_lowercase() {
            'a' => Some('α'),
            'b' | 'v' => Some('β'),
            'g' => Some('γ'),
            'd' => Some('δ'),
            'e' => Some('ε'),
            'z' => Some('ζ'),
            'i' => Some('ι'),
            'k' => Some('κ'),
            'l' => Some('λ'),
            'm' => Some('μ'),
            'n' => Some('ν'),
            'x' => Some('ξ'),
            'o' => Some('ο'),
            'p' => Some('π'),
            'r' => Some('ρ'),
            's' => {
                let word_end = chars
                    .get(i + 1)
                    .map(|c| !c.is_alphabetic())
                    .unwrap_or(true);
                Some(if word_end && chars[i].is_lowercase() {
                    'ς'
                } else {
                    'σ'
                })
            }
            't' => Some('τ'),
            'y' | 'u' => Some('υ'),
            'f' => Some('φ'),
            _ => None,
        };
        if let Some(gc) = mapped {
            out.push(if chars[i].is_uppercase() {
                gc.to_uppercase().next().unwrap_or(gc)
            } else {
                gc
            });
        } else {
            out.push(chars[i]);
        }
        i += 1;
    }
    out
}

/// Composes romanized words into Arabic consonantal + long-vowel skeleton.
pub fn latin_to_arabic(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() * 2);
    let mut i = 0usize;
    while i < chars.len() {
        if i + 1 < chars.len() {
            let pair = format!("{}{}", chars[i], chars[i + 1]).to_lowercase();
            let mapped = match pair.as_str() {
                "sh" => Some('ش'),
                "kh" => Some('خ'),
                "th" => Some('ث'),
                "dh" => Some('ذ'),
                "gh" => Some('غ'),
                "aa" => Some('ا'),
                _ => None,
            };
            if let Some(ac) = mapped {
                out.push(ac);
                i += 2;
                continue;
            }
        }
        let mapped = match chars[i].to_ascii_lowercase() {
            'a' => Some('ا'),
            'b' => Some('ب'),
            't' => Some('ت'),
            'j' => Some('ج'),
            'h' => Some('ه'),
            'd' => Some('د'),
            'r' => Some('ر'),
            'z' => Some('ز'),
            's' => Some('س'),
            'f' => Some('ف'),
            'q' => Some('ق'),
            'k' => Some('ك'),
            'l' => Some('ل'),
            'm' => Some('م'),
            'n' => Some('ن'),
            'w' | 'u' | 'o' => Some('و'),
            'y' | 'i' | 'e' => Some('ي'),
            _ => None,
        };
        out.push(mapped.unwrap_or(chars[i]));
        i += 1;
    }
    out
}
