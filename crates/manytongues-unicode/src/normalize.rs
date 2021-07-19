//! From-scratch Unicode UAX #15 normalization engine (NFD, NFC, NFKD, NFKC)
//! with Hangul algorithmic composition/decomposition, canonical combining class
//! ordering, compatibility folding, and script-specific normalization profiles.

use manytongues_spec::ScriptCode;

/// Standard Unicode Normalization Forms defined in UAX #15.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NormalizationForm {
    Nfd,
    Nfc,
    Nfkd,
    Nfkc,
}

const HANGUL_S_BASE: u32 = 0xAC00;
const HANGUL_L_BASE: u32 = 0x1100;
const HANGUL_V_BASE: u32 = 0x1161;
const HANGUL_T_BASE: u32 = 0x11A7;
const HANGUL_L_COUNT: u32 = 19;
const HANGUL_V_COUNT: u32 = 21;
const HANGUL_T_COUNT: u32 = 28;
const HANGUL_N_COUNT: u32 = HANGUL_V_COUNT * HANGUL_T_COUNT;
const HANGUL_S_COUNT: u32 = HANGUL_L_COUNT * HANGUL_N_COUNT;

/// Returns the Unicode Canonical Combining Class (CCC) for combining characters.
pub fn combining_class(ch: char) -> u16 {
    let cp = ch as u32;
    match cp {
        // Devanagari Nukta & Virama
        0x093C => 7,
        0x094D | 0x09CD | 0x0A4D | 0x0ACD | 0x0B4D | 0x0BCD | 0x0C4D | 0x0CCD | 0x0D4D => 9,
        // Hebrew points
        0x05B0..=0x05BB => 10,
        0x05BC => 21,
        0x05BD => 22,
        0x05BF => 23,
        0x05C1 => 24,
        0x05C2 => 25,
        // Arabic vowel points / tashkeel
        0x064B => 27,
        0x064C => 28,
        0x064D => 29,
        0x064E => 30,
        0x064F => 31,
        0x0650 => 32,
        0x0651 => 33,
        0x0652 => 34,
        0x0670 => 35,
        // Common Combining Diacritical Marks (U+0300..U+036F)
        0x0300..=0x0314 => 230,
        0x0315 => 232,
        0x0316..=0x0319 => 220,
        0x031A => 232,
        0x031B => 216,
        0x031C..=0x0320 => 220,
        0x0321..=0x0322 => 202,
        0x0323..=0x0326 => 220,
        0x0327..=0x0328 => 202,
        0x0329..=0x0333 => 220,
        0x0334..=0x0338 => 1,
        0x0339..=0x033C => 220,
        0x033D..=0x0344 => 230,
        0x0345 => 240,
        0x0346 => 230,
        0x0347..=0x0349 => 220,
        0x034A..=0x034C => 230,
        0x034D..=0x034E => 220,
        0x0350..=0x0352 => 230,
        0x0353..=0x0356 => 220,
        0x0357 => 230,
        0x0358 => 232,
        0x0359..=0x035A => 220,
        0x035B => 230,
        0x035C => 233,
        0x035D..=0x035E => 234,
        0x035F => 233,
        0x0360..=0x0361 => 234,
        0x0362 => 233,
        0x0363..=0x036F => 230,
        // Cyrillic combining marks
        0x0483..=0x0487 => 230,
        _ => 0,
    }
}

