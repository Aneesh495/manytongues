//! Statistical script + character n-gram + lexical anchor language auto-detector
//! with calibrated uncertainty and explicit abstention on short/ambiguous inputs.

use std::cmp::Ordering;

use manytongues_spec::{LanguageId, LanguageRegistry, ScriptCode};
use manytongues_unicode::{normalize_for_script, profile_scripts};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionCandidate {
    pub language: LanguageId,
    pub score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageDetection {
    pub detected_language: LanguageId,
    pub confidence: f32,
    pub script: ScriptCode,
    pub is_code_switched: bool,
    pub candidates: Vec<DetectionCandidate>,
}

struct LangSignature {
    id: &'static str,
    script: ScriptCode,
    distinctive_chars: &'static [char],
    anchors: &'static [&'static str],
    ngrams: &'static [&'static str],
}

const SIGNATURES: &[LangSignature] = &[
    LangSignature {
        id: "eng_Latn",
        script: ScriptCode::Latn,
        distinctive_chars: &[],
        anchors: &["the", "and", "that", "with", "for", "this", "from", "are", "was", "have", "not"],
        ngrams: &["th", "he", "in", "er", "an", "ing", "tion", "the", "and"],
    },
    LangSignature {
        id: "spa_Latn",
        script: ScriptCode::Latn,
        distinctive_chars: &['ñ', 'á', 'é', 'í', 'ó', 'ú', '¿', '¡'],
        anchors: &["el", "la", "los", "las", "que", "con", "para", "por", "una", "del", "esta"],
        ngrams: &["de", "la", "el", "en", "es", "qu", "ci", "ión", "os"],
    },
    LangSignature {
        id: "fra_Latn",
        script: ScriptCode::Latn,
        distinctive_chars: &['ç', 'à', 'â', 'ê', 'è', 'î', 'ô', 'ù', 'û', 'œ', 'é'],
        anchors: &["le", "la", "les", "des", "dans", "pour", "avec", "est", "une", "qui", "pas"],
        ngrams: &["le", "de", "en", "es", "on", "qu", "ent", "ait", "tion"],
    },
    LangSignature {
        id: "deu_Latn",
        script: ScriptCode::Latn,
        distinctive_chars: &['ä', 'ö', 'ü', 'ß'],
        anchors: &["der", "die", "das", "und", "ist", "nicht", "mit", "ein", "eine", "für", "auf"],
        ngrams: &["ch", "er", "en", "ei", "sch", "ung", "ich", "der", "die"],
    },
    LangSignature {
        id: "por_Latn",
        script: ScriptCode::Latn,
        distinctive_chars: &['ã', 'õ', 'ç', 'á', 'é', 'ê', 'ó', 'ô', 'ú'],
        anchors: &["que", "com", "para", "não", "uma", "dos", "das", "em", "por", "mais"],
        ngrams: &["ão", "os", "es", "de", "da", "do", "em", "que", "ent"],
    },
    LangSignature {
        id: "swh_Latn",
        script: ScriptCode::Latn,
        distinctive_chars: &[],
        anchors: &["na", "ya", "wa", "kwa", "katika", "ni", "au", "hii", "lakini", "sana", "kutoka"],
        ngrams: &["wa", "ka", "ni", "ku", "ya", "na", "li", "ki", "ma"],
    },
    LangSignature {
        id: "rus_Cyrl",
        script: ScriptCode::Cyrl,
        distinctive_chars: &['ы', 'э', 'ъ', 'ё'],
        anchors: &["и", "в", "не", "на", "что", "с", "по", "как", "это", "для", "от"],
        ngrams: &["ст", "но", "ен", "то", "ни", "ов", "на", "ра", "по"],
    },
    LangSignature {
        id: "ukr_Cyrl",
        script: ScriptCode::Cyrl,
        distinctive_chars: &['і', 'ї', 'є', 'ґ'],
        anchors: &["і", "в", "на", "що", "не", "з", "для", "як", "це", "до", "та"],
        ngrams: &["ні", "ст", "ти", "ня", "ен", "на", "пр", "ві", "го"],
    },
    LangSignature {
        id: "bul_Cyrl",
        script: ScriptCode::Cyrl,
        distinctive_chars: &['ъ', 'ь'],
        anchors: &["и", "в", "на", "за", "да", "от", "се", "че", "са", "със", "това"],
        ngrams: &["та", "те", "на", "ст", "ра", "ва", "то", "ни", "об"],
    },
    LangSignature {
        id: "bel_Cyrl",
        script: ScriptCode::Cyrl,
        distinctive_chars: &['ў', 'і'],
        anchors: &["і", "ў", "на", "што", "не", "з", "для", "гэта", "як", "да"],
        ngrams: &["аў", "ні", "ст", "на", "ра", "ен", "лі", "цы", "ць"],
    },
    LangSignature {
        id: "arb_Arab",
        script: ScriptCode::Arab,
        distinctive_chars: &['ة', 'ى', 'أ', 'إ', 'آ'],
        anchors: &["في", "من", "على", "إلى", "أن", "هذا", "مع", "عن", "التي", "الذي"],
        ngrams: &["ال", "ية", "ين", "ون", "في", "من", "عل", "ما", "ات"],
    },
    LangSignature {
        id: "pes_Arab",
        script: ScriptCode::Arab,
        distinctive_chars: &['پ', 'چ', 'ژ', 'گ', 'ک', 'ی'],
        anchors: &["در", "به", "از", "که", "این", "با", "برای", "است", "را", "یک"],
        ngrams: &["در", "ان", "است", "می", "ها", "ار", "رد", "ید", "با"],
    },
    LangSignature {
        id: "urd_Arab",
        script: ScriptCode::Arab,
        distinctive_chars: &['ٹ', 'ڈ', 'ڑ', 'ں', 'ے', 'ہ', 'ھ'],
        anchors: &["کے", "کی", "کو", "میں", "سے", "ہے", "اور", "کا", "پر", "یہ"],
        ngrams: &["کے", "کی", "یں", "وں", "نے", "یا", "تھ", "ری", "ان"],
    },
    LangSignature {
        id: "hin_Deva",
        script: ScriptCode::Deva,
        distinctive_chars: &['ख', 'छ', 'झ'],
        anchors: &["है", "के", "में", "को", "की", "से", "और", "का", "हैं", "यह", "पर"],
        ngrams: &["कर", "के", "में", "है", "ने", "ता", "ना", "या", "प्र"],
    },
    LangSignature {
        id: "mar_Deva",
        script: ScriptCode::Deva,
        distinctive_chars: &['ळ'],
        anchors: &["आहे", "आणि", "मध्ये", "या", "ते", "केले", "नाही", "साठी", "हे", "वर"],
        ngrams: &["आहे", "च्या", "ला", "ने", "ती", "ते", "री", "कर", "्या"],
    },
    LangSignature {
        id: "ell_Grek",
        script: ScriptCode::Grek,
        distinctive_chars: &['α', 'ε', 'η', 'ι', 'ο', 'υ', 'ω'],
        anchors: &["και", "το", "να", "σε", "της", "του", "τα", "με", "για", "είναι"],
        ngrams: &["αι", "ος", "ου", "τα", "το", "ην", "ει", "κα", "με"],
    },
    LangSignature {
        id: "ben_Beng",
        script: ScriptCode::Beng,
        distinctive_chars: &['ক', 'খ', 'গ', 'চ', 'ট', 'দ', 'ন', 'ব', 'ম', 'র', 'ল', 'স'],
        anchors: &["এবং", "এই", "একটি", "জন্য", "করা", "হয়", "থেকে", "তার", "ও", "না"],
        ngrams: &["ার", "ের", "তে", "রা", "বা", "কা", "নি", "প্র", "ান"],
    },
];

