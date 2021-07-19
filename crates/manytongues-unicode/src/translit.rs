//! Rule-based cross-script transliteration engine supporting Cyrillic, Greek,
//! Arabic/Persian, and Devanagari to Latin romanization and reverse Cyrillic mapping.

use manytongues_spec::{ScriptCode, TransliterationPolicy};

use crate::script::profile_scripts;

/// Transliterates supported non-Latin scripts into ASCII/ISO-style Latin representation.
pub fn transliterate_to_latin(text: &str, source_script: ScriptCode) -> String {
    let effective = if source_script == ScriptCode::Unknown {
        profile_scripts(text).dominant_script
    } else {
        source_script
    };

    match effective {
        ScriptCode::Cyrl => cyrillic_to_latin(text),
        ScriptCode::Grek => greek_to_latin(text),
        ScriptCode::Arab => arabic_to_latin(text),
        ScriptCode::Deva => devanagari_to_latin(text),
        _ => text.to_string(),
    }
}

/// Applies a transliteration policy to produce an optional sidecar or forced target script output.
pub fn apply_transliteration_policy(
    target_text: &str,
    target_script: ScriptCode,
    policy: TransliterationPolicy,
    is_supported_script: bool,
) -> (String, Option<String>) {
    match policy {
        TransliterationPolicy::Never => (target_text.to_string(), None),
        TransliterationPolicy::FallbackOnly => {
            if is_supported_script {
                (target_text.to_string(), None)
            } else {
                let lat = transliterate_to_latin(target_text, target_script);
                (target_text.to_string(), Some(lat))
            }
        }
        TransliterationPolicy::DualDisplay => {
            if target_script == ScriptCode::Latn {
                (target_text.to_string(), None)
            } else {
                let lat = transliterate_to_latin(target_text, target_script);
                (target_text.to_string(), Some(lat))
            }
        }
        TransliterationPolicy::ForceTargetScript => {
            if target_script == ScriptCode::Cyrl {
                let cyr = transliterate_latin_to_script(target_text, ScriptCode::Cyrl);
                (cyr, Some(target_text.to_string()))
            } else if target_script == ScriptCode::Latn {
                let detected = profile_scripts(target_text).dominant_script;
                if detected != ScriptCode::Latn && detected != ScriptCode::Unknown {
                    (transliterate_to_latin(target_text, detected), None)
                } else {
                    (target_text.to_string(), None)
                }
            } else {
                (target_text.to_string(), None)
            }
        }
    }
}

/// Converts Latin text into approximate Cyrillic phonetics when explicitly forced.
pub fn transliterate_latin_to_script(text: &str, target_script: ScriptCode) -> String {
    if target_script != ScriptCode::Cyrl {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() * 2);
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let two: Option<String> = if i + 1 < chars.len() {
            Some(format!("{}{}", chars[i], chars[i + 1]).to_lowercase())
        } else {
            None
        };
        if let Some(pair) = two.as_deref() {
            let mapped = match pair {
                "zh" => Some('ж'),
                "ch" => Some('ч'),
                "sh" => Some('ш'),
                "yu" => Some('ю'),
                "ya" => Some('я'),
                "yo" => Some('ё'),
                _ => None,
            };
            if let Some(c) = mapped {
                out.push(if chars[i].is_uppercase() {
                    c.to_uppercase().next().unwrap_or(c)
                } else {
                    c
                });
                i += 2;
                continue;
            }
        }
        let mapped = match chars[i].to_ascii_lowercase() {
            'a' => Some('а'),
            'b' => Some('б'),
            'v' => Some('в'),
            'g' => Some('г'),
            'd' => Some('д'),
            'e' => Some('е'),
            'z' => Some('з'),
            'i' => Some('и'),
            'y' => Some('й'),
            'k' => Some('к'),
            'l' => Some('л'),
            'm' => Some('м'),
            'n' => Some('н'),
            'o' => Some('о'),
            'p' => Some('п'),
            'r' => Some('р'),
            's' => Some('с'),
            't' => Some('т'),
            'u' => Some('у'),
            'f' => Some('ф'),
            'h' => Some('х'),
            'c' => Some('ц'),
            _ => None,
        };
        if let Some(c) = mapped {
            out.push(if chars[i].is_uppercase() {
                c.to_uppercase().next().unwrap_or(c)
            } else {
                c
            });
        } else {
            out.push(chars[i]);
        }
        i += 1;
    }
    out
}