/// Canonical decompositions used by NFD/NFC/NFKD/NFKC.
fn canonical_decomposition(ch: char) -> Option<&'static [char]> {
    match ch {
        '\u{00C0}' => Some(&['A', '\u{0300}']),
        '\u{00C1}' => Some(&['A', '\u{0301}']),
        '\u{00C2}' => Some(&['A', '\u{0302}']),
        '\u{00C3}' => Some(&['A', '\u{0303}']),
        '\u{00C4}' => Some(&['A', '\u{0308}']),
        '\u{00C5}' => Some(&['A', '\u{030A}']),
        '\u{00C7}' => Some(&['C', '\u{0327}']),
        '\u{00C8}' => Some(&['E', '\u{0300}']),
        '\u{00C9}' => Some(&['E', '\u{0301}']),
        '\u{00CA}' => Some(&['E', '\u{0302}']),
        '\u{00CB}' => Some(&['E', '\u{0308}']),
        '\u{00CC}' => Some(&['I', '\u{0300}']),
        '\u{00CD}' => Some(&['I', '\u{0301}']),
        '\u{00CE}' => Some(&['I', '\u{0302}']),
        '\u{00CF}' => Some(&['I', '\u{0308}']),
        '\u{00D1}' => Some(&['N', '\u{0303}']),
        '\u{00D2}' => Some(&['O', '\u{0300}']),
        '\u{00D3}' => Some(&['O', '\u{0301}']),
        '\u{00D4}' => Some(&['O', '\u{0302}']),
        '\u{00D5}' => Some(&['O', '\u{0303}']),
        '\u{00D6}' => Some(&['O', '\u{0308}']),
        '\u{00D9}' => Some(&['U', '\u{0300}']),
        '\u{00DA}' => Some(&['U', '\u{0301}']),
        '\u{00DB}' => Some(&['U', '\u{0302}']),
        '\u{00DC}' => Some(&['U', '\u{0308}']),
        '\u{00DD}' => Some(&['Y', '\u{0301}']),
        '\u{00E0}' => Some(&['a', '\u{0300}']),
        '\u{00E1}' => Some(&['a', '\u{0301}']),
        '\u{00E2}' => Some(&['a', '\u{0302}']),
        '\u{00E3}' => Some(&['a', '\u{0303}']),
        '\u{00E4}' => Some(&['a', '\u{0308}']),
        '\u{00E5}' => Some(&['a', '\u{030A}']),
        '\u{00E7}' => Some(&['c', '\u{0327}']),
        '\u{00E8}' => Some(&['e', '\u{0300}']),
        '\u{00E9}' => Some(&['e', '\u{0301}']),
        '\u{00EA}' => Some(&['e', '\u{0302}']),
        '\u{00EB}' => Some(&['e', '\u{0308}']),
        '\u{00EC}' => Some(&['i', '\u{0300}']),
        '\u{00ED}' => Some(&['i', '\u{0301}']),
        '\u{00EE}' => Some(&['i', '\u{0302}']),
        '\u{00EF}' => Some(&['i', '\u{0308}']),
        '\u{00F1}' => Some(&['n', '\u{0303}']),
        '\u{00F2}' => Some(&['o', '\u{0300}']),
        '\u{00F3}' => Some(&['o', '\u{0301}']),
        '\u{00F4}' => Some(&['o', '\u{0302}']),
        '\u{00F5}' => Some(&['o', '\u{0303}']),
        '\u{00F6}' => Some(&['o', '\u{0308}']),
        '\u{00F9}' => Some(&['u', '\u{0300}']),
        '\u{00FA}' => Some(&['u', '\u{0301}']),
        '\u{00FB}' => Some(&['u', '\u{0302}']),
        '\u{00FC}' => Some(&['u', '\u{0308}']),
        '\u{00FD}' => Some(&['y', '\u{0301}']),
        '\u{00FF}' => Some(&['y', '\u{0308}']),
        // Cyrillic precomposed characters
        '\u{0401}' => Some(&['\u{0415}', '\u{0308}']), // Ё
        '\u{0451}' => Some(&['\u{0435}', '\u{0308}']), // ё
        '\u{0419}' => Some(&['\u{0418}', '\u{0306}']), // Й
        '\u{0439}' => Some(&['\u{0438}', '\u{0306}']), // й
        '\u{0407}' => Some(&['\u{0406}', '\u{0308}']), // Ї
        '\u{0457}' => Some(&['\u{0456}', '\u{0308}']), // ї
        '\u{040E}' => Some(&['\u{0423}', '\u{0306}']), // Ў
        '\u{045E}' => Some(&['\u{0443}', '\u{0306}']), // ў
        // Greek monotonic tonos
        '\u{0386}' => Some(&['\u{0391}', '\u{0301}']),
        '\u{0388}' => Some(&['\u{0395}', '\u{0301}']),
        '\u{0389}' => Some(&['\u{0397}', '\u{0301}']),
        '\u{038A}' => Some(&['\u{0399}', '\u{0301}']),
        '\u{038C}' => Some(&['\u{039F}', '\u{0301}']),
        '\u{038E}' => Some(&['\u{03A5}', '\u{0301}']),
        '\u{038F}' => Some(&['\u{03A9}', '\u{0301}']),
        '\u{03AC}' => Some(&['\u{03B1}', '\u{0301}']),
        '\u{03AD}' => Some(&['\u{03B5}', '\u{0301}']),
        '\u{03AE}' => Some(&['\u{03B7}', '\u{0301}']),
        '\u{03AF}' => Some(&['\u{03B9}', '\u{0301}']),
        '\u{03CC}' => Some(&['\u{03BF}', '\u{0301}']),
        '\u{03CD}' => Some(&['\u{03C5}', '\u{0301}']),
        '\u{03CE}' => Some(&['\u{03C9}', '\u{0301}']),
        '\u{03CA}' => Some(&['\u{03B9}', '\u{0308}']),
        '\u{03CB}' => Some(&['\u{03C5}', '\u{0308}']),
        // Arabic precomposed alef/waw/yeh with hamza or madda
        '\u{0622}' => Some(&['\u{0627}', '\u{0653}']),
        '\u{0623}' => Some(&['\u{0627}', '\u{0654}']),
        '\u{0624}' => Some(&['\u{0648}', '\u{0654}']),
        '\u{0625}' => Some(&['\u{0627}', '\u{0655}']),
        '\u{0626}' => Some(&['\u{064A}', '\u{0654}']),
        '\u{06C0}' => Some(&['\u{06D5}', '\u{0654}']),
        '\u{06C2}' => Some(&['\u{06C1}', '\u{0654}']),
        // Devanagari nukta composites
        '\u{0929}' => Some(&['\u{0928}', '\u{093C}']),
        '\u{0931}' => Some(&['\u{0930}', '\u{093C}']),
        '\u{0934}' => Some(&['\u{0933}', '\u{093C}']),
        '\u{0958}' => Some(&['\u{0915}', '\u{093C}']),
        '\u{0959}' => Some(&['\u{0916}', '\u{093C}']),
        '\u{095A}' => Some(&['\u{0917}', '\u{093C}']),
        '\u{095B}' => Some(&['\u{091C}', '\u{093C}']),
        '\u{095C}' => Some(&['\u{0921}', '\u{093C}']),
        '\u{095D}' => Some(&['\u{0922}', '\u{093C}']),
        '\u{095E}' => Some(&['\u{092B}', '\u{093C}']),
        '\u{095F}' => Some(&['\u{092F}', '\u{093C}']),
        _ => None,
    }
}

