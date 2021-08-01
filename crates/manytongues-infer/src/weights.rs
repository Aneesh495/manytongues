//! `.mtw` binary model format loader/writer and Transformer encoder-decoder forward pass.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use manytongues_spec::{ErrorCode, ManyTonguesError, Result, TrainingConfig};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::tensor::{
    add_inplace, add_sinusoidal_pos, gelu_exact_inplace, linear_matmul, multi_head_attention,
    rms_norm,
};

pub const MTW_MAGIC: &[u8; 4] = b"MTW1";
pub const MTW_SCHEMA_VERSION: &str = "manytongues.weights.v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TensorMeta {
    pub name: String,
    pub shape: Vec<usize>,
    pub offset: usize,
    pub nbytes: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MtwHeader {
    pub schema_version: String,
    pub model_id: String,
    pub seed: u64,
    pub config: TrainingConfig,
    pub vocab_sha256: String,
    pub split_manifest_sha256: String,
    pub trained_steps: usize,
    pub payload_sha256: String,
    pub tensors: Vec<TensorMeta>,
}

#[derive(Debug, Clone)]
pub struct LinearWeights {
    pub weight: Vec<f32>,
    pub bias: Option<Vec<f32>>,
    pub out_dim: usize,
    pub in_dim: usize,
}

#[derive(Debug, Clone)]
pub struct AttentionBlock {
    pub q_proj: LinearWeights,
    pub k_proj: LinearWeights,
    pub v_proj: LinearWeights,
    pub o_proj: LinearWeights,
}

#[derive(Debug, Clone)]
pub struct FfnBlock {
    pub w1: LinearWeights,
    pub w2: LinearWeights,
}

#[derive(Debug, Clone)]
pub struct EncoderLayer {
    pub norm1: Vec<f32>,
    pub self_attn: AttentionBlock,
    pub norm2: Vec<f32>,
    pub ffn: FfnBlock,
}

#[derive(Debug, Clone)]
pub struct DecoderLayer {
    pub norm1: Vec<f32>,
    pub self_attn: AttentionBlock,
    pub norm2: Vec<f32>,
    pub cross_attn: AttentionBlock,
    pub norm3: Vec<f32>,
    pub ffn: FfnBlock,
}

/// Cached encoder representation and cross-attention K/V projections.
#[derive(Debug, Clone)]
pub struct EncoderState {
    pub seq_len: usize,
    pub hidden: Vec<f32>,
    pub cross_kv: Vec<(Vec<f32>, Vec<f32>)>,
}

/// Per-layer causal self-attention KV cache for autoregressive decoding.
#[derive(Debug, Clone, Default)]
pub struct DecoderKvCache {
    pub layers: Vec<(Vec<f32>, Vec<f32>, usize)>,
}

/// Loaded multilingual Transformer model ready for CPU execution.
#[derive(Debug, Clone)]
pub struct ManyTonguesModel {
    pub header: MtwHeader,
    pub model_sha256: String,
    pub shared_embed: Vec<f32>, // [vocab_size, d_model]
    pub encoder_layers: Vec<EncoderLayer>,
    pub encoder_final_norm: Vec<f32>,
    pub decoder_layers: Vec<DecoderLayer>,
    pub decoder_final_norm: Vec<f32>,
}