fn cyrillic_to_latin(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for ch in text.chars() {
        let rep = match ch {
            'А' => "A", 'Б' => "B", 'В' => "V", 'Г' => "G", 'Д' => "D", 'Е' => "E",
            'Ё' => "Yo", 'Ж' => "Zh", 'З' => "Z", 'И' => "I", 'Й' => "Y", 'К' => "K",
            'Л' => "L", 'М' => "M", 'Н' => "N", 'О' => "O", 'П' => "P", 'Р' => "R",
            'С' => "S", 'Т' => "T", 'У' => "U", 'Ф' => "F", 'Х' => "Kh", 'Ц' => "Ts",
            'Ч' => "Ch", 'Ш' => "Sh", 'Щ' => "Shch", 'Ъ' => "", 'Ы' => "Y", 'Ь' => "'",
            'Э' => "E", 'Ю' => "Yu", 'Я' => "Ya",
            'І' => "I", 'Ї' => "Yi", 'Є' => "Ye", 'Ґ' => "G", 'Ў' => "U",
            'а' => "a", 'б' => "b", 'в' => "v", 'г' => "g", 'д' => "d", 'е' => "e",
            'ё' => "yo", 'ж' => "zh", 'з' => "z", 'и' => "i", 'й' => "y", 'к' => "k",
            'л' => "l", 'м' => "m", 'н' => "n", 'о' => "o", 'п' => "p", 'р' => "r",
            'с' => "s", 'т' => "t", 'у' => "u", 'ф' => "f", 'х' => "kh", 'ц' => "ts",
            'ч' => "ch", 'ш' => "sh", 'щ' => "shch", 'ъ' => "", 'ы' => "y", 'ь' => "'",
            'э' => "e", 'ю' => "yu", 'я' => "ya",
            'і' => "i", 'ї' => "yi", 'є' => "ye", 'ґ' => "g", 'ў' => "u",
            _ => {
                out.push(ch);
                continue;
            }
        };
        out.push_str(rep);
    }
    out
}

fn greek_to_latin(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for ch in text.chars() {
        let rep = match ch {
            'Α' | 'Ά' => "A", 'Β' => "V", 'Γ' => "G", 'Δ' => "D", 'Ε' | 'Έ' => "E",
            'Ζ' => "Z", 'Η' | 'Ή' => "I", 'Θ' => "Th", 'Ι' | 'Ί' | 'Ϊ' => "I",
            'Κ' => "K", 'Λ' => "L", 'Μ' => "M", 'Ν' => "N", 'Ξ' => "X",
            'Ο' | 'Ό' => "O", 'Π' => "P", 'Ρ' => "R", 'Σ' => "S", 'Τ' => "T",
            'Υ' | 'Ύ' | 'Ϋ' => "Y", 'Φ' => "F", 'Χ' => "Ch", 'Ψ' => "Ps", 'Ω' | 'Ώ' => "O",
            'α' | 'ά' => "a", 'β' => "v", 'γ' => "g", 'δ' => "d", 'ε' | 'έ' => "e",
            'ζ' => "z", 'η' | 'ή' => "i", 'θ' => "th", 'ι' | 'ί' | 'ϊ' | 'ΐ' => "i",
            'κ' => "k", 'λ' => "l", 'μ' => "m", 'ν' => "n", 'ξ' => "x",
            'ο' | 'ό' => "o", 'π' => "p", 'ρ' => "r", 'σ' | 'ς' => "s", 'τ' => "t",
            'υ' | 'ύ' | 'ϋ' | 'ΰ' => "y", 'φ' => "f", 'χ' => "ch", 'ψ' => "ps", 'ω' | 'ώ' => "o",
            _ => {
                out.push(ch);
                continue;
            }
        };
        out.push_str(rep);
    }
    out
}

