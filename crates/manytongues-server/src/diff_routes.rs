//! CSV/Markdown table exporters and server-side benchmark matrix formatters
//! serving machine- and human-readable reports from runtime memory/SQLite state.

use manytongues_spec::CapabilityMatrix;

/// Renders a loaded `CapabilityMatrix` as RFC-4180 CSV with hops, metrics, and route status.
pub fn render_matrix_csv(matrix: &CapabilityMatrix) -> String {
    let mut out = String::from(
        "source,target,status,hops,train_pairs,eval_sentences,bleu,chrf,numeric_preservation,notes\n",
    );
    for c in &matrix.cells {
        let hops = c
            .hops
            .iter()
            .map(|h| h.0.as_str())
            .collect::<Vec<_>>()
            .join("->");
        let bleu_s = c.bleu.map(|v| format!("{v:.3}")).unwrap_or_default();
        let chrf_s = c.chrf.map(|v| format!("{v:.3}")).unwrap_or_default();
        let num_s = c
            .numeric_preservation
            .map(|v| format!("{v:.4}"))
            .unwrap_or_default();
        let notes = c.notes.replace('"', "\"\"");
        out.push_str(&format!(
            "{},{},{:?},{},{},{},{},{},{},\"{}\"\n",
            c.source,
            c.target,
            c.status,
            hops,
            c.train_pairs,
            c.eval_sentences,
            bleu_s,
            chrf_s,
            num_s,
            notes
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use manytongues_spec::{CapabilityCell, LanguageId, RouteStatus, ScriptCode};
    use std::collections::BTreeMap;

    #[test]
    fn renders_capability_matrix_csv_with_header_and_cells() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let matrix = CapabilityMatrix {
            schema_version: "1".to_string(),
            generated_at: Utc::now(),
            model_id: "seed17".to_string(),
            languages: vec![en.clone(), fr.clone()],
            scripts: vec![ScriptCode::Latn],
            cells: vec![CapabilityCell {
                source: en.clone(),
                target: fr.clone(),
                status: RouteStatus::ValidatedDirect,
                hops: vec![en, fr],
                train_pairs: 12000,
                eval_sentences: 320,
                bleu: Some(18.5),
                chrf: Some(49.2),
                qe_ece: Some(0.06),
                numeric_preservation: Some(0.97),
                notes: "OPUS verified".to_string(),
            }],
            summary: BTreeMap::new(),
        };
        let csv = render_matrix_csv(&matrix);
        assert!(csv.starts_with("source,target,status,"));
        assert!(csv.contains("eng_Latn,fra_Latn,ValidatedDirect,eng_Latn->fra_Latn,12000,320"));
    }
}