impl ManyTonguesModel {
    /// Creates a deterministic randomly initialized Transformer for unit testing and baseline comparison.
    pub fn new_random(config: TrainingConfig, model_id: impl Into<String>) -> Result<Self> {
        config.validate()?;
        let mut rng_state = config.seed.wrapping_add(0x9E3779B97F4A7C15);
        let scale_embed = 1.0f32 / (config.d_model as f32).sqrt();
        let shared_embed = init_normal(config.vocab_size * config.d_model, scale_embed, &mut rng_state);

        let mut encoder_layers = Vec::with_capacity(config.n_encoder_layers);
        for _ in 0..config.n_encoder_layers {
            encoder_layers.push(EncoderLayer {
                norm1: vec![1.0; config.d_model],
                self_attn: init_attn(config.d_model, &mut rng_state),
                norm2: vec![1.0; config.d_model],
                ffn: init_ffn(config.d_model, config.d_ff, &mut rng_state),
            });
        }

        let mut decoder_layers = Vec::with_capacity(config.n_decoder_layers);
        for _ in 0..config.n_decoder_layers {
            decoder_layers.push(DecoderLayer {
                norm1: vec![1.0; config.d_model],
                self_attn: init_attn(config.d_model, &mut rng_state),
                norm2: vec![1.0; config.d_model],
                cross_attn: init_attn(config.d_model, &mut rng_state),
                norm3: vec![1.0; config.d_model],
                ffn: init_ffn(config.d_model, config.d_ff, &mut rng_state),
            });
        }

        let header = MtwHeader {
            schema_version: MTW_SCHEMA_VERSION.to_string(),
            model_id: model_id.into(),
            seed: config.seed,
            config: config.clone(),
            vocab_sha256: "random_init".to_string(),
            split_manifest_sha256: "random_init".to_string(),
            trained_steps: 0,
            payload_sha256: "random_init".to_string(),
            tensors: Vec::new(),
        };

        Ok(Self {
            header,
            model_sha256: "random_init".to_string(),
            shared_embed,
            encoder_layers,
            encoder_final_norm: vec![1.0; config.d_model],
            decoder_layers,
            decoder_final_norm: vec![1.0; config.d_model],
        })
    }

    /// Runs the Transformer encoder stack and precomputes cross-attention K/V projections.
    pub fn encode(&self, token_ids: &[u32]) -> EncoderState {
        let d = self.header.config.d_model;
        let n_heads = self.header.config.n_heads;
        let seq_len = token_ids.len().max(1);
        let scale = (d as f32).sqrt();

        let mut x = vec![0.0f32; seq_len * d];
        for (t, &id) in token_ids.iter().enumerate() {
            let idx = (id as usize).min(self.header.config.vocab_size - 1);
            let src = &self.shared_embed[idx * d..(idx + 1) * d];
            let dst = &mut x[t * d..(t + 1) * d];
            for c in 0..d {
                dst[c] = src[c] * scale;
            }
        }
        add_sinusoidal_pos(&mut x, seq_len, d, 0);

        for layer in &self.encoder_layers {
            let normed = rms_norm(&x, &layer.norm1, d, 1e-6);
            let q = linear_apply(&normed, seq_len, &layer.self_attn.q_proj);
            let k = linear_apply(&normed, seq_len, &layer.self_attn.k_proj);
            let v = linear_apply(&normed, seq_len, &layer.self_attn.v_proj);
            let (attn_out, _) = multi_head_attention(&q, &k, &v, seq_len, seq_len, d, n_heads, false, 0);
            let proj = linear_apply(&attn_out, seq_len, &layer.self_attn.o_proj);
            add_inplace(&mut x, &proj);

            let normed2 = rms_norm(&x, &layer.norm2, d, 1e-6);
            let mut h = linear_apply(&normed2, seq_len, &layer.ffn.w1);
            gelu_exact_inplace(&mut h);
            let ffn_out = linear_apply(&h, seq_len, &layer.ffn.w2);
            add_inplace(&mut x, &ffn_out);
        }

        let hidden = rms_norm(&x, &self.encoder_final_norm, d, 1e-6);
        let mut cross_kv = Vec::with_capacity(self.decoder_layers.len());
        for dlayer in &self.decoder_layers {
            let ck = linear_apply(&hidden, seq_len, &dlayer.cross_attn.k_proj);
            let cv = linear_apply(&hidden, seq_len, &dlayer.cross_attn.v_proj);
            cross_kv.push((ck, cv));
        }

        EncoderState {
            seq_len,
            hidden,
            cross_kv,
        }
    }

    pub fn new_kv_cache(&self) -> DecoderKvCache {
        DecoderKvCache {
            layers: vec![(Vec::new(), Vec::new(), 0); self.decoder_layers.len()],
        }
    }

