//! Pure-Rust tensor primitives, RMSNorm, GELU, sinusoidal positional encodings,
//! and multi-head attention with encoder/decoder KV caching.

/// Computes RMS normalization over the last dimension `[rows, dim]`.
pub fn rms_norm(x: &[f32], weight: &[f32], dim: usize, eps: f32) -> Vec<f32> {
    let rows = x.len() / dim;
    let mut out = vec![0.0f32; x.len()];
    for r in 0..rows {
        let row = &x[r * dim..(r + 1) * dim];
        let mut ss = 0.0f32;
        for &v in row {
            ss += v * v;
        }
        let inv_rms = 1.0f32 / ((ss / dim as f32) + eps).sqrt();
        let out_row = &mut out[r * dim..(r + 1) * dim];
        for c in 0..dim {
            out_row[c] = row[c] * inv_rms * weight[c];
        }
    }
    out
}

/// Matrix multiplication `A [m, k] @ B^T [n, k] -> [m, n]` (PyTorch Linear convention).
pub fn linear_matmul(a: &[f32], m: usize, k: usize, weight_nk: &[f32], n: usize, bias: Option<&[f32]>) -> Vec<f32> {
    let mut out = vec![0.0f32; m * n];
    for i in 0..m {
        let a_row = &a[i * k..(i + 1) * k];
        let out_row = &mut out[i * n..(i + 1) * n];
        for j in 0..n {
            let w_row = &weight_nk[j * k..(j + 1) * k];
            let mut sum = bias.map(|b| b[j]).unwrap_or(0.0);
            for p in 0..k {
                sum += a_row[p] * w_row[p];
            }
            out_row[j] = sum;
        }
    }
    out
}

/// Approximate tanh-GELU matching `torch.nn.functional.gelu(x, approximate='tanh')` or exact erf.
pub fn gelu_exact_inplace(x: &mut [f32]) {
    const SQRT_2_OVER_PI: f32 = 0.7978845608;
    for v in x.iter_mut() {
        let val = *v;
        let inner = SQRT_2_OVER_PI * (val + 0.044715 * val * val * val);
        *v = 0.5 * val * (1.0 + inner.tanh());
    }
}

/// Adds sinusoidal positional encoding `[seq_len, d_model]` scaled into `x`.
pub fn add_sinusoidal_pos(x: &mut [f32], seq_len: usize, d_model: usize, offset: usize) {
    let half = d_model / 2;
    for pos in 0..seq_len {
        let p = (pos + offset) as f32;
        let row = &mut x[pos * d_model..(pos + 1) * d_model];
        for i in 0..half {
            let div = (-((2 * i) as f32) * (10000.0f32.ln()) / d_model as f32).exp();
            let angle = p * div;
            row[2 * i] += angle.sin();
            if 2 * i + 1 < d_model {
                row[2 * i + 1] += angle.cos();
            }
        }
    }
}

/// Softmax over a single logit slice in place.
pub fn softmax_inplace(logits: &mut [f32]) {
    if logits.is_empty() {
        return;
    }
    let max_val = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0f32;
    for v in logits.iter_mut() {
        *v = (*v - max_val).exp();
        sum += *v;
    }
    let inv = 1.0f32 / sum.max(1e-12);
    for v in logits.iter_mut() {
        *v *= inv;
    }
}

/// Multi-head scaled dot-product attention (`q: [q_len, d]`, `k: [k_len, d]`, `v: [k_len, d]`).
pub fn multi_head_attention(
    q: &[f32],
    k: &[f32],
    v: &[f32],
    q_len: usize,
    k_len: usize,
    d_model: usize,
    n_heads: usize,
    causal: bool,
    q_offset: usize,
) -> (Vec<f32>, Vec<f32>) {
    let head_dim = d_model / n_heads;
    let scale = 1.0f32 / (head_dim as f32).sqrt();
    let mut out = vec![0.0f32; q_len * d_model];
    let mut avg_attn_last = vec![0.0f32; k_len];

    for h in 0..n_heads {
        let h_off = h * head_dim;
        for qi in 0..q_len {
            let mut scores = vec![f32::NEG_INFINITY; k_len];
            let q_pos = qi + q_offset;
            for kj in 0..k_len {
                if causal && kj > q_pos {
                    continue;
                }
                let mut dot = 0.0f32;
                let q_slice = &q[qi * d_model + h_off..qi * d_model + h_off + head_dim];
                let k_slice = &k[kj * d_model + h_off..kj * d_model + h_off + head_dim];
                for d in 0..head_dim {
                    dot += q_slice[d] * k_slice[d];
                }
                scores[kj] = dot * scale;
            }
            softmax_inplace(&mut scores);
            if qi + 1 == q_len {
                for (kj, &p) in scores.iter().enumerate() {
                    avg_attn_last[kj] += p / (n_heads as f32);
                }
            }
            let out_slice = &mut out[qi * d_model + h_off..qi * d_model + h_off + head_dim];
            for kj in 0..k_len {
                let p = scores[kj];
                if p == 0.0 {
                    continue;
                }
                let v_slice = &v[kj * d_model + h_off..kj * d_model + h_off + head_dim];
                for d in 0..head_dim {
                    out_slice[d] += p * v_slice[d];
                }
            }
        }
    }

    (out, avg_attn_last)
}

/// Residual add `a += b`.
pub fn add_inplace(a: &mut [f32], b: &[f32]) {
    for (x, &y) in a.iter_mut().zip(b.iter()) {
        *x += y;
    }
}
