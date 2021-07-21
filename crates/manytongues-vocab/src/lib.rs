//! Learned SentencePiece-compatible Unigram and BPE subword vocabulary trainer,
//! Viterbi encoder/decoder with byte fallback, control tokens, and independent
//! tokenization/lexicon evaluation.

pub mod bpe;
pub mod eval;
pub mod serialize;
pub mod specials;
pub mod unigram;

pub use bpe::{BpeMergeRule, BpeModel};
pub use eval::{evaluate_tokenization, LanguageTokenStats, LexiconCoverageReport, TokenizationEvalReport};
pub use serialize::{load_vocab_file, save_vocab_file, VOCAB_SCHEMA_VERSION};
pub use specials::{ControlTokenSet, SpecialIds, SPECIAL_BYTE_OFFSET};
pub use unigram::{TrainerConfig, UnigramPiece, UnigramVocab};