    /// Performs one incremental autoregressive decoder step using cached K/V states
    /// and returns `(vocab_logits, mean_cross_attention)`.
    pub fn decode_step(
        &self,
        token_id: u32,
        step_pos: usize,
        enc: &EncoderState,
        cache: &mut DecoderKvCache,
    ) -> (Vec<f32>, Vec<f32>) {
        let d = self.header.config.d_model;
        let n_heads = self.header.config.n_heads;
        let scale = (d as f32).sqrt();

        let idx = (token_id as usize).min(self.header.config.vocab_size - 1);
        let mut x = self.shared_embed[idx * d..(idx + 1) * d]
            .iter()
            .map(|&v| v * scale)
            .collect::<Vec<f32>>();
        add_sinusoidal_pos(&mut x, 1, d, step_pos);

        let mut cross_attn_weights = vec![0.0f32; enc.seq_len];

        for (li, layer) in self.decoder_layers.iter().enumerate() {
            let normed1 = rms_norm(&x, &layer.norm1, d, 1e-6);
            let q = linear_apply(&normed1, 1, &layer.self_attn.q_proj);
            let k_cur = linear_apply(&normed1, 1, &layer.self_attn.k_proj);
            let v_cur = linear_apply(&normed1, 1, &layer.self_attn.v_proj);

            let (ref mut ck_buf, ref mut cv_buf, ref mut k_len) = cache.layers[li];
            ck_buf.extend_from_slice(&k_cur);
            cv_buf.extend_from_slice(&v_cur);
            *k_len += 1;

            let (self_out, _) =
                multi_head_attention(&q, ck_buf, cv_buf, 1, *k_len, d, n_heads, false, 0);
            let self_proj = linear_apply(&self_out, 1, &layer.self_attn.o_proj);
            add_inplace(&mut x, &self_proj);

            let normed2 = rms_norm(&x, &layer.norm2, d, 1e-6);
            let cq = linear_apply(&normed2, 1, &layer.cross_attn.q_proj);
            let (ref enc_k, ref enc_v) = enc.cross_kv[li];
            let (cross_out, attn_probs) =
                multi_head_attention(&cq, enc_k, enc_v, 1, enc.seq_len, d, n_heads, false, 0);
            if li + 1 == self.decoder_layers.len() {
                cross_attn_weights = attn_probs;
            }
            let cross_proj = linear_apply(&cross_out, 1, &layer.cross_attn.o_proj);
            add_inplace(&mut x, &cross_proj);

            let normed3 = rms_norm(&x, &layer.norm3, d, 1e-6);
            let mut h = linear_apply(&normed3, 1, &layer.ffn.w1);
            gelu_exact_inplace(&mut h);
            let ffn_out = linear_apply(&h, 1, &layer.ffn.w2);
            add_inplace(&mut x, &ffn_out);
        }

        let final_hidden = rms_norm(&x, &self.decoder_final_norm, d, 1e-6);
        // Tied output projection: [1, d] @ shared_embed^T [vocab, d]
        let logits = linear_matmul(
            &final_hidden,
            1,
            d,
            &self.shared_embed,
            self.header.config.vocab_size,
            None,
        );
        (logits, cross_attn_weights)
    }
}

fn linear_apply(x: &[f32], rows: usize, lin: &LinearWeights) -> Vec<f32> {
    linear_matmul(
        x,
        rows,
        lin.in_dim,
        &lin.weight,
        lin.out_dim,
        lin.bias.as_deref(),
    )
}

fn init_attn(d_model: usize, rng: &mut u64) -> AttentionBlock {
    let scale = 1.0f32 / (d_model as f32).sqrt();
    AttentionBlock {
        q_proj: LinearWeights {
            weight: init_normal(d_model * d_model, scale, rng),
            bias: None,
            out_dim: d_model,
            in_dim: d_model,
        },
        k_proj: LinearWeights {
            weight: init_normal(d_model * d_model, scale, rng),
            bias: None,
            out_dim: d_model,
            in_dim: d_model,
        },
        v_proj: LinearWeights {
            weight: init_normal(d_model * d_model, scale, rng),
            bias: None,
            out_dim: d_model,
            in_dim: d_model,
        },
        o_proj: LinearWeights {
            weight: init_normal(d_model * d_model, scale, rng),
            bias: None,
            out_dim: d_model,
            in_dim: d_model,
        },
    }
}

