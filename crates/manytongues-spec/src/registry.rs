//! Versioned language IDs, writing systems, transliteration policies, and extensible registry.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{ErrorCode, ManyTonguesError, Result};

/// Registry schema version embedded in serialized manifests and capability matrices.
pub const REGISTRY_SCHEMA_VERSION: &str = "manytongues.registry.v1";

/// Canonical ISO 15924 script codes modeled explicitly by ManyTongues.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ScriptCode {
    Latn,
    Cyrl,
    Arab,
    Deva,
    Grek,
    Beng,
    Hebr,
    Hani,
    Hang,
    Kana,
    Hira,
    Unknown,
}

impl ScriptCode {
    /// Parses a 4-letter ISO 15924 script code.
    pub fn from_iso15924(code: &str) -> Result<Self> {
        match code.trim() {
            "Latn" => Ok(Self::Latn),
            "Cyrl" => Ok(Self::Cyrl),
            "Arab" => Ok(Self::Arab),
            "Deva" => Ok(Self::Deva),
            "Grek" => Ok(Self::Grek),
            "Beng" => Ok(Self::Beng),
            "Hebr" => Ok(Self::Hebr),
            "Hani" => Ok(Self::Hani),
            "Hang" => Ok(Self::Hang),
            "Kana" => Ok(Self::Kana),
            "Hira" => Ok(Self::Hira),
            _ => Err(ManyTonguesError::new(
                ErrorCode::UnsupportedScript,
                format!("Unrecognized ISO 15924 script code '{code}'"),
            )),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Latn => "Latn",
            Self::Cyrl => "Cyrl",
            Self::Arab => "Arab",
            Self::Deva => "Deva",
            Self::Grek => "Grek",
            Self::Beng => "Beng",
            Self::Hebr => "Hebr",
            Self::Hani => "Hani",
            Self::Hang => "Hang",
            Self::Kana => "Kana",
            Self::Hira => "Hira",
            Self::Unknown => "Zyyy",
        }
    }

    /// Returns the default text directionality for the script.
    pub fn direction(self) -> ScriptDirection {
        match self {
            Self::Arab | Self::Hebr => ScriptDirection::RightToLeft,
            _ => ScriptDirection::LeftToRight,
        }
    }

    /// Returns true if the script is one of the trained launch writing systems.
    pub fn is_launch_supported(self) -> bool {
        matches!(
            self,
            Self::Latn | Self::Cyrl | Self::Arab | Self::Deva | Self::Grek
        )
    }
}

impl fmt::Display for ScriptCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Text layout directionality.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScriptDirection {
    LeftToRight,
    RightToLeft,
}

/// Policy controlling how ManyTongues handles script transliteration on output or fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransliterationPolicy {
    /// Never transliterate; keep native target orthography.
    Never,
    /// Transliterate only when target script falls outside validated output support.
    FallbackOnly,
    /// Emit native target text plus Latinized transliteration sidecar.
    DualDisplay,
    /// Force conversion into target script when compatible mapping exists.
    ForceTargetScript,
}

/// Resource availability trajectory used for temperature sampling and reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceTrajectory {
    HighResource,
    MediumResource,
    LowResource,
    ReservedUnseen,
}

/// Detailed profile of a writing system.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScriptProfile {
    pub code: ScriptCode,
    pub name: String,
    pub direction: ScriptDirection,
    pub uses_ascii_spaces: bool,
    pub has_case_distinction: bool,
    pub normalization_form: String,
    pub supports_romanization: bool,
}

/// Canonical versioned language identifier combining ISO 639-3 and ISO 15924 script.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LanguageId(pub String);

impl LanguageId {
    /// Validates and constructs a canonical `<iso639-3>_<Script>` identifier.
    pub fn parse(raw: &str) -> Result<Self> {
        let trimmed = raw.trim();
        let Some((lang, script)) = trimmed.split_once('_') else {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidLanguageId,
                format!("Language ID '{raw}' must follow <iso639_3>_<Script> format (e.g., eng_Latn)"),
            ));
        };
        if lang.len() != 3 || !lang.chars().all(|c| c.is_ascii_lowercase()) {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidLanguageId,
                format!("Language subtag '{lang}' must be 3 lowercase ASCII letters"),
            ));
        }
        let _ = ScriptCode::from_iso15924(script)?;
        Ok(Self(format!("{lang}_{script}")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn iso639_3(&self) -> &str {
        self.0.split('_').next().unwrap_or(&self.0)
    }

    pub fn script(&self) -> ScriptCode {
        let s = self.0.split('_').nth(1).unwrap_or("Zyyy");
        ScriptCode::from_iso15924(s).unwrap_or(ScriptCode::Unknown)
    }
}

impl fmt::Display for LanguageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Metadata record for a language registered in ManyTongues.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LanguageDescriptor {
    pub id: LanguageId,
    pub version: u32,
    pub iso639_1: Option<String>,
    pub name: String,
    pub native_name: String,
    pub family: String,
    pub script: ScriptCode,
    pub trajectory: ResourceTrajectory,
    pub transliteration_default: TransliterationPolicy,
    pub enabled_for_training: bool,
    pub enabled_for_inference: bool,
    pub hub_pivot: Option<LanguageId>,
}

/// Versioned registry of scripts and languages supporting dynamic extension.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageRegistry {
    pub schema_version: String,
    pub registry_revision: u32,
    pub scripts: BTreeMap<ScriptCode, ScriptProfile>,
    pub languages: BTreeMap<String, LanguageDescriptor>,
    pub aliases: HashMap<String, String>,
}

