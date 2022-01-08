//! Runtime parameter and weight-health inspector for loaded `.mtw` Transformer checkpoints:
//! layer L2/Linf norms, dead-neuron / saturation checks, NaN/Inf guards, and parameter breakdown.

use serde::{Deserialize, Serialize};

use crate::weights::{AttentionBlock, FfnBlock, LinearWeights, ManyTonguesModel};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TensorHealthStats {
    pub name: String,
    pub num_params: usize,
    pub l2_norm: f64,
    pub mean_abs: f64,
    pub max_abs: f64,
    pub near_zero_fraction: f64,
    pub has_non_finite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeightHealthReport {
    pub model_id: String,
    pub model_sha256: String,
    pub total_parameters: usize,
    pub shared_embed_fraction: f64,
    pub all_finite: bool,
    pub tensors: Vec<TensorHealthStats>,
    pub warnings: Vec<String>,
}

fn summarize_slice(name: &str, data: &[f32]) -> TensorHealthStats {
    let n = data.len();
    let mut sum_sq = 0.0_f64;
    let mut sum_abs = 0.0_f64;
    let mut max_abs = 0.0_f64;
    let mut near_zero = 0usize;
    let mut has_non_finite = false;

    for &v in data {
        if !v.is_finite() {
            has_non_finite = true;
            continue;
        }
        let a = f64::from(v.abs());
        sum_sq += a * a;
        sum_abs += a;
        if a > max_abs {
            max_abs = a;
        }
        if a < 1e-6 {
            near_zero += 1;
        }
    }

    let nf = n.max(1) as f64;
    TensorHealthStats {
        name: name.to_string(),
        num_params: n,
        l2_norm: sum_sq.sqrt(),
        mean_abs: sum_abs / nf,
        max_abs,
        near_zero_fraction: near_zero as f64 / nf,
        has_non_finite,
    }
}

fn collect_linear(prefix: &str, lin: &LinearWeights, out: &mut Vec<TensorHealthStats>) {
    out.push(summarize_slice(&format!("{prefix}.weight"), &lin.weight));
    if let Some(b) = &lin.bias {
        out.push(summarize_slice(&format!("{prefix}.bias"), b));
    }
}

fn collect_attn(prefix: &str, attn: &AttentionBlock, out: &mut Vec<TensorHealthStats>) {
    collect_linear(&format!("{prefix}.q_proj"), &attn.q_proj, out);
    collect_linear(&format!("{prefix}.k_proj"), &attn.k_proj, out);
    collect_linear(&format!("{prefix}.v_proj"), &attn.v_proj, out);
    collect_linear(&format!("{prefix}.o_proj"), &attn.o_proj, out);
}

fn collect_ffn(prefix: &str, ffn: &FfnBlock, out: &mut Vec<TensorHealthStats>) {
    collect_linear(&format!("{prefix}.w1"), &ffn.w1, out);
    collect_linear(&format!("{prefix}.w2"), &ffn.w2, out);
}

/// Inspects every parameter tensor in a loaded `ManyTonguesModel` for numerical stability
/// (no NaN/Inf, bounded norms, non-collapsed embeddings, parameter budget accounting).
pub fn inspect_model_weights(model: &ManyTonguesModel) -> WeightHealthReport {
    let mut tensors = Vec::new();
    tensors.push(summarize_slice("shared_embed", &model.shared_embed));

    for (idx, layer) in model.encoder_layers.iter().enumerate() {
        let p = format!("encoder.{idx}");
        tensors.push(summarize_slice(&format!("{p}.norm1"), &layer.norm1));
        collect_attn(&format!("{p}.self_attn"), &layer.self_attn, &mut tensors);
        tensors.push(summarize_slice(&format!("{p}.norm2"), &layer.norm2));
        collect_ffn(&format!("{p}.ffn"), &layer.ffn, &mut tensors);
    }
    tensors.push(summarize_slice("encoder.final_norm", &model.encoder_final_norm));

    for (idx, layer) in model.decoder_layers.iter().enumerate() {
        let p = format!("decoder.{idx}");
        tensors.push(summarize_slice(&format!("{p}.norm1"), &layer.norm1));
        collect_attn(&format!("{p}.self_attn"), &layer.self_attn, &mut tensors);
        tensors.push(summarize_slice(&format!("{p}.norm2"), &layer.norm2));
        collect_attn(&format!("{p}.cross_attn"), &layer.cross_attn, &mut tensors);
        tensors.push(summarize_slice(&format!("{p}.norm3"), &layer.norm3));
        collect_ffn(&format!("{p}.ffn"), &layer.ffn, &mut tensors);
    }
    tensors.push(summarize_slice("decoder.final_norm", &model.decoder_final_norm));

    let total_parameters: usize = tensors.iter().map(|t| t.num_params).sum();
    let shared_embed_fraction =
        model.shared_embed.len() as f64 / total_parameters.max(1) as f64;
    let all_finite = tensors.iter().all(|t| !t.has_non_finite);

    let mut warnings = Vec::new();
    if !all_finite {
        warnings.push("Non-finite NaN/Inf values detected in model weights".to_string());
    }
    for t in &tensors {
        if t.max_abs > 50.0 {
            warnings.push(format!("Large weight magnitude in {}: max_abs={:.2}", t.name, t.max_abs));
        }
        if t.near_zero_fraction > 0.90 && !t.name.ends_with(".bias") {
            warnings.push(format!(
                "High near-zero sparsity in {}: {:.1}%",
                t.name,
                t.near_zero_fraction * 100.0
            ));
        }
    }

    WeightHealthReport {
        model_id: model.header.model_id.clone(),
        model_sha256: model.model_sha256.clone(),
        total_parameters,
        shared_embed_fraction,
        all_finite,
        tensors,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::TrainingConfig;

    #[test]
    fn inspects_fresh_random_model_weights_cleanly() {
        let cfg = TrainingConfig {
            seed: 17,
            d_model: 32,
            n_heads: 4,
            n_encoder_layers: 2,
            n_decoder_layers: 2,
            d_ff: 64,
            vocab_size: 512,
            total_steps: 10,
            ..Default::default()
        };
        let model = ManyTonguesModel::new_random(cfg, "inspect-test").unwrap();
        let report = inspect_model_weights(&model);
        assert!(report.all_finite);
        assert!(report.total_parameters > 20_000);
        assert!(report.shared_embed_fraction > 0.1);
        assert!(report.warnings.is_empty());
    }
}