fn init_ffn(d_model: usize, d_ff: usize, rng: &mut u64) -> FfnBlock {
    let s1 = 1.0f32 / (d_model as f32).sqrt();
    let s2 = 1.0f32 / (d_ff as f32).sqrt();
    FfnBlock {
        w1: LinearWeights {
            weight: init_normal(d_ff * d_model, s1, rng),
            bias: Some(vec![0.0; d_ff]),
            out_dim: d_ff,
            in_dim: d_model,
        },
        w2: LinearWeights {
            weight: init_normal(d_model * d_ff, s2, rng),
            bias: Some(vec![0.0; d_model]),
            out_dim: d_model,
            in_dim: d_ff,
        },
    }
}

fn init_normal(len: usize, std: f32, state: &mut u64) -> Vec<f32> {
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        let u1 = next_f32(state).clamp(1e-6, 0.999999);
        let u2 = next_f32(state);
        let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f32::consts::PI * u2).cos();
        out.push(z * std);
    }
    out
}

fn next_f32(state: &mut u64) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    ((*state >> 40) as f32) / ((1u64 << 24) as f32)
}

/// Saves a `ManyTonguesModel` atomically to `.mtw` binary format with SHA-256 checksum.
pub fn save_mtw_file(model: &ManyTonguesModel, path: &Path) -> Result<String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Create dir failed: {e}"))
        })?;
    }

    let mut payload = Vec::<u8>::new();
    let mut metas = Vec::<TensorMeta>::new();

    let mut push_tensor = |name: String, shape: Vec<usize>, data: &[f32]| {
        let offset = payload.len();
        for &val in data {
            payload.extend_from_slice(&val.to_le_bytes());
        }
        let nbytes = payload.len() - offset;
        metas.push(TensorMeta {
            name,
            shape,
            offset,
            nbytes,
        });
    };

    let cfg = &model.header.config;
    push_tensor(
        "shared_embed".to_string(),
        vec![cfg.vocab_size, cfg.d_model],
        &model.shared_embed,
    );
    for (i, layer) in model.encoder_layers.iter().enumerate() {
        push_tensor(format!("enc.{i}.norm1"), vec![cfg.d_model], &layer.norm1);
        push_attn(&mut push_tensor, &format!("enc.{i}.self"), cfg.d_model, &layer.self_attn);
        push_tensor(format!("enc.{i}.norm2"), vec![cfg.d_model], &layer.norm2);
        push_ffn(&mut push_tensor, &format!("enc.{i}.ffn"), cfg.d_model, cfg.d_ff, &layer.ffn);
    }
    push_tensor("enc.final_norm".to_string(), vec![cfg.d_model], &model.encoder_final_norm);

    for (i, layer) in model.decoder_layers.iter().enumerate() {
        push_tensor(format!("dec.{i}.norm1"), vec![cfg.d_model], &layer.norm1);
        push_attn(&mut push_tensor, &format!("dec.{i}.self"), cfg.d_model, &layer.self_attn);
        push_tensor(format!("dec.{i}.norm2"), vec![cfg.d_model], &layer.norm2);
        push_attn(&mut push_tensor, &format!("dec.{i}.cross"), cfg.d_model, &layer.cross_attn);
        push_tensor(format!("dec.{i}.norm3"), vec![cfg.d_model], &layer.norm3);
        push_ffn(&mut push_tensor, &format!("dec.{i}.ffn"), cfg.d_model, cfg.d_ff, &layer.ffn);
    }
    push_tensor("dec.final_norm".to_string(), vec![cfg.d_model], &model.decoder_final_norm);

    let payload_sha256 = hex::encode(Sha256::digest(&payload));
    let mut header = model.header.clone();
    header.schema_version = MTW_SCHEMA_VERSION.to_string();
    header.payload_sha256 = payload_sha256.clone();
    header.tensors = metas;

    let header_bytes = serde_json::to_vec(&header).map_err(|e| {
        ManyTonguesError::new(ErrorCode::ModelLoadFailure, format!("Serialize header: {e}"))
    })?;
    let header_len = header_bytes.len() as u64;

    let tmp = path.with_extension("mtw.tmp");
    {
        let mut f = File::create(&tmp).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Create temp mtw: {e}"))
        })?;
        f.write_all(MTW_MAGIC).and_then(|_| f.write_all(&header_len.to_le_bytes()))
            .and_then(|_| f.write_all(&header_bytes))
            .and_then(|_| f.write_all(&payload))
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Write mtw: {e}")))?;
    }
    fs::rename(&tmp, path).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Rename mtw: {e}"))
    })?;

    Ok(payload_sha256)
}