/// Compatibility decompositions folded by NFKD/NFKC (fullwidth ASCII, ligatures, NBSP, Arabic presentation forms).
fn compatibility_decomposition(ch: char) -> Option<&'static [char]> {
    let cp = ch as u32;
    match ch {
        '\u{00A0}' | '\u{2007}' | '\u{202F}' | '\u{3000}' => Some(&[' ']),
        '\u{FB00}' => Some(&['f', 'f']),
        '\u{FB01}' => Some(&['f', 'i']),
        '\u{FB02}' => Some(&['f', 'l']),
        '\u{FB03}' => Some(&['f', 'f', 'i']),
        '\u{FB04}' => Some(&['f', 'f', 'l']),
        '\u{2018}' | '\u{2019}' => Some(&['\'']),
        '\u{201C}' | '\u{201D}' => Some(&['"']),
        '\u{2026}' => Some(&['.', '.', '.']),
        _ if (0xFF01..=0xFF5E).contains(&cp) => {
            // Fullwidth ASCII variants handled via fast offset in decompose_char
            None
        }
        // Common Arabic Presentation Forms-B -> canonical Arabic letters
        '\u{FE8D}' | '\u{FE8E}' => Some(&['\u{0627}']),
        '\u{FE8F}' | '\u{FE90}' | '\u{FE91}' | '\u{FE92}' => Some(&['\u{0628}']),
        '\u{FE93}' | '\u{FE94}' => Some(&['\u{0629}']),
        '\u{FE95}' | '\u{FE96}' | '\u{FE97}' | '\u{FE98}' => Some(&['\u{062A}']),
        '\u{FEAD}' | '\u{FEAE}' => Some(&['\u{0631}']),
        '\u{FEB1}' | '\u{FEB2}' | '\u{FEB3}' | '\u{FEB4}' => Some(&['\u{0633}']),
        '\u{FEE1}' | '\u{FEE2}' | '\u{FEE3}' | '\u{FEE4}' => Some(&['\u{0645}']),
        '\u{FEE5}' | '\u{FEE6}' | '\u{FEE7}' | '\u{FEE8}' => Some(&['\u{0646}']),
        '\u{FEE9}' | '\u{FEEA}' | '\u{FEEB}' | '\u{FEEC}' => Some(&['\u{0647}']),
        '\u{FEED}' | '\u{FEEE}' => Some(&['\u{0648}']),
        '\u{FEF1}' | '\u{FEF2}' | '\u{FEF3}' | '\u{FEF4}' => Some(&['\u{064A}']),
        _ => None,
    }
}