impl Default for LanguageRegistry {
    fn default() -> Self {
        Self::launch_default()
    }
}

impl LanguageRegistry {
    /// Builds the default 14-language, 5-script launch profile plus 3 reserved unseen trajectories.
    pub fn launch_default() -> Self {
        let mut scripts = BTreeMap::new();
        for (code, name, dir, spaces, cased, norm, rom) in [
            (ScriptCode::Latn, "Latin", ScriptDirection::LeftToRight, true, true, "NFKC", false),
            (ScriptCode::Cyrl, "Cyrillic", ScriptDirection::LeftToRight, true, true, "NFKC", true),
            (ScriptCode::Arab, "Arabic", ScriptDirection::RightToLeft, true, false, "NFC", true),
            (ScriptCode::Deva, "Devanagari", ScriptDirection::LeftToRight, true, false, "NFC", true),
            (ScriptCode::Grek, "Greek", ScriptDirection::LeftToRight, true, true, "NFC", true),
            (ScriptCode::Beng, "Bengali", ScriptDirection::LeftToRight, true, false, "NFC", false),
        ] {
            scripts.insert(
                code,
                ScriptProfile {
                    code,
                    name: name.to_string(),
                    direction: dir,
                    uses_ascii_spaces: spaces,
                    has_case_distinction: cased,
                    normalization_form: norm.to_string(),
                    supports_romanization: rom,
                },
            );
        }

        let mut reg = Self {
            schema_version: REGISTRY_SCHEMA_VERSION.to_string(),
            registry_revision: 1,
            scripts,
            languages: BTreeMap::new(),
            aliases: HashMap::new(),
        };

        let entries = [
            ("eng_Latn", Some("en"), "English", "English", "Indo-European/Germanic", ScriptCode::Latn, ResourceTrajectory::HighResource, true, true, None),
            ("spa_Latn", Some("es"), "Spanish", "Español", "Indo-European/Romance", ScriptCode::Latn, ResourceTrajectory::HighResource, true, true, Some("eng_Latn")),
            ("fra_Latn", Some("fr"), "French", "Français", "Indo-European/Romance", ScriptCode::Latn, ResourceTrajectory::HighResource, true, true, Some("eng_Latn")),
            ("deu_Latn", Some("de"), "German", "Deutsch", "Indo-European/Germanic", ScriptCode::Latn, ResourceTrajectory::HighResource, true, true, Some("eng_Latn")),
            ("por_Latn", Some("pt"), "Portuguese", "Português", "Indo-European/Romance", ScriptCode::Latn, ResourceTrajectory::MediumResource, true, true, Some("eng_Latn")),
            ("rus_Cyrl", Some("ru"), "Russian", "Русский", "Indo-European/Slavic", ScriptCode::Cyrl, ResourceTrajectory::HighResource, true, true, Some("eng_Latn")),
            ("ukr_Cyrl", Some("uk"), "Ukrainian", "Українська", "Indo-European/Slavic", ScriptCode::Cyrl, ResourceTrajectory::MediumResource, true, true, Some("eng_Latn")),
            ("bul_Cyrl", Some("bg"), "Bulgarian", "Български", "Indo-European/Slavic", ScriptCode::Cyrl, ResourceTrajectory::LowResource, true, true, Some("eng_Latn")),
            ("arb_Arab", Some("ar"), "Arabic", "العربية", "Afro-Asiatic/Semitic", ScriptCode::Arab, ResourceTrajectory::MediumResource, true, true, Some("eng_Latn")),
            ("pes_Arab", Some("fa"), "Persian", "فارسی", "Indo-European/Iranian", ScriptCode::Arab, ResourceTrajectory::LowResource, true, true, Some("eng_Latn")),
            ("hin_Deva", Some("hi"), "Hindi", "हिन्दी", "Indo-European/Indo-Aryan", ScriptCode::Deva, ResourceTrajectory::MediumResource, true, true, Some("eng_Latn")),
            ("mar_Deva", Some("mr"), "Marathi", "मराठी", "Indo-European/Indo-Aryan", ScriptCode::Deva, ResourceTrajectory::LowResource, true, true, Some("eng_Latn")),
            ("ell_Grek", Some("el"), "Greek", "Ελληνικά", "Indo-European/Hellenic", ScriptCode::Grek, ResourceTrajectory::MediumResource, true, true, Some("eng_Latn")),
            ("swh_Latn", Some("sw"), "Swahili", "Kiswahili", "Niger-Congo/Bantu", ScriptCode::Latn, ResourceTrajectory::LowResource, true, true, Some("eng_Latn")),
            // Reserved unseen trajectories for held-out gate G04
            ("urd_Arab", Some("ur"), "Urdu", "اردو", "Indo-European/Indo-Aryan", ScriptCode::Arab, ResourceTrajectory::ReservedUnseen, false, false, Some("eng_Latn")),
            ("bel_Cyrl", Some("be"), "Belarusian", "Беларуская", "Indo-European/Slavic", ScriptCode::Cyrl, ResourceTrajectory::ReservedUnseen, false, false, Some("eng_Latn")),
            ("ben_Beng", Some("bn"), "Bengali", "বাংলা", "Indo-European/Indo-Aryan", ScriptCode::Beng, ResourceTrajectory::ReservedUnseen, false, false, Some("eng_Latn")),
        ];

        for (id, iso1, name, native, fam, script, traj, train, infer, pivot) in entries {
            let desc = LanguageDescriptor {
                id: LanguageId(id.to_string()),
                version: 1,
                iso639_1: iso1.map(str::to_string),
                name: name.to_string(),
                native_name: native.to_string(),
                family: fam.to_string(),
                script,
                trajectory: traj,
                transliteration_default: if script == ScriptCode::Latn {
                    TransliterationPolicy::Never
                } else {
                    TransliterationPolicy::FallbackOnly
                },
                enabled_for_training: train,
                enabled_for_inference: infer,
                hub_pivot: pivot.map(|p| LanguageId(p.to_string())),
            };
            let _ = reg.register_language(desc);
        }
        reg
    }