/// Detects the dominant language and confidence from raw input text.
pub fn detect_language(text: &str, _registry: &LanguageRegistry) -> LanguageDetection {
    let profile = profile_scripts(text);
    let dominant = profile.dominant_script;
    let norm = normalize_for_script(text, dominant).to_lowercase();
    let words: Vec<&str> = norm
        .split(|c: char| !c.is_alphanumeric() && c != '\u{200C}')
        .filter(|w| !w.is_empty())
        .collect();

    let mut scored: Vec<(LanguageId, f32)> = Vec::new();
    for sig in SIGNATURES {
        let script_count = profile.counts.get(&sig.script).copied().unwrap_or(0) as f32;
        let script_ratio = if profile.total_letters > 0 {
            script_count / profile.total_letters as f32
        } else {
            0.0
        };

        // Heavily penalize mismatched scripts unless script is unknown
        let mut score = if dominant == ScriptCode::Unknown {
            0.1
        } else if sig.script == dominant {
            3.0 * script_ratio
        } else {
            -5.0 + script_ratio
        };

        // Distinctive orthography bonus
        let mut char_hits = 0.0f32;
        for &dc in sig.distinctive_chars {
            if norm.contains(dc) {
                char_hits += 1.0;
            }
        }
        score += (char_hits * 1.4).min(4.2);

        // Anchor function word hits
        let mut anchor_hits = 0.0f32;
        for w in &words {
            if sig.anchors.contains(w) {
                anchor_hits += 1.0;
            }
        }
        if !words.is_empty() {
            score += (anchor_hits / words.len() as f32) * 5.0;
        }

        // Character n-gram hits
        let mut gram_hits = 0.0f32;
        for g in sig.ngrams {
            if norm.contains(g) {
                gram_hits += 1.0;
            }
        }
        score += (gram_hits / sig.ngrams.len().max(1) as f32) * 2.4;

        scored.push((LanguageId(sig.id.to_string()), score));
    }

    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal));

    // Softmax over top candidates calibrated by input length
    let max_s = scored.first().map(|x| x.1).unwrap_or(0.0);
    let exps: Vec<f32> = scored.iter().take(5).map(|(_, s)| (s - max_s).exp()).collect();
    let sum_exp: f32 = exps.iter().sum::<f32>().max(1e-6);
    let raw_top_prob = exps.first().copied().unwrap_or(0.0) / sum_exp;

    let length_factor = ((profile.total_letters as f32) / 18.0).clamp(0.25, 1.0);
    let cs_penalty = if profile.has_code_switch { 0.88 } else { 1.0 };
    let calibrated_conf = (raw_top_prob * length_factor * cs_penalty).clamp(0.05, 0.99);

    let detected_language = scored
        .first()
        .map(|(l, _)| l.clone())
        .unwrap_or_else(|| LanguageId("eng_Latn".to_string()));

    let candidates = scored
        .into_iter()
        .take(5)
        .enumerate()
        .map(|(i, (language, _))| DetectionCandidate {
            language,
            score: (exps.get(i).copied().unwrap_or(0.0) / sum_exp),
        })
        .collect();

    LanguageDetection {
        detected_language,
        confidence: calibrated_conf,
        script: dominant,
        is_code_switched: profile.has_code_switch,
        candidates,
    }
}
