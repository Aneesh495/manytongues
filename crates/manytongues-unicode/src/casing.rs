//! Script-aware casing, acronym protection, and Greek final-sigma casing restoration.

use manytongues_spec::ScriptCode;

/// Applies sentence-start capitalization while protecting acronyms and protected brand names.
pub fn apply_target_casing(
    text: &str,
    script: ScriptCode,
    protected_brands: &[String],
) -> String {
    if !matches!(script, ScriptCode::Latn | ScriptCode::Cyrl | ScriptCode::Grek) {
        return text.to_string();
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut out = Vec::with_capacity(words.len());

    for (idx, w) in words.iter().enumerate() {
        if protected_brands.iter().any(|b| b.eq_ignore_ascii_case(w)) {
            if let Some(exact) = protected_brands.iter().find(|b| b.eq_ignore_ascii_case(w)) {
                out.push(exact.clone());
                continue;
            }
        }
        if is_acronym(w) {
            out.push((*w).to_string());
            continue;
        }
        let mut word_str = (*w).to_string();
        if script == ScriptCode::Grek {
            word_str = normalize_greek_final_sigma(&word_str);
        }
        if idx == 0 {
            out.push(capitalize_first(&word_str));
        } else {
            out.push(word_str);
        }
    }

    out.join(" ")
}

fn is_acronym(w: &str) -> bool {
    let letters: Vec<char> = w.chars().filter(|c| c.is_alphabetic()).collect();
    letters.len() >= 2 && letters.iter().all(|c| c.is_uppercase())
}

fn capitalize_first(w: &str) -> String {
    let mut chars = w.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out: String = first.to_uppercase().collect();
    out.push_str(chars.as_str());
    out
}

/// Ensures word-final Greek sigma uses `ς` and medial/initial uses `σ` when lowercased.
pub fn normalize_greek_final_sigma(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let mut last_letter_idx = None;
    for (i, &c) in chars.iter().enumerate() {
        if c.is_alphabetic() {
            last_letter_idx = Some(i);
        }
    }
    chars
        .iter()
        .enumerate()
        .map(|(i, &c)| {
            if c == 'σ' && Some(i) == last_letter_idx {
                'ς'
            } else if c == 'ς' && Some(i) != last_letter_idx {
                'σ'
            } else {
                c
            }
        })
        .collect()
}
