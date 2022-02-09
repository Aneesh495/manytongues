//! Multilingual rule-based suffix & stem decomposition tables across
//! Romance, Germanic, Slavic, Turkic, and Indo-Aryan launch languages.

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MorphStemResult {
    pub original: String,
    pub stem: String,
    pub stripped_suffix: Option<String>,
    pub language: LanguageId,
}

fn suffix_inventory(iso: &str) -> &'static [&'static str] {
    match iso {
        "eng" => &[
            "ization", "ational", "fulness", "ousness", "iveness", "ements", "ments", "ation",
            "ability", "ibility", "ingly", "edly", "ing", "ers", "ies", "ied", "ed", "ly", "es",
            "s",
        ],
        "fra" => &[
            "issement", "issements", "ation", "ations", "ement", "ements", "eusement", "ateurs",
            "ateur", "atrice", "iques", "ique", "aient", "erait", "eront", "ions", "iez", "ons",
            "ent", "ée", "és", "ées", "es", "s",
        ],
        "spa" => &[
            "amiento", "imientos", "imiento", "aciones", "ación", "adores", "ador", "mente",
            "idades", "idad", "iendo", "ando", "aban", "aron", "emos", "áis", "ian", "es", "s",
        ],
        "deu" => &[
            "ungen", "heiten", "keiten", "schaft", "keiten", "lich", "keit", "heit", "ung", "chen",
            "lein", "ern", "est", "end", "ten", "en", "er", "es", "em", "st", "e", "n", "s",
        ],
        "por" => &[
            "amento", "amentos", "imento", "imentos", "ações", "ação", "mente", "idade", "idades",
            "ando", "endo", "indo", "amos", "aram", "es", "s",
        ],
        "ita" => &[
            "azione", "azioni", "mente", "mento", "menti", "ezza", "ità", "ando", "endo", "iamo",
            "avano", "ono", "ano", "re", "i", "e", "a", "o",
        ],
        "nld" => &[
            "heden", "heid", "ingen", "ing", "lijk", "baar", "loos", "acht", "ende", "den", "ten",
            "en", "de", "te", "s",
        ],
        "pol" => &[
            "ością", "ości", "ość", "anie", "enie", "owie", "ami", "ach", "ego", "emu", "ymi", "ów",
            "ów", "ny", "na", "ne", "cy", "ie", "y", "i", "a", "e", "u",
        ],
        "tur" => &[
            "lerini", "ların", "leri", "ları", "ler", "lar", "yor", "miş", "muş", "dır", "dir",
            "dan", "den", "tan", "ten", "de", "da", "te", "ta", "in", "ın", "un", "ün", "i", "ı",
        ],
        "rus" => &[
            "остями", "ость", "ение", "ание", "аться", "яться", "ться", "овать", "евать", "ими",
            "ыми", "ого", "его", "ому", "ему", "ами", "ями", "ах", "ях", "ой", "ей", "ий", "ый",
            "ая", "ое", "ые", "ов", "ев", "ут", "ют", "ат", "ят", "ет", "ит", "а", "у", "ы", "и",
            "е", "о",
        ],
        "ukr" => &[
            "остями", "ість", "ення", "ання", "тися", "увати", "ювати", "ими", "ого", "ому",
            "ами", "ями", "ах", "ях", "ої", "ій", "ий", "ая", "оє", "ів", "їв", "уть", "ють",
            "ать", "ять", "е", "и", "і", "а", "у", "о",
        ],
        "hin" => &[
            "ियों", "ियाँ", "वाला", "वाली", "वाले", "ता", "ती", "ते", "ना", "नी", "ने", "कर",
            "ों", "ओं", "ें", "ी", "े", "ा",
        ],
        "ell" => &[
            "ότητας", "ότητα", "ονται", "ουμε", "ετε", "ουν", "εις", "ει", "ων", "ους", "ας", "ες",
            "ος", "ον", "ης", "η", "α", "ο", "ω",
        ],
        _ => &[],
    }
}

/// Lightly strips productive inflectional/derivational suffixes for `lang` while preserving
/// at least 3 leading characters in the root stem.
pub fn stem_word_multilingual(word: &str, lang: &LanguageId) -> MorphStemResult {
    let lower = word.trim().to_lowercase();
    let char_count = lower.chars().count();
    let sufs = suffix_inventory(lang.iso639_3());
    for &suf in sufs {
        let suf_chars = suf.chars().count();
        if char_count >= suf_chars + 3 && lower.ends_with(suf) {
            let keep = char_count - suf_chars;
            let stem: String = lower.chars().take(keep).collect();
            return MorphStemResult {
                original: word.to_string(),
                stem,
                stripped_suffix: Some(suf.to_string()),
                language: lang.clone(),
            };
        }
    }
    MorphStemResult {
        original: word.to_string(),
        stem: lower,
        stripped_suffix: None,
        language: lang.clone(),
    }
}

/// Extracts normalized stem tokens across content words (`>= 3` chars) in `text`.
pub fn extract_content_stems(text: &str, lang: &LanguageId) -> Vec<MorphStemResult> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 3)
        .map(|w| stem_word_multilingual(w, lang))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decomposes_stems_across_multi_family_languages() {
        let fra = LanguageId::parse("fra_Latn").unwrap();
        let st_fr = stem_word_multilingual("latences", &fra);
        assert!(st_fr.stripped_suffix.is_some());

        let deu = LanguageId::parse("deu_Latn").unwrap();
        let st_de = stem_word_multilingual("Verteilungen", &deu);
        assert_eq!(st_de.stem, "verteil");

        let rus = LanguageId::parse("rus_Cyrl").unwrap();
        let st_ru = stem_word_multilingual("документов", &rus);
        assert_eq!(st_ru.stem, "документ");

        let tur = LanguageId::parse("tur_Latn").unwrap();
        let st_tr = stem_word_multilingual("bölümleri", &tur);
        assert_eq!(st_tr.stem, "bölüm");
    }
}
