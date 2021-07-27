//! Source permission and open-license ledger enforced before corpus ingestion.

use std::collections::HashMap;

use manytongues_spec::{ErrorCode, ManyTonguesError, Result};
use serde::{Deserialize, Serialize};

/// Permitted dataset licensing categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicensePolicy {
    Cc0PublicDomain,
    CcBy20Fr,
    CcBy40,
    CcBySa30,
    CcBySa40,
    GplOrLgplOpen,
    SyntheticRegressionFixture,
    UnlicensedRejected,
}

impl LicensePolicy {
    pub fn is_permitted(self) -> bool {
        !matches!(self, Self::UnlicensedRejected)
    }
}

/// Provenance and license metadata for one upstream corpus release.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusLicenseRecord {
    pub corpus_id: String,
    pub source_url: String,
    pub revision: String,
    pub license_name: String,
    pub policy: LicensePolicy,
    pub domain: String,
    pub redistributable_weights_ok: bool,
    pub attribution_text: String,
}

/// Registry of cleared upstream datasets.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LicenseLedger {
    pub records: HashMap<String, CorpusLicenseRecord>,
}

impl LicenseLedger {
    /// Constructs the default rights-cleared ledger covering OPUS Tatoeba, Wikimedia, KDE4, FLORES+, and synthetic fixtures.
    pub fn default_cleared() -> Self {
        let mut records = HashMap::new();
        for rec in [
            CorpusLicenseRecord {
                corpus_id: "opus_tatoeba_v2023_04_12".to_string(),
                source_url: "https://opus.nlpl.eu/Tatoeba/v2023-04-12".to_string(),
                revision: "v2023-04-12".to_string(),
                license_name: "CC-BY 2.0 FR".to_string(),
                policy: LicensePolicy::CcBy20Fr,
                domain: "conversational".to_string(),
                redistributable_weights_ok: true,
                attribution_text: "Tatoeba community sentences via OPUS (CC-BY 2.0 FR)".to_string(),
            },
            CorpusLicenseRecord {
                corpus_id: "opus_wikimedia_v20230407".to_string(),
                source_url: "https://opus.nlpl.eu/wikimedia/v20230407".to_string(),
                revision: "v20230407".to_string(),
                license_name: "CC-BY-SA 3.0".to_string(),
                policy: LicensePolicy::CcBySa30,
                domain: "encyclopedic".to_string(),
                redistributable_weights_ok: true,
                attribution_text: "Wikimedia parallel corpus via OPUS (CC-BY-SA 3.0)".to_string(),
            },
            CorpusLicenseRecord {
                corpus_id: "opus_kde4_v2".to_string(),
                source_url: "https://opus.nlpl.eu/KDE4/v2".to_string(),
                revision: "v2".to_string(),
                license_name: "GPL/LGPL".to_string(),
                policy: LicensePolicy::GplOrLgplOpen,
                domain: "technical".to_string(),
                redistributable_weights_ok: true,
                attribution_text: "KDE4 localization strings via OPUS".to_string(),
            },
            CorpusLicenseRecord {
                corpus_id: "flores_plus_eval".to_string(),
                source_url: "https://github.com/openlanguagedata/flores".to_string(),
                revision: "main".to_string(),
                license_name: "CC-BY-SA 4.0".to_string(),
                policy: LicensePolicy::CcBySa40,
                domain: "general".to_string(),
                redistributable_weights_ok: true,
                attribution_text: "FLORES+ benchmark (CC-BY-SA 4.0)".to_string(),
            },
            CorpusLicenseRecord {
                corpus_id: "manytongues_synthetic_fixture".to_string(),
                source_url: "local://synthetic-regression".to_string(),
                revision: "v1".to_string(),
                license_name: "MIT (ManyTongues Synthetic Fixture)".to_string(),
                policy: LicensePolicy::SyntheticRegressionFixture,
                domain: "product_note".to_string(),
                redistributable_weights_ok: true,
                attribution_text: "Deterministic ManyTongues regression fixture".to_string(),
            },
        ] {
            records.insert(rec.corpus_id.clone(), rec);
        }
        Self { records }
    }

    /// Rejects unknown or unlicensed corpus identifiers before ingestion mutates disk state.
    pub fn verify_corpus(&self, corpus_id: &str) -> Result<&CorpusLicenseRecord> {
        let rec = self.records.get(corpus_id).ok_or_else(|| {
            ManyTonguesError::new(
                ErrorCode::CorpusLicenseRejected,
                format!("Corpus '{corpus_id}' is not registered in the rights-cleared license ledger"),
            )
            .with_remediation("Register explicit upstream license metadata before ingestion")
        })?;
        if !rec.policy.is_permitted() {
            return Err(ManyTonguesError::new(
                ErrorCode::CorpusLicenseRejected,
                format!("Corpus '{corpus_id}' carries rejected license '{}'", rec.license_name),
            ));
        }
        Ok(rec)
    }
}
