//! Self-contained SVG reliability curve and multi-seed chrF++ comparison chart
//! generators embedded cleanly in Markdown reports and standalone evaluation bundles.

use crate::qe::QeCalibrationReport;

/// Renders a standalone 360x260 SVG reliability diagram (`confidence` vs `empirical quality`)
/// alongside the dashed diagonal perfect-calibration line and ECE annotation.
pub fn render_reliability_svg(
    conf_emp_pairs: &[(f64, f64)],
    report: &QeCalibrationReport,
    title: &str,
) -> String {
    let mut svg = String::with_capacity(2048);
    svg.push_str(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 260" width="360" height="260">"#);
    svg.push('\n');
    svg.push_str(r##"<rect width="360" height="260" fill="#faf9f6" rx="8"/>"##);
    svg.push('\n');
    svg.push_str(&format!(
        r##"<text x="180" y="20" text-anchor="middle" font-family="sans-serif" font-size="12" font-weight="bold" fill="#171a21">{}</text>"##,
        escape_xml(title)
    ));
    svg.push_str(
        r##"<line x1="48" y1="36" x2="48" y2="216" stroke="#d9d3c7" stroke-width="1.5"/>
<line x1="48" y1="216" x2="328" y2="216" stroke="#d9d3c7" stroke-width="1.5"/>
<line x1="48" y1="216" x2="328" y2="36" stroke="#5a606d" stroke-dasharray="4 4" stroke-width="1.2"/>"##,
    );

    let n_bins = report.num_bins.clamp(2, 10);
    let mut bins: Vec<(f64, f64, usize)> = vec![(0.0, 0.0, 0); n_bins];
    for &(conf, emp) in conf_emp_pairs {
        let idx = ((conf.clamp(0.0, 0.9999)) * n_bins as f64).floor() as usize;
        let b = &mut bins[idx.min(n_bins - 1)];
        b.0 += conf;
        b.1 += emp;
        b.2 += 1;
    }

    let mut poly_pts = Vec::new();
    for (sum_c, sum_e, count) in bins {
        if count == 0 {
            continue;
        }
        let mean_conf = sum_c / count as f64;
        let mean_emp = sum_e / count as f64;
        let x = 48.0 + mean_conf * 280.0;
        let y = 216.0 - mean_emp * 180.0;
        poly_pts.push(format!("{x:.1},{y:.1}"));
        svg.push_str(&format!(
            r##"<circle cx="{x:.1}" cy="{y:.1}" r="4.5" fill="#b8532a"/>
<text x="{:.1}" y="{:.1}" font-family="sans-serif" font-size="9" fill="#171a21">n={count}</text>"##,
            x + 6.0,
            y - 4.0,
        ));
    }
    if poly_pts.len() >= 2 {
        svg.push_str(&format!(
            r##"<polyline fill="none" stroke="#1d6b66" stroke-width="2" points="{}"/>"##,
            poly_pts.join(" ")
        ));
    }
    svg.push_str(&format!(
        r##"<text x="180" y="244" text-anchor="middle" font-family="sans-serif" font-size="10" fill="#5a606d">Predicted Confidence (ECE={:.4}, Brier={:.4})</text>"##,
        report.expected_calibration_error, report.brier_score
    ));
    svg.push_str("\n</svg>");
    svg
}

/// Renders a horizontal bar chart comparing chrF++ scores across seeds and baselines.
pub fn render_comparison_svg(bars: &[(String, f64, String)], title: &str) -> String {
    let h = 54 + bars.len() * 32;
    let max_val = bars
        .iter()
        .map(|(_, v, _)| *v)
        .fold(60.0_f64, f64::max);
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 460 {h}" width="460" height="{h}">"#
    );
    svg.push_str(&format!(
        r##"<rect width="460" height="{h}" fill="#faf9f6" rx="8"/>
<text x="230" y="22" text-anchor="middle" font-family="sans-serif" font-size="12" font-weight="bold" fill="#171a21">{}</text>"##,
        escape_xml(title)
    ));

    for (idx, (label, val, color)) in bars.iter().enumerate() {
        let y = 38 + idx * 32;
        let w = ((val / max_val.max(1.0)) * 220.0).max(4.0);
        svg.push_str(&format!(
            r##"<text x="10" y="{}" font-family="sans-serif" font-size="11" fill="#171a21">{}</text>
<rect x="175" y="{y}" width="{w:.1}" height="18" rx="3" fill="{}"/>
<text x="{:.1}" y="{}" font-family="monospace" font-size="11" fill="#171a21">{val:.1}</text>"##,
            y + 13,
            escape_xml(label),
            escape_xml(color),
            182.0 + w,
            y + 13
        ));
    }
    svg.push_str("\n</svg>");
    svg
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::qe::evaluate_qe_calibration;

    #[test]
    fn generates_valid_reliability_and_comparison_svg() {
        let pairs = [(0.2, 0.25), (0.8, 0.78)];
        let cal = evaluate_qe_calibration(&pairs, 5);
        let rel_svg = render_reliability_svg(&pairs, &cal, "QE Reliability");
        assert!(rel_svg.starts_with("<svg") && rel_svg.contains("ECE="));

        let bar_svg = render_comparison_svg(
            &[
                ("Seed 17".to_string(), 48.2, "#1d6b66".to_string()),
                ("Bilingual".to_string(), 43.1, "#b8532a".to_string()),
            ],
            "Model Comparison",
        );
        assert!(bar_svg.contains("<rect") && bar_svg.contains("Seed 17"));
    }
}