/// Primary composition lookup for pair `(starter, combining)` used in NFC/NFKC.
fn canonical_compose(a: char, b: char) -> Option<char> {
    // Hangul algorithmic composition: L + V -> LV, LV + T -> LVT
    let la = a as u32;
    let lb = b as u32;
    if (HANGUL_L_BASE..HANGUL_L_BASE + HANGUL_L_COUNT).contains(&la)
        && (HANGUL_V_BASE..HANGUL_V_BASE + HANGUL_V_COUNT).contains(&lb)
    {
        let l_idx = la - HANGUL_L_BASE;
        let v_idx = lb - HANGUL_V_BASE;
        let s = HANGUL_S_BASE + (l_idx * HANGUL_V_COUNT + v_idx) * HANGUL_T_COUNT;
        return char::from_u32(s);
    }
    if (HANGUL_S_BASE..HANGUL_S_BASE + HANGUL_S_COUNT).contains(&la)
        && (la - HANGUL_S_BASE).is_multiple_of(HANGUL_T_COUNT)
        && (HANGUL_T_BASE + 1..HANGUL_T_BASE + HANGUL_T_COUNT).contains(&lb)
    {
        return char::from_u32(la + (lb - HANGUL_T_BASE));
    }

    match (a, b) {
        ('A', '\u{0300}') => Some('\u{00C0}'),
        ('A', '\u{0301}') => Some('\u{00C1}'),
        ('A', '\u{0302}') => Some('\u{00C2}'),
        ('A', '\u{0303}') => Some('\u{00C3}'),
        ('A', '\u{0308}') => Some('\u{00C4}'),
        ('A', '\u{030A}') => Some('\u{00C5}'),
        ('C', '\u{0327}') => Some('\u{00C7}'),
        ('E', '\u{0300}') => Some('\u{00C8}'),
        ('E', '\u{0301}') => Some('\u{00C9}'),
        ('E', '\u{0302}') => Some('\u{00CA}'),
        ('E', '\u{0308}') => Some('\u{00CB}'),
        ('I', '\u{0300}') => Some('\u{00CC}'),
        ('I', '\u{0301}') => Some('\u{00CD}'),
        ('I', '\u{0302}') => Some('\u{00CE}'),
        ('I', '\u{0308}') => Some('\u{00CF}'),
        ('N', '\u{0303}') => Some('\u{00D1}'),
        ('O', '\u{0300}') => Some('\u{00D2}'),
        ('O', '\u{0301}') => Some('\u{00D3}'),
        ('O', '\u{0302}') => Some('\u{00D4}'),
        ('O', '\u{0303}') => Some('\u{00D5}'),
        ('O', '\u{0308}') => Some('\u{00D6}'),
        ('U', '\u{0300}') => Some('\u{00D9}'),
        ('U', '\u{0301}') => Some('\u{00DA}'),
        ('U', '\u{0302}') => Some('\u{00DB}'),
        ('U', '\u{0308}') => Some('\u{00DC}'),
        ('Y', '\u{0301}') => Some('\u{00DD}'),
        ('a', '\u{0300}') => Some('\u{00E0}'),
        ('a', '\u{0301}') => Some('\u{00E1}'),
        ('a', '\u{0302}') => Some('\u{00E2}'),
        ('a', '\u{0303}') => Some('\u{00E3}'),
        ('a', '\u{0308}') => Some('\u{00E4}'),
        ('a', '\u{030A}') => Some('\u{00E5}'),
        ('c', '\u{0327}') => Some('\u{00E7}'),
        ('e', '\u{0300}') => Some('\u{00E8}'),
        ('e', '\u{0301}') => Some('\u{00E9}'),
        ('e', '\u{0302}') => Some('\u{00EA}'),
        ('e', '\u{0308}') => Some('\u{00EB}'),
        ('i', '\u{0300}') => Some('\u{00EC}'),
        ('i', '\u{0301}') => Some('\u{00ED}'),
        ('i', '\u{0302}') => Some('\u{00EE}'),
        ('i', '\u{0308}') => Some('\u{00EF}'),
        ('n', '\u{0303}') => Some('\u{00F1}'),
        ('o', '\u{0300}') => Some('\u{00F2}'),
        ('o', '\u{0301}') => Some('\u{00F3}'),
        ('o', '\u{0302}') => Some('\u{00F4}'),
        ('o', '\u{0303}') => Some('\u{00F5}'),
        ('o', '\u{0308}') => Some('\u{00F6}'),
        ('u', '\u{0300}') => Some('\u{00F9}'),
        ('u', '\u{0301}') => Some('\u{00FA}'),
        ('u', '\u{0302}') => Some('\u{00FB}'),
        ('u', '\u{0308}') => Some('\u{00FC}'),
        ('y', '\u{0301}') => Some('\u{00FD}'),
        ('y', '\u{0308}') => Some('\u{00FF}'),
        ('\u{0415}', '\u{0308}') => Some('\u{0401}'),
        ('\u{0435}', '\u{0308}') => Some('\u{0451}'),
        ('\u{0418}', '\u{0306}') => Some('\u{0419}'),
        ('\u{0438}', '\u{0306}') => Some('\u{0439}'),
        ('\u{0406}', '\u{0308}') => Some('\u{0407}'),
        ('\u{0456}', '\u{0308}') => Some('\u{0457}'),
        ('\u{0391}', '\u{0301}') => Some('\u{0386}'),
        ('\u{0395}', '\u{0301}') => Some('\u{0388}'),
        ('\u{0397}', '\u{0301}') => Some('\u{0389}'),
        ('\u{0399}', '\u{0301}') => Some('\u{038A}'),
        ('\u{039F}', '\u{0301}') => Some('\u{038C}'),
        ('\u{03A5}', '\u{0301}') => Some('\u{038E}'),
        ('\u{03A9}', '\u{0301}') => Some('\u{038F}'),
        ('\u{03B1}', '\u{0301}') => Some('\u{03AC}'),
        ('\u{03B5}', '\u{0301}') => Some('\u{03AD}'),
        ('\u{03B7}', '\u{0301}') => Some('\u{03AE}'),
        ('\u{03B9}', '\u{0301}') => Some('\u{03AF}'),
        ('\u{03BF}', '\u{0301}') => Some('\u{03CC}'),
        ('\u{03C5}', '\u{0301}') => Some('\u{03CD}'),
        ('\u{03C9}', '\u{0301}') => Some('\u{03CE}'),
        ('\u{0627}', '\u{0653}') => Some('\u{0622}'),
        ('\u{0627}', '\u{0654}') => Some('\u{0623}'),
        ('\u{0648}', '\u{0654}') => Some('\u{0624}'),
        ('\u{0627}', '\u{0655}') => Some('\u{0625}'),
        ('\u{064A}', '\u{0654}') => Some('\u{0626}'),
        _ => None,
    }
}

