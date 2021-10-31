//! Incremental UTF-8 byte-fallback streaming decoder buffering incomplete multibyte
//! codepoints until complete scalar values are available for SSE emission.

use manytongues_vocab::{ControlTokenSet, UnigramVocab};

const SPIECE_UNDERLINE: char = '\u{2581}';

/// Incremental token-by-token decoder ensuring partial `<0xXX>` byte-fallback sequences
/// never emit U+FFFD replacement characters mid-stream.
#[derive(Debug, Default)]
pub struct StreamingDecoderState {
    pending_bytes: Vec<u8>,
    emitted_text: String,
    first_piece: bool,
}

impl StreamingDecoderState {
    pub fn new() -> Self {
        Self {
            pending_bytes: Vec::new(),
            emitted_text: String::new(),
            first_piece: true,
        }
    }

    /// Pushes one decoded subword token ID and returns newly valid UTF-8 delta text.
    pub fn push_token(&mut self, vocab: &UnigramVocab, token_id: u32) -> String {
        let Some(piece) = vocab.id_to_token(token_id) else {
            return String::new();
        };
        if let Some(b) = ControlTokenSet::parse_byte_token(piece) {
            self.pending_bytes.push(b);
            return self.drain_valid_utf8();
        }
        if vocab.is_control_id(token_id) {
            if piece.starts_with('⟦') {
                let mut delta = self.drain_valid_utf8();
                if !self.emitted_text.is_empty() && !self.emitted_text.ends_with(' ') {
                    delta.push(' ');
                    self.emitted_text.push(' ');
                }
                delta.push_str(piece);
                self.emitted_text.push_str(piece);
                return delta;
            }
            return String::new();
        }

        // Flush any completed bytes before appending piece
        let mut delta = self.drain_valid_utf8();
        let converted = piece.replace(SPIECE_UNDERLINE, " ");
        let slice = if self.first_piece {
            self.first_piece = false;
            converted.trim_start().to_string()
        } else {
            converted
        };
        delta.push_str(&slice);
        self.emitted_text.push_str(&slice);
        delta
    }

    /// Flushes any remaining bytes at EOS, replacing truncated invalid trailing bytes if any.
    pub fn finish(&mut self) -> String {
        if self.pending_bytes.is_empty() {
            return String::new();
        }
        let tail = String::from_utf8_lossy(&self.pending_bytes).into_owned();
        self.pending_bytes.clear();
        self.emitted_text.push_str(&tail);
        tail
    }

    pub fn full_text(&self) -> &str {
        &self.emitted_text
    }

    fn drain_valid_utf8(&mut self) -> String {
        if self.pending_bytes.is_empty() {
            return String::new();
        }
        match std::str::from_utf8(&self.pending_bytes) {
            Ok(valid) => {
                let out = valid.replace(SPIECE_UNDERLINE, " ");
                let trimmed = if self.first_piece && !out.is_empty() {
                    self.first_piece = false;
                    out.trim_start().to_string()
                } else {
                    out
                };
                self.pending_bytes.clear();
                self.emitted_text.push_str(&trimmed);
                trimmed
            }
            Err(err) => {
                let up_to = err.valid_up_to();
                if up_to == 0 {
                    return String::new();
                }
                let valid = std::str::from_utf8(&self.pending_bytes[..up_to])
                    .unwrap_or("")
                    .replace(SPIECE_UNDERLINE, " ");
                self.pending_bytes.drain(..up_to);
                self.emitted_text.push_str(&valid);
                valid
            }
        }
    }
}
