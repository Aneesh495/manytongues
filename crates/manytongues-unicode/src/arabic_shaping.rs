//! Arabic/Persian/Urdu contextual letter joining rules (UAX #9 / Unicode Arabic Shaping),
//! presentation-form fold checks (`U+FB50..U+FEFC`), and Lam-Alef ligature validation.

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArabicJoiningType {
    NonJoining,
    RightJoining,
    DualJoining,
    Transparent,
    JoinCausing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextualForm {
    Isolated,
    Initial,
    Medial,
    Final,
    MarkOrPunct,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArabicShapingToken {
    pub ch: char,
    pub joining_type: ArabicJoiningType,
    pub contextual_form: ContextualForm,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArabicShapingAudit {
    pub total_arabic_letters: usize,
    pub presentation_form_chars: usize,
    pub orphan_diacritic_marks: usize,
    pub lam_alef_ligature_opportunities: usize,
    pub joining_clean: bool,
    pub warnings: Vec<String>,
}

/// Classifies Unicode Arabic joining behavior (`RightJoining`, `DualJoining`, `Transparent`, etc.).
pub fn classify_arabic_joining(ch: char) -> ArabicJoiningType {
    let cp = ch as u32;
    // Combining Harakat / Tashkeel / Superscript Alef -> Transparent
    if matches!(cp, 0x0610..=0x061A | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06ED) {
        return ArabicJoiningType::Transparent;
    }
    if ch == '\u{0640}' {
        return ArabicJoiningType::JoinCausing; // Tatweel
    }
    if !('\u{0600}'..='\u{06FF}').contains(&ch) {
        return ArabicJoiningType::NonJoining;
    }
    match ch {
        // Hamza on the line is non-joining
        'ء' | '\u{06FD}' | '\u{06FE}' => ArabicJoiningType::NonJoining,
        // Right-joining letters (Alef, Dal, Thal, Reh, Zain, Waw, Teh Marbuta, Alef Maksura, Urdu Rreh/Dal)
        'ا' | 'أ' | 'إ' | 'آ' | 'ٱ' | 'د' | 'ذ' | 'ر' | 'ز' | 'ژ' | 'و' | 'ؤ' | 'ة' | 'ى'
        | 'ڈ' | 'ڑ' | 'ے' | 'ۓ' | 'ۂ' => ArabicJoiningType::RightJoining,
        // Standard Arabic/Persian/Urdu letters that join on both sides
        'ب' | 'ت' | 'ث' | 'ج' | 'ح' | 'خ' | 'س' | 'ش' | 'ص' | 'ض' | 'ط' | 'ظ' | 'ع' | 'غ'
        | 'ف' | 'ق' | 'ك' | 'ک' | 'ل' | 'م' | 'ن' | 'ه' | 'ي' | 'ئ' | 'پ' | 'چ' | 'گ' | 'ھ'
        | 'ی' | 'ٹ' | 'ں' => ArabicJoiningType::DualJoining,
        _ => ArabicJoiningType::NonJoining,
    }
}

fn joins_to_next(j: ArabicJoiningType) -> bool {
    matches!(j, ArabicJoiningType::DualJoining | ArabicJoiningType::JoinCausing)
}

fn joins_to_prev(j: ArabicJoiningType) -> bool {
    matches!(
        j,
        ArabicJoiningType::DualJoining
            | ArabicJoiningType::RightJoining
            | ArabicJoiningType::JoinCausing
    )
}

/// Computes contextual form (`Isolated`, `Initial`, `Medial`, `Final`) across characters
/// while skipping transparent diacritics as specified in Unicode Chapter 9.
pub fn analyze_arabic_contextual_forms(text: &str) -> Vec<ArabicShapingToken> {
    let chars: Vec<char> = text.chars().collect();
    let jtypes: Vec<ArabicJoiningType> = chars.iter().map(|&c| classify_arabic_joining(c)).collect();
    let mut out = Vec::with_capacity(chars.len());

    for (i, &ch) in chars.iter().enumerate() {
        let jt = jtypes[i];
        if matches!(jt, ArabicJoiningType::NonJoining | ArabicJoiningType::Transparent) {
            out.push(ArabicShapingToken {
                ch,
                joining_type: jt,
                contextual_form: ContextualForm::MarkOrPunct,
            });
            continue;
        }

        // Find nearest non-transparent neighbor to the left (logical previous)
        let prev_joins = (0..i)
            .rev()
            .find(|&k| jtypes[k] != ArabicJoiningType::Transparent)
            .map(|k| joins_to_next(jtypes[k]))
            .unwrap_or(false)
            && joins_to_prev(jt);

        // Find nearest non-transparent neighbor to the right (logical next)
        let next_joins = ((i + 1)..chars.len())
            .find(|&k| jtypes[k] != ArabicJoiningType::Transparent)
            .map(|k| joins_to_prev(jtypes[k]))
            .unwrap_or(false)
            && joins_to_next(jt);

        let contextual_form = match (prev_joins, next_joins) {
            (false, false) => ContextualForm::Isolated,
            (false, true) => ContextualForm::Initial,
            (true, true) => ContextualForm::Medial,
            (true, false) => ContextualForm::Final,
        };
        out.push(ArabicShapingToken {
            ch,
            joining_type: jt,
            contextual_form,
        });
    }
    out
}

/// Audits Arabic/Urdu text for leaked Arabic Presentation Forms (`U+FB50..U+FEFC`),
/// orphaned combining harakat at word boundaries, and Lam-Alef ligature pairs.
pub fn audit_arabic_shaping(text: &str, _lang: &LanguageId) -> ArabicShapingAudit {
    let chars: Vec<char> = text.chars().collect();
    let mut total_arabic_letters = 0usize;
    let mut presentation_form_chars = 0usize;
    let mut orphan_diacritic_marks = 0usize;
    let mut lam_alef_ligature_opportunities = 0usize;
    let mut warnings = Vec::new();

    for (i, &ch) in chars.iter().enumerate() {
        let cp = ch as u32;
        if matches!(cp, 0xFB50..=0xFDFF | 0xFE70..=0xFEFF) {
            presentation_form_chars += 1;
        }
        let jt = classify_arabic_joining(ch);
        if jt == ArabicJoiningType::Transparent {
            let prev_is_base = i
                .checked_sub(1)
                .and_then(|k| chars.get(k))
                .map(|&p| {
                    let pj = classify_arabic_joining(p);
                    pj != ArabicJoiningType::NonJoining && pj != ArabicJoiningType::Transparent
                })
                .unwrap_or(false);
            if !prev_is_base {
                orphan_diacritic_marks += 1;
            }
        } else if ('\u{0621}'..='\u{06D5}').contains(&ch) {
            total_arabic_letters += 1;
        }

        if ch == 'ل'
            && let Some(&next) = chars.get(i + 1)
            && matches!(next, 'ا' | 'أ' | 'إ' | 'آ')
        {
            lam_alef_ligature_opportunities += 1;
        }
    }

    if presentation_form_chars > 0 {
        warnings.push(format!(
            "Found {presentation_form_chars} non-canonical Arabic Presentation Form code points; normalize NFKC"
        ));
    }
    if orphan_diacritic_marks > 0 {
        warnings.push(format!(
            "Detected {orphan_diacritic_marks} orphaned tashkeel marks without preceding base letter"
        ));
    }

    ArabicShapingAudit {
        total_arabic_letters,
        presentation_form_chars,
        orphan_diacritic_marks,
        lam_alef_ligature_opportunities,
        joining_clean: presentation_form_chars == 0 && orphan_diacritic_marks == 0,
        warnings,
    }
}

/// Folds isolated/contextual Arabic Presentation Forms (`U+FE70..U+FEFC`) back to
/// canonical logical Unicode (`U+0621..U+064A`) where safe.
pub fn fold_presentation_forms_basic(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{FE8D}' | '\u{FE8E}' => 'ا',
            '\u{FE8F}'..='\u{FE92}' => 'ب',
            '\u{FE95}'..='\u{FE98}' => 'ت',
            '\u{FEE1}'..='\u{FEE4}' => 'م',
            '\u{FEE5}'..='\u{FEE8}' => 'ن',
            '\u{FEDD}'..='\u{FEE0}' => 'ل',
            '\u{FEF1}'..='\u{FEF4}' => 'ي',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzes_arabic_joining_and_detects_presentation_leaks() {
        let arb = LanguageId::parse("arb_Arab").unwrap();
        let forms = analyze_arabic_contextual_forms("سلام");
        // س=Dual->Initial, ل=Dual->Medial, ا=Right->Final (breaks next), م=Dual->Isolated
        assert_eq!(forms[0].contextual_form, ContextualForm::Initial);
        assert_eq!(forms[1].contextual_form, ContextualForm::Medial);
        assert_eq!(forms[2].contextual_form, ContextualForm::Final);
        assert_eq!(forms[3].contextual_form, ContextualForm::Isolated);

        let clean = audit_arabic_shaping("السلام عليكم", &arb);
        assert!(clean.joining_clean);
        assert_eq!(clean.lam_alef_ligature_opportunities, 1);

        let leaked = audit_arabic_shaping("\u{FEE1}رحبا", &arb);
        assert!(!leaked.joining_clean);
        assert_eq!(fold_presentation_forms_basic("\u{FEE1}رحبا"), "مرحبا");
    }
}