fn decompose_char(ch: char, compatibility: bool, out: &mut Vec<char>) {
    let cp = ch as u32;
    if (HANGUL_S_BASE..HANGUL_S_BASE + HANGUL_S_COUNT).contains(&cp) {
        let s_idx = cp - HANGUL_S_BASE;
        let l = HANGUL_L_BASE + s_idx / HANGUL_N_COUNT;
        let v = HANGUL_V_BASE + (s_idx % HANGUL_N_COUNT) / HANGUL_T_COUNT;
        let t = HANGUL_T_BASE + (s_idx % HANGUL_T_COUNT);
        out.push(char::from_u32(l).unwrap());
        out.push(char::from_u32(v).unwrap());
        if t != HANGUL_T_BASE {
            out.push(char::from_u32(t).unwrap());
        }
        return;
    }

    if compatibility {
        if (0xFF01..=0xFF5E).contains(&cp) {
            if let Some(ascii) = char::from_u32(cp - 0xFEE0) {
                out.push(ascii);
                return;
            }
        }
        if let Some(seq) = compatibility_decomposition(ch) {
            for &sub in seq {
                decompose_char(sub, compatibility, out);
            }
            return;
        }
    }

    if let Some(seq) = canonical_decomposition(ch) {
        for &sub in seq {
            decompose_char(sub, compatibility, out);
        }
        return;
    }

    out.push(ch);
}

