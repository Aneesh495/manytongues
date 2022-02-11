//! Live server diagnostic endpoints exposing runtime model weight health
//! inspection and Unicode script profile metadata across all tracked languages.

use manytongues_infer::{inspect_model_weights, WeightHealthReport};
use manytongues_spec::LanguageRegistry;
use manytongues_unicode::orthographic_profile;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ScriptMetadataEntry {
    pub language_id: String,
    pub script: String,
    pub right_to_left: bool,
    pub decimal_separator: String,
    pub open_quote: String,
    pub close_quote: String,
    pub space_before_double_punct: bool,
}

#[derive(Debug, Serialize)]
pub struct ServerDiagnosticsPayload {
    pub weight_health: WeightHealthReport,
    pub script_profiles: Vec<ScriptMetadataEntry>,
}

/// Builds complete live runtime diagnostic payload combining weight inspection and script specs.
pub fn build_server_diagnostics(
    model: &manytongues_infer::ManyTonguesModel,
    registry: &LanguageRegistry,
) -> ServerDiagnosticsPayload {
    let weight_health = inspect_model_weights(model);
    let mut script_profiles = Vec::new();
    for (id_str, _) in &registry.languages {
        if let Ok(lid) = manytongues_spec::LanguageId::parse(id_str) {
            let prof = orthographic_profile(&lid);
            script_profiles.push(ScriptMetadataEntry {
                language_id: lid.0,
                script: format!("{:?}", prof.script),
                right_to_left: prof.right_to_left,
                decimal_separator: prof.decimal_separator.to_string(),
                open_quote: prof.primary_open_quote.to_string(),
                close_quote: prof.primary_close_quote.to_string(),
                space_before_double_punct: prof.space_before_double_punct,
            });
        }
    }
    script_profiles.sort_by(|a, b| a.language_id.cmp(&b.language_id));
    ServerDiagnosticsPayload {
        weight_health,
        script_profiles,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_infer::ManyTonguesModel;
    use manytongues_spec::TrainingConfig;

    #[test]
    fn builds_live_diagnostics_for_all_registered_languages() {
        let reg = LanguageRegistry::launch_default();
        let cfg = TrainingConfig {
            seed: 17,
            d_model: 32,
            n_heads: 4,
            n_encoder_layers: 2,
            n_decoder_layers: 2,
            d_ff: 64,
            vocab_size: 512,
            total_steps: 4,
            ..Default::default()
        };
        let model = ManyTonguesModel::new_random(cfg, "diag-test").unwrap();
        let payload = build_server_diagnostics(&model, &reg);
        assert!(payload.weight_health.all_finite);
        assert!(payload.script_profiles.len() >= 14);
    }
}
