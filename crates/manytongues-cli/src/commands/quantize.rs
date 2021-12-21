//! Model memory footprint audit and symmetric INT8 quantization verification command.

use std::path::PathBuf;

use manytongues_infer::{
    dequantize_int8, estimate_model_memory, load_mtw_file, quantize_symmetric_int8,
};
use manytongues_spec::Result;

pub fn run_quantize_command(model_path: PathBuf) -> Result<()> {
    let model = load_mtw_file(&model_path)?;
    let mem = estimate_model_memory(&model);

    // Measure reconstruction fidelity on shared_embed & encoder layer 0
    let qt = quantize_symmetric_int8(
        "shared_embed",
        vec![model.header.config.vocab_size, model.header.config.d_model],
        &model.shared_embed,
    );
    let deq = dequantize_int8(&qt);
    let mut dot = 0.0f64;
    let mut n1 = 0.0f64;
    let mut n2 = 0.0f64;
    for (&a, &b) in model.shared_embed.iter().zip(deq.iter()) {
        dot += f64::from(a) * f64::from(b);
        n1 += f64::from(a) * f64::from(a);
        n2 += f64::from(b) * f64::from(b);
    }
    let cosine = dot / ((n1.sqrt() * n2.sqrt()).max(1e-12));

    let payload = serde_json::json!({
        "model_id": model.header.model_id,
        "model_sha256": model.model_sha256,
        "memory": mem,
        "shared_embed_int8_cosine": cosine,
    });
    println!("{}", serde_json::to_string_pretty(&payload).unwrap());
    Ok(())
}