    /// Dynamically registers a new language or upgrades an existing descriptor without code changes.
    pub fn register_language(&mut self, desc: LanguageDescriptor) -> Result<()> {
        let parsed = LanguageId::parse(desc.id.as_str())?;
        if !self.scripts.contains_key(&desc.script) {
            return Err(ManyTonguesError::new(
                ErrorCode::UnsupportedScript,
                format!("Script '{}' is not defined in registry", desc.script),
            ));
        }
        let key = parsed.0.clone();
        self.aliases.insert(key.to_lowercase(), key.clone());
        self.aliases.insert(parsed.iso639_3().to_string(), key.clone());
        if let Some(iso1) = &desc.iso639_1 {
            self.aliases.insert(iso1.to_lowercase(), key.clone());
        }
        self.aliases.insert(desc.name.to_lowercase(), key.clone());
        self.languages.insert(key, desc);
        self.registry_revision += 1;
        Ok(())
    }

    /// Resolves any canonical ID, ISO 639-1, ISO 639-3, or English language name to a descriptor.
    pub fn resolve(&self, raw: &str) -> Result<&LanguageDescriptor> {
        let key = raw.trim();
        if let Some(desc) = self.languages.get(key) {
            return Ok(desc);
        }
        if let Some(mapped) = self.aliases.get(&key.to_lowercase())
            && let Some(desc) = self.languages.get(mapped)
        {
            return Ok(desc);
        }
        Err(ManyTonguesError::new(
            ErrorCode::InvalidLanguageId,
            format!("Unknown or unregistered language identifier '{raw}'"),
        )
        .with_remediation("Supply a registered BCP-47/ISO-639-3+Script ID such as eng_Latn, spa_Latn, or hin_Deva"))
    }

    /// Lists all active training-enabled languages.
    pub fn active_languages(&self) -> Vec<&LanguageDescriptor> {
        self.languages
            .values()
            .filter(|d| d.enabled_for_training)
            .collect()
    }

    /// Lists all distinct writing systems among active languages.
    pub fn active_scripts(&self) -> Vec<ScriptCode> {
        let mut set: Vec<ScriptCode> = self
            .active_languages()
            .into_iter()
            .map(|d| d.script)
            .collect();
        set.sort();
        set.dedup();
        set
    }
}
