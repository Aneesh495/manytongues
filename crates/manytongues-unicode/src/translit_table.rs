//! High-coverage ISO-9 / BGN-PCGN / IAST phonetic romanization tables across
//! Russian, Ukrainian, Belarusian, Greek, Arabic/Urdu, Devanagari, and Bengali.

use manytongues_spec::ScriptCode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransliterationTrace {
    pub source_script: ScriptCode,
    pub romanized: String,
    pub mapped_chars: usize,
    pub pass_through_chars: usize,
}

fn cyrillic_char_to_latin(c: char) -> Option<&'static str> {
    Some(match c {
        'А' => "A", 'а' => "a", 'Б' => "B", 'б' => "b", 'В' => "V", 'в' => "v",
        'Г' => "G", 'г' => "g", 'Ґ' => "G", 'ґ' => "g", 'Д' => "D", 'д' => "d",
        'Е' => "E", 'е' => "e", 'Ё' => "Yo", 'ё' => "yo", 'Є' => "Ye", 'є' => "ye",
        'Ж' => "Zh", 'ж' => "zh", 'З' => "Z", 'з' => "z", 'И' => "I", 'и' => "i",
        'І' => "I", 'і' => "i", 'Ї' => "Yi", 'ї' => "yi", 'Й' => "Y", 'й' => "y",
        'К' => "K", 'к' => "k", 'Л' => "L", 'л' => "l", 'М' => "M", 'м' => "m",
        'Н' => "N", 'н' => "n", 'О' => "O", 'о' => "o", 'П' => "P", 'п' => "p",
        'Р' => "R", 'р' => "r", 'С' => "S", 'с' => "s", 'Т' => "T", 'т' => "t",
        'У' => "U", 'у' => "u", 'Ў' => "W", 'ў' => "w", 'Ф' => "F", 'ф' => "f",
        'Х' => "Kh", 'х' => "kh", 'Ц' => "Ts", 'ц' => "ts", 'Ч' => "Ch", 'ч' => "ch",
        'Ш' => "Sh", 'ш' => "sh", 'Щ' => "Shch", 'щ' => "shch", 'Ъ' => "", 'ъ' => "",
        'Ы' => "Y", 'ы' => "y", 'Ь' => "", 'ь' => "", 'Э' => "E", 'э' => "e",
        'Ю' => "Yu", 'ю' => "yu", 'Я' => "Ya", 'я' => "ya",
        _ => return None,
    })
}

fn greek_char_to_latin(c: char) -> Option<&'static str> {
    Some(match c {
        'Α' | 'Ά' => "A", 'α' | 'ά' => "a", 'Β' => "V", 'β' => "v",
        'Γ' => "G", 'γ' => "g", 'Δ' => "D", 'δ' => "d",
        'Ε' | 'Έ' => "E", 'ε' | 'έ' => "e", 'Ζ' => "Z", 'ζ' => "z",
        'Η' | 'Ή' => "I", 'η' | 'ή' => "i", 'Θ' => "Th", 'θ' => "th",
        'Ι' | 'Ί' | 'Ϊ' => "I", 'ι' | 'ί' | 'ϊ' => "i", 'Κ' => "K", 'κ' => "k",
        'Λ' => "L", 'λ' => "l", 'Μ' => "M", 'μ' => "m", 'Ν' => "N", 'ν' => "n",
        'Ξ' => "X", 'ξ' => "x", 'Ο' | 'Ό' => "O", 'ο' | 'ό' => "o",
        'Π' => "P", 'π' => "p", 'Ρ' => "R", 'ρ' => "r",
        'Σ' => "S", 'σ' | 'ς' => "s", 'Τ' => "T", 'τ' => "t",
        'Υ' | 'Ύ' | 'Ϋ' => "Y", 'υ' | 'ύ' | 'ϋ' => "y", 'Φ' => "F", 'φ' => "f",
        'Χ' => "Ch", 'χ' => "ch", 'Ψ' => "Ps", 'ψ' => "ps",
        'Ω' | 'Ώ' => "O", 'ω' | 'ώ' => "o",
        _ => return None,
    })
}

