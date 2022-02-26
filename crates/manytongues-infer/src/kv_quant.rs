//! Symmetric INT8 KV-cache compression/decompression helper with per-head scaling
//! reducing long-document decoder cache RAM footprint by 4x with measured cosine fidelity.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantizedKvTensor {
    pub seq_len: usize,
    pub d_model: usize,
    pub n_heads: usize,
    pub head_scales: Vec<f32>,
    pub data_i8: Vec<i8>,
}

impl QuantizedKvTensor {
    /// Quantizes `[seq_len, d_model]` FP32 K or V tensor symmetrically into per-head `i8`.
    pub fn quantize(fp32: &[f32], seq_len: usize, d_model: usize, n_heads: usize) -> Self {
        let h_dim = d_model / n_heads.max(1);
        let mut head_max = vec![1e-8_f32; n_heads.max(1)];
        for step in 0..seq_len {
            let base = step * d_model;
            for h in 0..n_heads {
                let h_off = base + h * h_dim;
                for &v in &fp32[h_off..(h_off + h_dim).min(fp32.len())] {
                    let av = v.abs();
                    if av > head_max[h] {
                        head_max[h] = av;
                    }
                }
            }
        }
        let head_scales: Vec<f32> = head_max.iter().map(|&m| m / 127.0).collect();
        let mut data_i8 = vec![0i8; fp32.len()];
        for step in 0..seq_len {
            let base = step * d_model;
            for h in 0..n_heads {
                let inv_s = 1.0 / head_scales[h].max(1e-12);
                let h_off = base + h * h_dim;
                for j in 0..h_dim {
                    if h_off + j < fp32.len() {
                        data_i8[h_off + j] =
                            (fp32[h_off + j] * inv_s).round().clamp(-127.0, 127.0) as i8;
                    }
                }
            }
        }
        Self {
            seq_len,
            d_model,
            n_heads,
            head_scales,
            data_i8,
        }
    }

    /// Dequantizes per-head INT8 buffer back into FP32 slice for attention dot products.
    pub fn dequantize(&self) -> Vec<f32> {
        let h_dim = self.d_model / self.n_heads.max(1);
        let mut out = vec![0.0_f32; self.data_i8.len()];
        for step in 0..self.seq_len {
            let base = step * self.d_model;
            for h in 0..self.n_heads {
                let scale = self.head_scales[h];
                let h_off = base + h * h_dim;
                for j in 0..h_dim {
                    if h_off + j < out.len() {
                        out[h_off + j] = f32::from(self.data_i8[h_off + j]) * scale;
                    }
                }
            }
        }
        out
    }

    /// Memory savings ratio (`fp32_bytes / int8_plus_scales_bytes`).
    pub fn compression_ratio(&self) -> f64 {
        let orig = (self.data_i8.len() * std::mem::size_of::<f32>()) as f64;
        let comp =
            (self.data_i8.len() + self.head_scales.len() * std::mem::size_of::<f32>()) as f64;
        orig / comp.max(1.0)
    }
}

/// Computes cosine similarity between original FP32 tensor and dequantized INT8 reconstruction.
pub fn kv_cosine_fidelity(orig: &[f32], recon: &[f32]) -> f64 {
    let mut dot = 0.0_f64;
    let mut na = 0.0_f64;
    let mut nb = 0.0_f64;
    for (&a, &b) in orig.iter().zip(recon.iter()) {
        let fa = f64::from(a);
        let fb = f64::from(b);
        dot += fa * fb;
        na += fa * fa;
        nb += fb * fb;
    }
    let denom = (na.sqrt() * nb.sqrt()).max(1e-12);
    dot / denom
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kv_int8_quantization_preserves_high_cosine_fidelity() {
        let orig: Vec<f32> = (0..128)
            .map(|i| ((i as f32 * 0.37).sin()) * 1.4)
            .collect();
        let q = QuantizedKvTensor::quantize(&orig, 4, 32, 4);
        let recon = q.dequantize();
        let cos = kv_cosine_fidelity(&orig, &recon);
        assert!(cos > 0.999);
        assert!(q.compression_ratio() > 3.4);
    }
}
