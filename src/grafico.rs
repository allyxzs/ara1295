use crate::nucleo::{analyze, Process};

/// Health bars per shop process, deterministic byte-for-byte.
pub fn chart_svg(processes: &[Process]) -> String {
    let s = analyze(processes).expect("demo processes are valid");
    let colors = |st: &str| match st {
        "thriving" => "#10b981",
        "stable" => "#34d399",
        "watch" => "#facc15",
        _ => "#ef4444",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Shop process health\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#04120c\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#ecfdf5\">ARA 1295 — Process health (0-100)</text>\n");
    for (i, a) in s.ranking.iter().enumerate() {
        let y = 86 + i * 64;
        let w = a.health / 100.0 * 460.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#a7f3d0\">{}</text>",
            y + 22, a.name
        ));
        out.push_str(&format!(
            "<rect x=\"240\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>",
            y, w, colors(a.status)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.1} {}</text>\n",
            252.0 + w, y + 22, a.health, a.status
        ));
    }
    out.push_str("</svg>\n");
    out
}
