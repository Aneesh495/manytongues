//! Learned SentencePiece-compatible Unigram and BPE subword vocabulary trainer,
//! Viterbi encoder/decoder with byte fallback, control tokens, and independent
//! tokenization/lexicon evaluation.

pub mod bpe;
pub mod bpe_trainer_v2;
pub mod coverage;
pub mod eval;
pub mod ibm1;
pub mod lexicon_io;
pub mod multilingual_stats;
pub mod phrase_table;
pub mod serialize;
pub mod specials;
pub mod subword_compare;
pub mod subword_reg;
pub mod tokenizer_bench;
pub mod trie;
pub mod unigram;
pub mod vocab_diff;

pub use bpe::{BpeMergeRule, BpeModel};
pub use bpe_trainer_v2::{ByteBpeMerge, ByteLevelBpeModel};
pub use coverage::{analyze_vocab_health, VocabHealthReport};
pub use eval::{evaluate_tokenization, LanguageTokenStats, LexiconCoverageReport, TokenizationEvalReport};
pub use ibm1::{extract_symmetrized_lexicon, IbmModel1, LexiconEntry};
pub use lexicon_io::{load_lexicon_file, save_lexicon_file, BilingualLexiconArtifact, LEXICON_SCHEMA_VERSION};
pub use multilingual_stats::{analyze_piece_script_affinity, VocabScriptShareReport};
pub use phrase_table::{extract_phrase_table, symmetrize_alignments, PhraseEntry};
pub use serialize::{load_vocab_file, save_vocab_file, VOCAB_SCHEMA_VERSION};
pub use specials::{ControlTokenSet, SpecialIds, SPECIAL_BYTE_OFFSET};
pub use subword_compare::{compute_crosslingual_token_sharing, CrossLingualSharingReport};
pub use subword_reg::sample_subword_regularization;
pub use tokenizer_bench::{benchmark_tokenizers, ScriptTokenizerMetrics, TokenizerBenchmarkReport};
pub use trie::SubwordTrie;
pub use unigram::{TrainerConfig, UnigramPiece, UnigramVocab};
pub use vocab_diff::{diff_vocabs, VocabDiffReport};
