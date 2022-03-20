//! Rights-cleared SPDX & OPUS license compatibility auditor enforcing zero
//! NC/ND/proprietary contamination across training and release weights.

use std::collections::BTreeMap;

use manytongues_spec::{ErrorCode, ManyTonguesError, Result};
use serde::{Deserialize, Serialize};

use crate::io::ParallelRecord;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseStatus {
    PermissiveApproved,
    ShareAlikeApproved,
    RejectedNonCommercial,
    RejectedNoDerivatives,
    RejectedUnknownOrProprietary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseAuditReport {
    pub total_records: usize,
    pub all_rights_cleared: bool,
    pub breakdown_by_license: BTreeMap<String, usize>,
    pub rejected_licenses: Vec<String>,
}

/// Classifies corpus license strings against open commercial + redistribution compatibility.
pub fn classify_license_spdx(license: &str) -> LicenseStatus {
    let raw = license.trim().to_uppercase();
    let norm = raw.replace(' ', "-");
    if norm.contains("-NC") || norm.contains("NONCOMMERCIAL") {
        return LicenseStatus::RejectedNonCommercial;
    }
    if norm.contains("-ND") || norm.contains("NODERIVS") {
        return LicenseStatus::RejectedNoDerivatives;
    }
    if raw == "MIT" || raw.starts_with("MIT ") || raw.starts_with("MIT(") {
        return LicenseStatus::PermissiveApproved;
    }
    match norm.as_str() {
        "CC0-1.0" | "CC-BY-2.0" | "CC-BY-2.0-FR" | "CC-BY-3.0" | "CC-BY-4.0" | "MIT"
        | "APACHE-2.0" | "PUBLIC-DOMAIN" => LicenseStatus::PermissiveApproved,
        "CC-BY-SA-3.0" | "CC-BY-SA-4.0" => LicenseStatus::ShareAlikeApproved,
        _ => LicenseStatus::RejectedUnknownOrProprietary,
    }
}

/// Audits all loaded corpus records and returns an error if any disallowed license appears.
pub fn enforce_rights_cleared_corpus(records: &[ParallelRecord]) -> Result<LicenseAuditReport> {
    let mut breakdown = BTreeMap::new();
    let mut rejected = Vec::new();

    for r in records {
        *breakdown.entry(r.license.clone()).or_insert(0) += 1;
        let st = classify_license_spdx(&r.license);
        if !matches!(
            st,
            LicenseStatus::PermissiveApproved | LicenseStatus::ShareAlikeApproved
        ) && !rejected.contains(&r.license)
        {
            rejected.push(r.license.clone());
        }
    }

    let report = LicenseAuditReport {
        total_records: records.len(),
        all_rights_cleared: rejected.is_empty(),
        breakdown_by_license: breakdown,
        rejected_licenses: rejected.clone(),
    };

    if !report.all_rights_cleared {
        return Err(ManyTonguesError::new(
            ErrorCode::CorpusLicenseRejected,
            format!("Corpus contains disallowed licenses: {:?}", rejected),
        ));
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::{DomainHint, LanguageId};

    #[test]
    fn accepts_opus_tatoeba_wikimedia_and_rejects_nc_nd() {
        assert_eq!(classify_license_spdx("CC-BY-2.0-FR"), LicenseStatus::PermissiveApproved);
        assert_eq!(classify_license_spdx("CC-BY-SA-3.0"), LicenseStatus::ShareAlikeApproved);
        assert_eq!(classify_license_spdx("CC-BY-NC-4.0"), LicenseStatus::RejectedNonCommercial);
        assert_eq!(classify_license_spdx("CC-BY-ND-4.0"), LicenseStatus::RejectedNoDerivatives);

        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let bad = vec![ParallelRecord {
            id: "bad1".to_string(),
            corpus_id: "nc_test".to_string(),
            license: "CC-BY-NC-4.0".to_string(),
            domain: DomainHint::General,
            source_lang: en,
            target_lang: fr,
            source_text: "hi".to_string(),
            target_text: "salut".to_string(),
            doc_id: None,
            segment_index: 0,
            is_back_translated: false,
        }];
        assert!(enforce_rights_cleared_corpus(&bad).is_err());
    }
}
