//! Markdown report formatter converting `EvidenceBundle` and `VerificationReport`
//! metrics into auditable, checksum-signed release verification briefs.

use crate::verifier::{NegativeControlOutcome, VerificationReport};

/// Renders a verified summary Markdown report from `VerificationReport` and negative controls.
pub fn render_verification_markdown(
    run_id: &str,
    bundle_sha256: &str,
    report: &VerificationReport,
    controls: &[NegativeControlOutcome],
) -> String {
    let mut md = String::with_capacity(2048);
    md.push_str(&format!("# Independent Verification Brief: `{run_id}`\n\n"));
    md.push_str(&format!(
        "- **Verified Status**: `{}`\n",
        if report.verified { "VERIFIED" } else { "FAILED" }
    ));
    md.push_str(&format!("- **Bundle SHA-256 Valid**: `{}`\n", report.bundle_sha256_valid));
    md.push_str(&format!("- **Canonical Digest**: `{bundle_sha256}`\n"));
    md.push_str(&format!("- **Recomputed BLEU-4**: `{:.3}`\n", report.recomputed_bleu4));
    md.push_str(&format!("- **Recomputed chrF++**: `{:.3}`\n", report.recomputed_chrf_pp));
    md.push_str(&format!(
        "- **Numeric Preservation**: `{:.2}%`\n",
        report.recomputed_numeric_preservation * 100.0
    ));
    md.push_str(&format!("- **Calibrated ECE**: `{:.4}`\n\n", report.recomputed_ece));

    md.push_str("## Checks Passed\n\n");
    for chk in &report.checks_passed {
        md.push_str(&format!("- `{chk}`\n"));
    }

    if !report.failures.is_empty() {
        md.push_str("\n## Failures\n\n");
        for f in &report.failures {
            md.push_str(&format!("- {f}\n"));
        }
    }

    md.push_str("\n## Semantic Negative Controls\n\n");
    md.push_str("| Control ID | Description | Rejected | Rejection Reason |\n");
    md.push_str("| :--- | :--- | :--- | :--- |\n");
    for nc in controls {
        md.push_str(&format!(
            "| `{}` | {} | `{}` | {} |\n",
            nc.control_id, nc.description, nc.verifier_rejected, nc.rejection_reason
        ));
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_signed_markdown_verification_brief() {
        let rep = VerificationReport {
            verified: true,
            bundle_sha256_valid: true,
            recomputed_bleu4: 14.5,
            recomputed_chrf_pp: 44.2,
            recomputed_numeric_preservation: 0.96,
            recomputed_ece: 0.08,
            checks_passed: vec!["schema_version".into(), "bundle_sha256".into()],
            failures: vec![],
        };
        let ncs = vec![NegativeControlOutcome {
            control_id: "NC-1".into(),
            description: "Corrupt sha256".into(),
            tampered_sha256: "0000".into(),
            verifier_rejected: true,
            rejection_reason: "bundle_sha256 mismatch".into(),
        }];
        let md = render_verification_markdown("rel-v010", "abcd1234", &rep, &ncs);
        assert!(md.contains("# Independent Verification Brief: `rel-v010`"));
        assert!(md.contains("`NC-1`"));
    }
}
