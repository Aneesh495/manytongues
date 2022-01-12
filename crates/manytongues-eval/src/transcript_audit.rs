//! Subtitle & live transcript reading-speed (CPS), line-length, and timing cue
//! preservation auditor ensuring translated `.srt`/`.vtt` captions stay compliant.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleAuditFinding {
    pub cue_index: usize,
    pub duration_secs: f64,
    pub target_chars: usize,
    pub chars_per_sec: f64,
    pub max_line_chars: usize,
    pub exceeds_cps_limit: bool,
    pub exceeds_line_width: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptAuditReport {
    pub total_cues: usize,
    pub compliant_cues: usize,
    pub mean_cps: f64,
    pub max_cps: f64,
    pub compliance_rate: f64,
    pub findings: Vec<SubtitleAuditFinding>,
}

/// Parses an `HH:MM:SS,mmm --> HH:MM:SS,mmm` or WebVTT timing line into duration seconds.
pub fn parse_cue_duration_secs(timing_line: &str) -> f64 {
    let parts: Vec<&str> = timing_line.split("-->").collect();
    if parts.len() != 2 {
        return 2.0;
    }
    let start = parse_timestamp_secs(parts[0].trim()).unwrap_or(0.0);
    let end = parse_timestamp_secs(parts[1].trim()).unwrap_or(start + 2.0);
    (end - start).max(0.2)
}

fn parse_timestamp_secs(ts: &str) -> Option<f64> {
    let clean = ts.split_whitespace().next()?.replace(',', ".");
    let comps: Vec<&str> = clean.split(':').collect();
    match comps.len() {
        3 => {
            let h: f64 = comps[0].parse().ok()?;
            let m: f64 = comps[1].parse().ok()?;
            let s: f64 = comps[2].parse().ok()?;
            Some(h * 3600.0 + m * 60.0 + s)
        }
        2 => {
            let m: f64 = comps[0].parse().ok()?;
            let s: f64 = comps[1].parse().ok()?;
            Some(m * 60.0 + s)
        }
        _ => None,
    }
}

/// Audits translated subtitle cues against broadcast reading-speed (`max_cps`, typically 20.0)
/// and max single-line character width (`max_line_width`, typically 42).
pub fn audit_translated_subtitles(
    cues: &[(usize, String, String)], // (cue_index, timing_line, translated_text)
    max_cps: f64,
    max_line_width: usize,
) -> TranscriptAuditReport {
    let mut findings = Vec::with_capacity(cues.len());
    let mut compliant = 0usize;
    let mut cps_sum = 0.0_f64;
    let mut max_observed_cps = 0.0_f64;

    for (cue_index, timing, text) in cues {
        let dur = parse_cue_duration_secs(timing);
        let chars = text.chars().filter(|&c| c != '\n').count();
        let cps = chars as f64 / dur;
        let max_line = text
            .lines()
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0);
        let exceeds_cps_limit = cps > max_cps;
        let exceeds_line_width = max_line > max_line_width;
        if !exceeds_cps_limit && !exceeds_line_width {
            compliant += 1;
        }
        cps_sum += cps;
        if cps > max_observed_cps {
            max_observed_cps = cps;
        }
        findings.push(SubtitleAuditFinding {
            cue_index: *cue_index,
            duration_secs: dur,
            target_chars: chars,
            chars_per_sec: cps,
            max_line_chars: max_line,
            exceeds_cps_limit,
            exceeds_line_width,
        });
    }

    let n = cues.len().max(1) as f64;
    TranscriptAuditReport {
        total_cues: cues.len(),
        compliant_cues: compliant,
        mean_cps: cps_sum / n,
        max_cps: max_observed_cps,
        compliance_rate: compliant as f64 / n,
        findings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audits_subtitle_reading_speed_and_line_limits() {
        let cues = vec![
            (
                1,
                "00:00:01,000 --> 00:00:04,500".to_string(),
                "NovaCore reduces latency by 34.5%.".to_string(),
            ),
            (
                2,
                "00:00:05,000 --> 00:00:06,000".to_string(),
                "This line is far too dense and long for a single one-second broadcast subtitle window.".to_string(),
            ),
        ];
        let rep = audit_translated_subtitles(&cues, 20.0, 42);
        assert_eq!(rep.total_cues, 2);
        assert_eq!(rep.compliant_cues, 1);
        assert!(!rep.findings[0].exceeds_cps_limit);
        assert!(rep.findings[1].exceeds_cps_limit);
        assert!(rep.findings[1].exceeds_line_width);
    }
}
