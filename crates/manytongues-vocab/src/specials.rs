//! Reserved control tokens, language/script/style/domain tags, and 256 byte-fallback tokens.

use std::collections::HashMap;

use manytongues_spec::{DomainHint, LanguageRegistry, ScriptCode, StyleHint};
use serde::{Deserialize, Serialize};

/// Whitespace meta-symbol matching SentencePiece (`U+2581`).
pub const SPIECE_UNDERLINE: char = '\u{2581}';

/// Offset where `<0x00>..=<0xFF>` byte fallback tokens begin in standard layouts.
pub const SPECIAL_BYTE_OFFSET: usize = 4;

/// Stable numeric IDs for core special symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpecialIds {
    pub pad_id: u32,
    pub bos_id: u32,
    pub eos_id: u32,
    pub unk_id: u32,
    pub cs_start_id: u32,
    pub cs_end_id: u32,
}

/// Complete registry of reserved non-splittable control symbols and byte-fallback tokens.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlTokenSet {
    pub ordered_tokens: Vec<String>,
    pub token_to_id: HashMap<String, u32>,
    pub special_ids: SpecialIds,
}

impl ControlTokenSet {
    /// Builds the canonical control vocabulary from a LanguageRegistry.
    pub fn from_registry(registry: &LanguageRegistry) -> Self {
        let mut tokens = vec![
            "<pad>".to_string(),
            "<bos>".to_string(),
            "<eos>".to_string(),
            "<unk>".to_string(),
            "<cs:start>".to_string(),
            "<cs:end>".to_string(),
        ];

        // 256 byte fallback tokens so unseen scripts never collapse to <unk>.
        for b in 0u16..=255u16 {
            tokens.push(format!("<0x{b:02X}>"));
        }

        // Language tags for every registered language (including reserved unseen trajectories).
        for lang_id in registry.languages.keys() {
            tokens.push(format!("<lang:{lang_id}>"));
        }

        // Script tags
        for sc in [
            ScriptCode::Latn,
            ScriptCode::Cyrl,
            ScriptCode::Arab,
            ScriptCode::Deva,
            ScriptCode::Grek,
            ScriptCode::Beng,
            ScriptCode::Hebr,
            ScriptCode::Hani,
            ScriptCode::Hang,
            ScriptCode::Unknown,
        ] {
            tokens.push(format!("<script:{}>", sc.as_str()));
        }

        // Style & domain tags
        for st in [
            StyleHint::Neutral,
            StyleHint::Formal,
            StyleHint::Informal,
            StyleHint::Technical,
            StyleHint::Concise,
        ] {
            tokens.push(st.control_token().to_string());
        }
        for dom in [
            DomainHint::General,
            DomainHint::Conversational,
            DomainHint::Encyclopedic,
            DomainHint::Technical,
            DomainHint::ProductNote,
            DomainHint::LegalCompliance,
        ] {
            tokens.push(dom.control_token().to_string());
        }

        // Placeholder slot tokens (0..16) so numbers/brands can pass through intact
        for prefix in ["NUM", "UNIT", "BRAND", "URL", "EMAIL", "CODE", "TERM"] {
            for idx in 0..8 {
                tokens.push(format!("⟦{prefix}:{idx}⟧"));
            }
        }

        let mut token_to_id = HashMap::with_capacity(tokens.len());
        for (i, tok) in tokens.iter().enumerate() {
            token_to_id.insert(tok.clone(), i as u32);
        }

        let special_ids = SpecialIds {
            pad_id: 0,
            bos_id: 1,
            eos_id: 2,
            unk_id: 3,
            cs_start_id: 4,
            cs_end_id: 5,
        };

        Self {
            ordered_tokens: tokens,
            token_to_id,
            special_ids,
        }
    }

    /// Formats the byte fallback token string for a raw byte.
    pub fn byte_token(byte: u8) -> String {
        format!("<0x{byte:02X}>")
    }

    /// Parses `<0xXX>` back into a raw byte if valid.
    pub fn parse_byte_token(tok: &str) -> Option<u8> {
        let hex_part = tok.strip_prefix("<0x")?.strip_suffix('>')?;
        if hex_part.len() != 2 {
            return None;
        }
        u8::from_str_radix(hex_part, 16).ok()
    }
}