fn push_attn<F>(push: &mut F, prefix: &str, d_model: usize, attn: &AttentionBlock)
where
    F: FnMut(String, Vec<usize>, &[f32]),
{
    push(format!("{prefix}.q"), vec![d_model, d_model], &attn.q_proj.weight);
    push(format!("{prefix}.k"), vec![d_model, d_model], &attn.k_proj.weight);
    push(format!("{prefix}.v"), vec![d_model, d_model], &attn.v_proj.weight);
    push(format!("{prefix}.o"), vec![d_model, d_model], &attn.o_proj.weight);
}

fn push_ffn<F>(push: &mut F, prefix: &str, d_model: usize, d_ff: usize, ffn: &FfnBlock)
where
    F: FnMut(String, Vec<usize>, &[f32]),
{
    push(format!("{prefix}.w1"), vec![d_ff, d_model], &ffn.w1.weight);
    if let Some(b) = &ffn.w1.bias {
        push(format!("{prefix}.b1"), vec![d_ff], b);
    }
    push(format!("{prefix}.w2"), vec![d_model, d_ff], &ffn.w2.weight);
    if let Some(b) = &ffn.w2.bias {
        push(format!("{prefix}.b2"), vec![d_model], b);
    }
}

/// Loads and checksum-verifies an `.mtw` binary model file.
pub fn load_mtw_file(path: &Path) -> Result<ManyTonguesModel> {
    let mut f = File::open(path).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::ModelLoadFailure,
            format!("Cannot open model {}: {e}", path.display()),
        )
    })?;
    let mut magic = [0u8; 4];
    f.read_exact(&mut magic).map_err(|e| {
        ManyTonguesError::new(ErrorCode::ModelLoadFailure, format!("Read magic failed: {e}"))
    })?;
    if &magic != MTW_MAGIC {
        return Err(ManyTonguesError::new(
            ErrorCode::ModelLoadFailure,
            format!("Invalid MTW magic in {}", path.display()),
        ));
    }
    let mut len_buf = [0u8; 8];
    f.read_exact(&mut len_buf).map_err(|e| {
        ManyTonguesError::new(ErrorCode::ModelLoadFailure, format!("Read header len failed: {e}"))
    })?;
    let header_len = u64::from_le_bytes(len_buf) as usize;
    let mut header_bytes = vec![0u8; header_len];
    f.read_exact(&mut header_bytes).map_err(|e| {
        ManyTonguesError::new(ErrorCode::ModelLoadFailure, format!("Read header failed: {e}"))
    })?;
    let header: MtwHeader = serde_json::from_slice(&header_bytes).map_err(|e| {
        ManyTonguesError::new(ErrorCode::ModelLoadFailure, format!("Header JSON invalid: {e}"))
    })?;
    if header.schema_version != MTW_SCHEMA_VERSION {
        return Err(ManyTonguesError::new(
            ErrorCode::InvalidSchemaVersion,
            format!("Unsupported weights schema '{}'", header.schema_version),
        ));
    }
    header.config.validate()?;

    let mut payload = Vec::new();
    f.read_to_end(&mut payload).map_err(|e| {
        ManyTonguesError::new(ErrorCode::ModelLoadFailure, format!("Read payload failed: {e}"))
    })?;
    let actual_sha = hex::encode(Sha256::digest(&payload));
    if actual_sha != header.payload_sha256 {
        return Err(ManyTonguesError::new(
            ErrorCode::ArtifactChecksumMismatch,
            format!(
                "Model payload checksum mismatch: expected {}, got {}",
                header.payload_sha256, actual_sha
            ),
        ));
    }

    let tensor_map: HashMap<&str, &TensorMeta> = header
        .tensors
        .iter()
        .map(|t| (t.name.as_str(), t))
        .collect();

    let take_f32 = |name: &str, expected_elems: usize| -> Result<Vec<f32>> {
        let meta = tensor_map.get(name).ok_or_else(|| {
            ManyTonguesError::new(ErrorCode::ModelLoadFailure, format!("Missing tensor '{name}'"))
        })?;
        if meta.offset + meta.nbytes > payload.len() || meta.nbytes != expected_elems * 4 {
            return Err(ManyTonguesError::new(
                ErrorCode::ModelLoadFailure,
                format!("Tensor '{name}' size mismatch"),
            ));
        }
        let slice = &payload[meta.offset..meta.offset + meta.nbytes];
        let mut out = Vec::with_capacity(expected_elems);
        for chunk in slice.chunks_exact(4) {
            out.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
        }
        Ok(out)
    };

    let cfg = &header.config;
    let shared_embed = take_f32("shared_embed", cfg.vocab_size * cfg.d_model)?;

    let mut encoder_layers = Vec::with_capacity(cfg.n_encoder_layers);
    for i in 0..cfg.n_encoder_layers {
        encoder_layers.push(EncoderLayer {
            norm1: take_f32(&format!("enc.{i}.norm1"), cfg.d_model)?,
            self_attn: load_attn(&take_f32, &format!("enc.{i}.self"), cfg.d_model)?,
            norm2: take_f32(&format!("enc.{i}.norm2"), cfg.d_model)?,
            ffn: load_ffn(&take_f32, &format!("enc.{i}.ffn"), cfg.d_model, cfg.d_ff)?,
        });
    }
    let encoder_final_norm = take_f32("enc.final_norm", cfg.d_model)?;

    let mut decoder_layers = Vec::with_capacity(cfg.n_decoder_layers);
    for i in 0..cfg.n_decoder_layers {
        decoder_layers.push(DecoderLayer {
            norm1: take_f32(&format!("dec.{i}.norm1"), cfg.d_model)?,
            self_attn: load_attn(&take_f32, &format!("dec.{i}.self"), cfg.d_model)?,
            norm2: take_f32(&format!("dec.{i}.norm2"), cfg.d_model)?,
            cross_attn: load_attn(&take_f32, &format!("dec.{i}.cross"), cfg.d_model)?,
            norm3: take_f32(&format!("dec.{i}.norm3"), cfg.d_model)?,
            ffn: load_ffn(&take_f32, &format!("dec.{i}.ffn"), cfg.d_model, cfg.d_ff)?,
        });
    }
    let decoder_final_norm = take_f32("dec.final_norm", cfg.d_model)?;

    Ok(ManyTonguesModel {
        model_sha256: actual_sha,
        header,
        shared_embed,
        encoder_layers,
        encoder_final_norm,
        decoder_layers,
        decoder_final_norm,
    })
}