fn canonical_order(chars: &mut [char]) {
    let n = chars.len();
    for i in 1..n {
        let mut j = i;
        while j > 0 {
            let cc_prev = combining_class(chars[j - 1]);
            let cc_curr = combining_class(chars[j]);
            if cc_curr != 0 && cc_prev > cc_curr {
                chars.swap(j - 1, j);
                j -= 1;
            } else {
                break;
            }
        }
    }
}

fn compose_ordered(chars: Vec<char>) -> String {
    if chars.is_empty() {
        return String::new();
    }
    let mut out = Vec::with_capacity(chars.len());
    let mut starter_idx: Option<usize> = None;
    let mut last_cc: u16 = 0;

    for ch in chars {
        let cc = combining_class(ch);
        if let Some(s_idx) = starter_idx {
            let starter = out[s_idx];
            if (last_cc < cc || last_cc == 0)
                && let Some(composed) = canonical_compose(starter, ch)
            {
                out[s_idx] = composed;
                continue;
            }
        }
        if cc == 0 {
            starter_idx = Some(out.len());
            last_cc = 0;
        } else {
            last_cc = cc;
        }
        out.push(ch);
    }

    out.into_iter().collect()
}

/// Normalizes UTF-8 text into the requested Unicode normalization form.
pub fn normalize_text(input: &str, form: NormalizationForm) -> String {
    let compatibility = matches!(form, NormalizationForm::Nfkd | NormalizationForm::Nfkc);
    let compose = matches!(form, NormalizationForm::Nfc | NormalizationForm::Nfkc);

    let mut decomposed = Vec::with_capacity(input.len());
    for ch in input.chars() {
        // Strip BOM and soft hyphens that introduce silent tokenization mismatches.
        if ch == '\u{FEFF}' || ch == '\u{00AD}' {
            continue;
        }
        decompose_char(ch, compatibility, &mut decomposed);
    }

    canonical_order(&mut decomposed);
    if compose {
        compose_ordered(decomposed)
    } else {
        decomposed.into_iter().collect()
    }
}

/// Applies ManyTongues script-aware normalization policy (NFKC for Latin/Cyrillic,
/// NFC with ZWJ/ZWNJ preservation for Indic/Arabic/Greek scripts, and whitespace cleanup).
pub fn normalize_for_script(input: &str, script: ScriptCode) -> String {
    let form = match script {
        ScriptCode::Latn | ScriptCode::Cyrl => NormalizationForm::Nfkc,
        _ => NormalizationForm::Nfc,
    };
    let mut normalized = normalize_text(input, form);

    // Normalize Persian/Arabic Kaf & Yeh variants when in Arabic script while preserving ZWNJ.
    if script == ScriptCode::Arab {
        normalized = normalized
            .replace('\u{0643}', "\u{06A9}") // only when Persian? Wait: keep standard NFC for arb vs pes!
            ;
        // Revert generic Kaf replacement to preserve Arabic orthography; strip only tatweel kashida U+0640.
        normalized = normalize_text(input, form).replace('\u{0640}', "");
    }

    collapse_redundant_spaces(&normalized)
}

fn collapse_redundant_spaces(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_space = false;
    for ch in text.trim().chars() {
        if ch == '\n' || ch == '\r' || ch == '\t' {
            if ch == '\n' {
                if out.ends_with(' ') {
                    out.pop();
                }
                out.push('\n');
                prev_space = false;
            } else if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    out
}