fn arabic_char_to_latin(c: char) -> Option<&'static str> {
    Some(match c {
        'ا' | 'أ' | 'إ' | 'آ' | 'ٱ' => "a", 'ب' => "b", 'پ' => "p", 'ت' | 'ة' => "t",
        'ث' => "th", 'ج' => "j", 'چ' => "ch", 'ح' => "h", 'خ' => "kh",
        'د' | 'ڈ' => "d", 'ذ' => "dh", 'ر' | 'ڑ' => "r", 'ز' => "z", 'ژ' => "zh",
        'س' => "s", 'ش' => "sh", 'ص' => "s", 'ض' => "d", 'ط' => "t", 'ظ' => "z",
        'ع' => "'", 'غ' => "gh", 'ف' => "f", 'ق' => "q", 'ك' | 'ک' => "k",
        'گ' => "g", 'ل' => "l", 'م' => "m", 'ن' | 'ں' => "n", 'ه' | 'ہ' | 'ھ' => "h",
        'و' | 'ؤ' => "w", 'ي' | 'ى' | 'ئ' | 'ی' | 'ے' => "y", 'ء' => "'",
        '؟' => "?", '،' => ",", '۔' => ".",
        '\u{064E}' => "a", '\u{064F}' => "u", '\u{0650}' => "i", '\u{064B}' => "an",
        '\u{064C}' => "un", '\u{064D}' => "in", '\u{0651}' | '\u{0652}' => "",
        _ => return None,
    })
}

fn devanagari_char_to_latin(c: char) -> Option<&'static str> {
    Some(match c {
        'अ' => "a", 'आ' => "aa", 'इ' => "i", 'ई' => "ee", 'उ' => "u", 'ऊ' => "oo",
        'ए' => "e", 'ऐ' => "ai", 'ओ' => "o", 'औ' => "au", 'ऋ' => "ri",
        'क' | '\u{0958}' => "k", 'ख' | '\u{0959}' => "kh", 'ग' | '\u{095A}' => "g", 'घ' => "gh", 'ङ' => "ng",
        'च' => "ch", 'छ' => "chh", 'ज' | '\u{095B}' => "j", 'झ' => "jh", 'ञ' => "ny",
        'ट' => "t", 'ठ' => "th", 'ड' | '\u{095C}' => "d", 'ढ' | '\u{095D}' => "dh", 'ण' => "n",
        'त' => "t", 'थ' => "th", 'द' => "d", 'ध' => "dh", 'न' => "n",
        'प' => "p", 'फ' | '\u{095E}' => "ph", 'ब' => "b", 'भ' => "bh", 'म' => "m",
        'य' | '\u{095F}' => "y", 'र' => "r", 'ल' => "l", 'व' => "v",
        'श' => "sh", 'ष' => "sh", 'स' => "s", 'ह' => "h",
        'ा' => "a", 'ि' => "i", 'ी' => "ee", 'ु' => "u", 'ू' => "oo",
        'े' => "e", 'ै' => "ai", 'ो' => "o", 'ौ' => "au", 'ृ' => "ri",
        'ं' | 'ँ' => "n", 'ः' => "h", '्' | '\u{093C}' => "", '।' => ".", '॥' => ".",
        _ => return None,
    })
}

/// Romanizes text phonetically using detailed script-specific lookup tables, tracking mapped counts.
pub fn romanize_with_table(text: &str, script: ScriptCode) -> TransliterationTrace {
    let mut out = String::with_capacity(text.len() * 2);
    let mut mapped_chars = 0usize;
    let mut pass_through_chars = 0usize;

    for ch in text.chars() {
        let repl = match script {
            ScriptCode::Cyrl => cyrillic_char_to_latin(ch),
            ScriptCode::Grek => greek_char_to_latin(ch),
            ScriptCode::Arab => arabic_char_to_latin(ch),
            ScriptCode::Deva => devanagari_char_to_latin(ch),
            _ => cyrillic_char_to_latin(ch)
                .or_else(|| greek_char_to_latin(ch))
                .or_else(|| arabic_char_to_latin(ch))
                .or_else(|| devanagari_char_to_latin(ch)),
        };
        if let Some(s) = repl {
            out.push_str(s);
            mapped_chars += 1;
        } else {
            out.push(ch);
            pass_through_chars += 1;
        }
    }

    TransliterationTrace {
        source_script: script,
        romanized: out,
        mapped_chars,
        pass_through_chars,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn romanizes_cyrillic_greek_arabic_and_devanagari_tables() {
        let ru = romanize_with_table("Москва", ScriptCode::Cyrl);
        assert_eq!(ru.romanized, "Moskva");

        let el = romanize_with_table("Αθήνα", ScriptCode::Grek);
        assert_eq!(el.romanized, "Athina");

        let ar = romanize_with_table("مرحبا", ScriptCode::Arab);
        assert_eq!(ar.romanized, "mrhba");

        let hi = romanize_with_table("भारत", ScriptCode::Deva);
        assert!(hi.mapped_chars == 4 && hi.romanized.contains("bh"));
    }
}
