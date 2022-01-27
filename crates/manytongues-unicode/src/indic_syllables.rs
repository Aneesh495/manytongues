//! Devanagari / Indic orthographic syllable (akshara) segmenter and structural
//! hygiene validator preventing broken virama conjuncts and orphaned matra signs.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DevanagariCharRole {
    IndependentVowel,
    Consonant,
    Nukta,
    Virama,
    DependentMatra,
    ModifierSign,
    Digit,
    DandaPunct,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevanagariSyllable {
    pub surface: String,
    pub start_char: usize,
    pub end_char: usize,
    pub has_conjunct_virama: bool,
    pub malformed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndicOrthographyAudit {
    pub total_syllables: usize,
    pub conjunct_clusters: usize,
    pub orphaned_matras: usize,
    pub trailing_viramas: usize,
    pub well_formed: bool,
    pub warnings: Vec<String>,
}

/// Classifies a Unicode code point inside the Devanagari block (`U+0900..=U+097F`).
pub fn classify_devanagari_char(ch: char) -> DevanagariCharRole {
    let cp = ch as u32;
    match cp {
        0x0904..=0x0914 | 0x0960..=0x0961 | 0x0972..=0x0977 => DevanagariCharRole::IndependentVowel,
        0x0915..=0x0939 | 0x0958..=0x095F | 0x0978..=0x097F => DevanagariCharRole::Consonant,
        0x093C => DevanagariCharRole::Nukta,
        0x094D => DevanagariCharRole::Virama,
        0x093A..=0x093B | 0x093E..=0x094C | 0x094E..=0x094F | 0x0955..=0x0957 | 0x0962..=0x0963 => {
            DevanagariCharRole::DependentMatra
        }
        0x0900..=0x0903 | 0x0951..=0x0954 => DevanagariCharRole::ModifierSign,
        0x0966..=0x096F => DevanagariCharRole::Digit,
        0x0964..=0x0965 | 0x0970..=0x0971 => DevanagariCharRole::DandaPunct,
        _ => DevanagariCharRole::Other,
    }
}

/// Segments Devanagari text into orthographic akshara syllables (`C (Virama C)* Matra? Modifier?`),
/// flagging malformed initial/orphaned dependent matras.
pub fn segment_devanagari_aksharas(text: &str) -> Vec<DevanagariSyllable> {
    let chars: Vec<char> = text.chars().collect();
    let roles: Vec<DevanagariCharRole> = chars.iter().map(|&c| classify_devanagari_char(c)).collect();
    let mut syllables = Vec::new();
    let mut i = 0usize;

    while i < chars.len() {
        let role = roles[i];
        if !matches!(
            role,
            DevanagariCharRole::Consonant
                | DevanagariCharRole::IndependentVowel
                | DevanagariCharRole::DependentMatra
                | DevanagariCharRole::Virama
                | DevanagariCharRole::ModifierSign
        ) {
            i += 1;
            continue;
        }

        // Orphaned dependent matra / virama / modifier without a base consonant or vowel
        if matches!(
            role,
            DevanagariCharRole::DependentMatra
                | DevanagariCharRole::Virama
                | DevanagariCharRole::ModifierSign
        ) {
            syllables.push(DevanagariSyllable {
                surface: chars[i].to_string(),
                start_char: i,
                end_char: i + 1,
                has_conjunct_virama: role == DevanagariCharRole::Virama,
                malformed: true,
            });
            i += 1;
            continue;
        }

        let start = i;
        let mut surf = String::new();
        let mut has_virama = false;

        if role == DevanagariCharRole::IndependentVowel {
            surf.push(chars[i]);
            i += 1;
            while i < chars.len() && roles[i] == DevanagariCharRole::ModifierSign {
                surf.push(chars[i]);
                i += 1;
            }
            syllables.push(DevanagariSyllable {
                surface: surf,
                start_char: start,
                end_char: i,
                has_conjunct_virama: false,
                malformed: false,
            });
            continue;
        }

        // Consonant base, optional Nukta, optional conjunct virama chains `(Virama C Nukta?)*`,
        // then optional DependentMatra and ModifierSign
        surf.push(chars[i]);
        i += 1;
        if i < chars.len() && roles[i] == DevanagariCharRole::Nukta {
            surf.push(chars[i]);
            i += 1;
        }

        while i + 1 < chars.len()
            && roles[i] == DevanagariCharRole::Virama
            && roles[i + 1] == DevanagariCharRole::Consonant
        {
            has_virama = true;
            surf.push(chars[i]);
            surf.push(chars[i + 1]);
            i += 2;
            if i < chars.len() && roles[i] == DevanagariCharRole::Nukta {
                surf.push(chars[i]);
                i += 1;
            }
        }

        // Trailing virama (halant at word end)
        let mut malformed = false;
        if i < chars.len() && roles[i] == DevanagariCharRole::Virama {
            has_virama = true;
            surf.push(chars[i]);
            i += 1;
            if i < chars.len() && roles[i] == DevanagariCharRole::DependentMatra {
                malformed = true;
            }
        }

        while i < chars.len()
            && matches!(
                roles[i],
                DevanagariCharRole::DependentMatra | DevanagariCharRole::ModifierSign
            )
        {
            surf.push(chars[i]);
            i += 1;
        }

        syllables.push(DevanagariSyllable {
            surface: surf,
            start_char: start,
            end_char: i,
            has_conjunct_virama: has_virama,
            malformed,
        });
    }

    syllables
}

/// Audits Devanagari text for malformed matras and conjunct cluster integrity.
pub fn audit_indic_orthography(text: &str) -> IndicOrthographyAudit {
    let syls = segment_devanagari_aksharas(text);
    let conjunct_clusters = syls.iter().filter(|s| s.has_conjunct_virama).count();
    let orphaned_matras = syls.iter().filter(|s| s.malformed).count();
    let trailing_viramas = syls
        .iter()
        .filter(|s| s.surface.ends_with('\u{094D}'))
        .count();

    let mut warnings = Vec::new();
    if orphaned_matras > 0 {
        warnings.push(format!(
            "Found {orphaned_matras} orphaned dependent vowel matra(s) or broken virama sequence(s)"
        ));
    }

    IndicOrthographyAudit {
        total_syllables: syls.len(),
        conjunct_clusters,
        orphaned_matras,
        trailing_viramas,
        well_formed: orphaned_matras == 0,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segments_conjuncts_and_flags_orphaned_matras() {
        // "नमस्ते परिवर्तनशील" has conjuncts स्त and र्त
        let syls = segment_devanagari_aksharas("नमस्ते परिवर्तनशील");
        assert!(syls.iter().any(|s| s.has_conjunct_virama));
        let ok_audit = audit_indic_orthography("नमस्ते परिवर्तनशील");
        assert!(ok_audit.well_formed);
        assert!(ok_audit.conjunct_clusters >= 1);

        // Leading dependent matra 'ि' without base consonant
        let bad = audit_indic_orthography("\u{093F}नमस्ते");
        assert!(!bad.well_formed);
        assert_eq!(bad.orphaned_matras, 1);
    }
}