fn arabic_to_latin(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    for ch in text.chars() {
        let rep = match ch {
            'ا' | 'أ' | 'إ' | 'آ' | 'ى' => "a",
            'ب' => "b", 'پ' => "p", 'ت' | 'ة' => "t", 'ث' => "th",
            'ج' => "j", 'چ' => "ch", 'ح' | 'ه' | 'ھ' => "h", 'خ' => "kh",
            'د' => "d", 'ذ' => "dh", 'ر' => "r", 'ز' => "z", 'ژ' => "zh",
            'س' => "s", 'ش' => "sh", 'ص' => "s", 'ض' => "d",
            'ط' => "t", 'ظ' => "z", 'ع' => "'", 'غ' => "gh",
            'ف' => "f", 'ق' => "q", 'ك' | 'ک' => "k", 'گ' => "g",
            'ل' => "l", 'م' => "m", 'ن' => "n", 'و' => "w",
            'ي' | 'ی' | 'ئ' => "y", 'ء' => "'",
            'َ' => "a", 'ُ' => "u", 'ِ' => "i",
            '،' => ",", '؛' => ";", '؟' => "?",
            '\u{0660}'..='\u{0669}' => {
                out.push(char::from_u32('0' as u32 + (ch as u32 - 0x0660)).unwrap());
                continue;
            }
            '\u{06F0}'..='\u{06F9}' => {
                out.push(char::from_u32('0' as u32 + (ch as u32 - 0x06F0)).unwrap());
                continue;
            }
            _ => {
                out.push(ch);
                continue;
            }
        };
        out.push_str(rep);
    }
    out
}

fn devanagari_to_latin(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() * 2);
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if let Some(cons) = devanagari_consonant(ch) {
            out.push_str(cons);
            let next = chars.get(i + 1).copied();
            if next == Some('\u{094D}') {
                // Virama suppresses inherent 'a'
                i += 2;
                continue;
            } else if next.and_then(devanagari_matra).is_some() {
                out.push_str(devanagari_matra(next.unwrap()).unwrap());
                i += 2;
                continue;
            } else {
                // Inherent schwa unless word-final before punctuation/whitespace
                let is_word_final = next
                    .map(|n| n.is_whitespace() || matches!(n, '।' | '॥' | '.' | ',' | '!' | '?'))
                    .unwrap_or(true);
                if !is_word_final {
                    out.push('a');
                }
                i += 1;
                continue;
            }
        }

        let rep = match ch {
            'अ' => "a", 'आ' => "aa", 'इ' => "i", 'ई' => "ee", 'उ' => "u", 'ऊ' => "oo",
            'ऋ' => "ri", 'ए' => "e", 'ऐ' => "ai", 'ओ' => "o", 'औ' => "au",
            'ं' => "n", 'ँ' => "n", 'ः' => "h", '।' => ".", '॥' => ".",
            '\u{0966}'..='\u{096F}' => {
                out.push(char::from_u32('0' as u32 + (ch as u32 - 0x0966)).unwrap());
                i += 1;
                continue;
            }
            _ => {
                out.push(ch);
                i += 1;
                continue;
            }
        };
        out.push_str(rep);
        i += 1;
    }
    out
}

fn devanagari_consonant(ch: char) -> Option<&'static str> {
    match ch {
        'क' => Some("k"), 'ख' => Some("kh"), 'ग' => Some("g"), 'घ' => Some("gh"), 'ङ' => Some("ng"),
        'च' => Some("ch"), 'छ' => Some("chh"), 'ज' => Some("j"), 'झ' => Some("jh"), 'ञ' => Some("ny"),
        'ट' => Some("t"), 'ठ' => Some("th"), 'ड' => Some("d"), 'ढ' => Some("dh"), 'ण' => Some("n"),
        'त' => Some("t"), 'थ' => Some("th"), 'द' => Some("d"), 'ध' => Some("dh"), 'न' => Some("n"),
        'प' => Some("p"), 'फ' => Some("ph"), 'ब' => Some("b"), 'भ' => Some("bh"), 'म' => Some("m"),
        'य' => Some("y"), 'र' => Some("r"), 'ल' => Some("l"), 'व' => Some("v"),
        'श' => Some("sh"), 'ष' => Some("sh"), 'स' => Some("s"), 'ह' => Some("h"),
        'ळ' => Some("l"), 'क़' => Some("q"), 'ख़' => Some("kh"), 'ग़' => Some("gh"),
        'ज़' => Some("z"), 'ड़' => Some("r"), 'ढ़' => Some("rh"), 'फ़' => Some("f"),
        _ => None,
    }
}

fn devanagari_matra(ch: char) -> Option<&'static str> {
    match ch {
        'ा' => Some("aa"), 'ि' => Some("i"), 'ी' => Some("ee"), 'ु' => Some("u"),
        'ू' => Some("oo"), 'ृ' => Some("ri"), 'े' => Some("e"), 'ै' => Some("ai"),
        'ो' => Some("o"), 'ौ' => Some("au"),
        _ => None,
    }
}
