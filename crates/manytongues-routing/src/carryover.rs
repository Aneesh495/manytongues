//! Document-boundary carryover context manager maintaining style, terminology,
//! and preceding-segment context without overflowing model context limits.

use std::collections::{BTreeMap, VecDeque};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CarryoverEntry {
    pub segment_index: usize,
    pub source_text: String,
    pub target_text: String,
}

/// Bounded sliding context window across multi-sentence documents.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CarryoverWindow {
    pub max_segments: usize,
    pub max_chars: usize,
    pub entries: VecDeque<CarryoverEntry>,
    pub locked_terms: BTreeMap<String, String>,
}

impl CarryoverWindow {
    pub fn new(max_segments: usize, max_chars: usize) -> Self {
        Self {
            max_segments: max_segments.max(1),
            max_chars: max_chars.max(64),
            entries: VecDeque::new(),
            locked_terms: BTreeMap::new(),
        }
    }

    /// Appends a completed segment translation and evicts oldest context beyond configured bounds.
    pub fn push_segment(&mut self, segment_index: usize, source_text: String, target_text: String) {
        self.entries.push_back(CarryoverEntry {
            segment_index,
            source_text,
            target_text,
        });
        while self.entries.len() > self.max_segments || self.total_chars() > self.max_chars {
            if self.entries.len() <= 1 {
                break;
            }
            self.entries.pop_front();
        }
    }

    /// Records a terminology choice to keep consistent across remaining document segments.
    pub fn lock_term(&mut self, source_term: impl Into<String>, target_term: impl Into<String>) {
        self.locked_terms
            .insert(source_term.into(), target_term.into());
    }

    /// Formats compact preceding context string for carryover conditioning.
    pub fn format_prefix(&self) -> String {
        if self.entries.is_empty() {
            return String::new();
        }
        self.entries
            .iter()
            .map(|e| e.source_text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn total_chars(&self) -> usize {
        self.entries
            .iter()
            .map(|e| e.source_text.len() + e.target_text.len())
            .sum()
    }
}
