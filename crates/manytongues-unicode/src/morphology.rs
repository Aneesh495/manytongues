//! Lightweight multilingual morphological analyzer supporting German compound
//! splitting, Romance/Slavic/English suffix lemmatization, and Devanagari postposition checks.

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MorphAnalysis {
    pub surface: String,
    pub stem: String,
    pub sub_parts: Vec<String>,
    pub detected_affix: Option<String>,
}

const GERMAN_LINKERS: &[&str] = &["s", "es", "en", "n", "er", "e"];
const GERMAN_BASES: &[&str] = &[
    "arbeit", "bank", "bau", "berg", "bild", "buch", "daten", "druck", "energie", "fahrt",
    "fehler", "feld", "fenster", "feuer", "flug", "fluss", "frage", "geld", "gericht",
    "gesetz", "gruppe", "hand", "haus", "holz", "jahr", "kampf", "karte", "kauf", "kern",
    "kind", "kirche", "klasse", "kopf", "kosten", "kraft", "kreis", "krieg", "kunde",
    "land", "lauf", "leben", "licht", "luft", "macht", "mann", "markt", "maschine", "meer",
    "modell", "motor", "nacht", "name", "netz", "ort", "papier", "plan", "platz", "preis",
    "punkt", "rat", "raum", "recht", "rede", "reise", "ring", "rohr", "rolle", "satz",
    "schiff", "schlag", "schluss", "schnitt", "schule", "schutz", "seite", "sicherheit",
    "sinn", "spannung", "speicher", "spiel", "sprache", "stadt", "stand", "stark", "stelle",
    "steuer", "stoff", "strasse", "strom", "stunde", "system", "tag", "teil", "temperatur",
    "test", "text", "tiefe", "tisch", "ton", "traeger", "turm", "uhr", "verkehr", "vertrag",
    "volk", "wagen", "wald", "wand", "wasser", "weg", "welt", "werk", "wert", "wetter",
    "wind", "winkel", "wort", "zahl", "zeichen", "zeit", "zentrum", "ziel", "zug", "zustand",
];

/// Splits compound German nouns using known lexical roots and linking morphemes (`Fugenlaute`).
pub fn split_german_compound(word: &str) -> Vec<String> {
    let lower = word.to_lowercase();
    if lower.chars().count() < 7 {
        return vec![lower];
    }
    for &head in GERMAN_BASES {
        if !lower.starts_with(head) || lower.len() == head.len() {
            continue;
        }
        let rest = &lower[head.len()..];
        if GERMAN_BASES.iter().any(|&tail| rest == tail) {
            return vec![head.to_string(), rest.to_string()];
        }
        for &linker in GERMAN_LINKERS {
            if let Some(after_linker) = rest.strip_prefix(linker)
                && after_linker.len() >= 3
                && GERMAN_BASES.iter().any(|&tail| after_linker == tail || after_linker.starts_with(tail))
            {
                return vec![head.to_string(), after_linker.to_string()];
            }
        }
    }
    vec![lower]
}

/// Analyzes surface morphology (stem, compounds, suffix) for lexicon & alignment scoring.
pub fn analyze_word_morphology(word: &str, lang: &LanguageId) -> MorphAnalysis {
    let lower = word.trim().to_lowercase();
    if lang.iso639_3() == "deu" {
        let parts = split_german_compound(&lower);
        if parts.len() > 1 {
            return MorphAnalysis {
                surface: word.to_string(),
                stem: parts.last().cloned().unwrap_or_else(|| lower.clone()),
                sub_parts: parts,
                detected_affix: Some("compound".to_string()),
            };
        }
    }

    let suffixes: &[&str] = match lang.iso639_3() {
        "eng" => &["ization", "ational", "fulness", "ousness", "iveness", "ments", "tions", "ingly", "edly", "ment", "tion", "ness", "able", "ible", "ing", "ies", "ied", "ed", "es", "ly", "s"],
        "spa" | "por" => &["aciones", "amientos", "imiento", "aciones", "mente", "idad", "ción", "sión", "ando", "iendo", "ados", "adas", "es", "os", "as", "s"],
        "fra" => &["issements", "ations", "ement", "ation", "ments", "euses", "eaux", "aient", "ions", "ant", "ées", "es", "s"],
        "deu" => &["ungen", "keiten", "schaft", "lichen", "isch", "ung", "keit", "heit", "ern", "en", "er", "es", "e"],
        "rus" | "ukr" | "bul" => &["остями", "ами", "ями", "ость", "ение", "ать", "ять", "ить", "ого", "ему", "ими", "ыми", "ов", "ев", "ий", "ая", "ое", "ые", "ом", "ам", "ах", "а", "у", "е", "и", "ы"],
        "hin" | "mar" => &["ियाँ", "ियों", "ाओं", "वाला", "वाले", "वाली", "कर", "ता", "ती", "ते", "ने", "ों", "ें", "ां"],
        _ => &[],
    };

    for &suf in suffixes {
        if let Some(stem) = lower.strip_suffix(suf)
            && stem.chars().count() >= 3
        {
            return MorphAnalysis {
                surface: word.to_string(),
                stem: stem.to_string(),
                sub_parts: vec![stem.to_string(), suf.to_string()],
                detected_affix: Some(suf.to_string()),
            };
        }
    }

    MorphAnalysis {
        surface: word.to_string(),
        stem: lower.clone(),
        sub_parts: vec![lower],
        detected_affix: None,
    }
}
