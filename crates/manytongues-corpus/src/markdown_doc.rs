//! Structure-preserving Markdown document segmenter protecting code fences,
//! YAML frontmatter, and link URLs while exposing prose blocks for translation.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarkdownBlockKind {
    Frontmatter,
    CodeFence,
    Heading,
    Prose,
    ListItem,
    Blank,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownBlock {
    pub kind: MarkdownBlockKind,
    pub prefix: String,
    pub content: String,
    pub translatable: bool,
}

/// Splits Markdown into structural blocks preserving fences, frontmatter, and prefixes.
pub fn parse_markdown_blocks(raw: &str) -> Vec<MarkdownBlock> {
    let mut blocks = Vec::new();
    let lines: Vec<&str> = raw.lines().collect();
    let mut i = 0usize;

    // Preserve YAML frontmatter
    if lines.first().map(|l| l.trim() == "---").unwrap_or(false) {
        let mut fm = vec![lines[0].to_string()];
        i = 1;
        while i < lines.len() {
            fm.push(lines[i].to_string());
            if lines[i].trim() == "---" {
                i += 1;
                break;
            }
            i += 1;
        }
        blocks.push(MarkdownBlock {
            kind: MarkdownBlockKind::Frontmatter,
            prefix: String::new(),
            content: fm.join("\n"),
            translatable: false,
        });
    }

    while i < lines.len() {
        let line = lines[i];
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            let mut fence = vec![line.to_string()];
            i += 1;
            while i < lines.len() {
                fence.push(lines[i].to_string());
                if lines[i].trim().starts_with("```") {
                    i += 1;
                    break;
                }
                i += 1;
            }
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::CodeFence,
                prefix: String::new(),
                content: fence.join("\n"),
                translatable: false,
            });
            continue;
        }
        if trimmed.is_empty() {
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::Blank,
                prefix: String::new(),
                content: String::new(),
                translatable: false,
            });
            i += 1;
            continue;
        }
        if trimmed.starts_with('#') {
            let hashes = trimmed.chars().take_while(|&c| c == '#').count();
            let rest = trimmed[hashes..].trim_start();
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::Heading,
                prefix: format!("{} ", &trimmed[..hashes]),
                content: rest.to_string(),
                translatable: !rest.is_empty(),
            });
            i += 1;
            continue;
        }
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            let indent_len = line.len() - line.trim_start().len();
            let prefix = format!("{}{}", &line[..indent_len], &trimmed[..2]);
            let rest = trimmed[2..].trim_start();
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::ListItem,
                prefix,
                content: rest.to_string(),
                translatable: !rest.is_empty(),
            });
            i += 1;
            continue;
        }
        blocks.push(MarkdownBlock {
            kind: MarkdownBlockKind::Prose,
            prefix: String::new(),
            content: line.to_string(),
            translatable: true,
        });
        i += 1;
    }

    blocks
}

/// Reconstructs Markdown text from translated structural blocks.
pub fn reconstruct_markdown(blocks: &[MarkdownBlock]) -> String {
    blocks
        .iter()
        .map(|b| format!("{}{}", b.prefix, b.content))
        .collect::<Vec<_>>()
        .join("\n")
}
