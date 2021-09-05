//! Symmetric INT8 weight quantization and memory footprint estimation for offline deployment.

use serde::{Deserialize, Serialize};

use crate::weights::ManyTonguesModel;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantizedTensor {
    pub name: String,
    pub shape: Vec<usize>,
    pub scale: f32,
    pub data: Vec<i8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryFootprintReport {
    pub param_count: usize,
    pub fp32_bytes: usize,
    pub int8_bytes: usize,
    pub compression_ratio: f64,
}

/// Symmetrically quantizes an `f32` weight slice into `i8` with per-tensor scale.
pub fn quantize_symmetric_int8(name: impl Into<String>, shape: Vec<usize>, weights: &[f32]) -> QuantizedTensor {
    let max_abs = weights
        .iter()
        .fold(0.0f32, |acc, &w| acc.max(w.abs()))
        .max(1e-8);
    let scale = max_abs / 127.0;
    let inv_scale = 1.0 / scale;
    let data = weights
        .iter()
        .map(|&w| (w * inv_scale).round().clamp(-127.0, 127.0) as i8)
        .collect();
    QuantizedTensor {
        name: name.into(),
        shape,
        scale,
        data,
    }
}

/// Dequantizes an `i8` quantized tensor back to `f32`.
pub fn dequantize_int8(qt: &QuantizedTensor) -> Vec<f32> {
    qt.data.iter().map(|&q| (q as f32) * qt.scale).collect()
}

/// Computes exact parameter count and FP32 vs INT8 runtime footprint.
pub fn estimate_model_memory(model: &ManyTonguesModel) -> MemoryFootprintReport {
    let mut params = model.shared_embed.len()
        + model.encoder_final_norm.len()
        + model.decoder_final_norm.len();

    for l in &model.encoder_layers {
        params += l.norm1.len()
            + l.norm2.len()
            + l.self_attn.q_proj.weight.len()
            + l.self_attn.k_proj.weight.len()
            + l.self_attn.v_proj.weight.len()
            + l.self_attn.o_proj.weight.len()
            + l.ffn.w1.weight.len()
            + l.ffn.w2.weight.len();
    }
    for l in &model.decoder_layers {
        params += l.norm1.len()
            + l.norm2.len()
            + l.norm3.len()
            + l.self_attn.q_proj.weight.len()
            + l.self_attn.k_proj.weight.len()
            + l.self_attn.v_proj.weight.len()
            + l.self_attn.o_proj.weight.len()
            + l.cross_attn.q_proj.weight.len()
            + l.cross_attn.k_proj.weight.len()
            + l.cross_attn.v_proj.weight.len()
            + l.cross_attn.o_proj.weight.len()
            + l.ffn.w1.weight.len()
            + l.ffn.w2.weight.len();
    }

    let fp32_bytes = params * 4;
    let int8_bytes = params;
    MemoryFootprintReport {
        param_count: params,
        fp32_bytes,
        int8_bytes,
        compression_ratio: fp32_bytes as f64 / int8_bytes.max(1) as f64,
    }
}