fn load_attn<'a, F>(take: &F, prefix: &str, d: usize) -> Result<AttentionBlock>
where
    F: Fn(&str, usize) -> Result<Vec<f32>>,
{
    Ok(AttentionBlock {
        q_proj: LinearWeights {
            weight: take(&format!("{prefix}.q"), d * d)?,
            bias: None,
            out_dim: d,
            in_dim: d,
        },
        k_proj: LinearWeights {
            weight: take(&format!("{prefix}.k"), d * d)?,
            bias: None,
            out_dim: d,
            in_dim: d,
        },
        v_proj: LinearWeights {
            weight: take(&format!("{prefix}.v"), d * d)?,
            bias: None,
            out_dim: d,
            in_dim: d,
        },
        o_proj: LinearWeights {
            weight: take(&format!("{prefix}.o"), d * d)?,
            bias: None,
            out_dim: d,
            in_dim: d,
        },
    })
}

fn load_ffn<'a, F>(take: &F, prefix: &str, d: usize, d_ff: usize) -> Result<FfnBlock>
where
    F: Fn(&str, usize) -> Result<Vec<f32>>,
{
    Ok(FfnBlock {
        w1: LinearWeights {
            weight: take(&format!("{prefix}.w1"), d_ff * d)?,
            bias: take(&format!("{prefix}.b1"), d_ff).ok(),
            out_dim: d_ff,
            in_dim: d,
        },
        w2: LinearWeights {
            weight: take(&format!("{prefix}.w2"), d * d_ff)?,
            bias: take(&format!("{prefix}.b2"), d).ok(),
            out_dim: d,
            in_dim: d_ff,
        },
    })
}
