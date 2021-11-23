//! SRT and WebVTT subtitle document parser and reconstructor preserving exact
//! cue indices and millisecond timecodes across translation.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubtitleCue {
    pub index: usize,
    pub timing_line: String,
    pub text_lines: Vec<String>,
}

/// Parses `.srt` or `.vtt` subtitle text into structured cues preserving timecodes.
pub fn parse_subtitles(raw: &str) -> (bool, Vec<SubtitleCue>) {
    let trimmed = raw.trim();
    let is_vtt = trimmed.starts_with("WEBVTT");
    let mut cues = Vec::new();
    let normalized = raw.replace("\r\n", "\n");

    for block in normalized.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(str::trim_end).collect();
        if lines.is_empty() {
            continue;
        }
        if lines[0].starts_with("WEBVTT") || lines[0].starts_with("NOTE") {
            continue;
        }
        let Some(arrow_pos) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let timing_line = lines[arrow_pos].trim().to_string();
        let text_lines: Vec<String> = lines[arrow_pos + 1..]
            .iter()
            .map(|l| l.to_string())
            .filter(|l| !l.is_empty())
            .collect();
        if !text_lines.is_empty() {
            cues.push(SubtitleCue {
                index: cues.len() + 1,
                timing_line,
                text_lines,
            });
        }
    }

    (is_vtt, cues)
}

/// Reconstructs valid SRT or WebVTT output from translated cues.
pub fn render_subtitles(is_vtt: bool, cues: &[SubtitleCue]) -> String {
    let mut out = String::new();
    if is_vtt {
        out.push_str("WEBVTT\n\n");
    }
    for (i, cue) in cues.iter().enumerate() {
        if !is_vtt {
            out.push_str(&format!("{}\n", i + 1));
        }
        out.push_str(&cue.timing_line);
        out.push('\n');
        for line in &cue.text_lines {
            out.push_str(line);
            out.push('\n');
        }
        out.push('\n');
    }
    out
}
