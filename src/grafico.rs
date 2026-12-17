use crate::demo::DEMO_JSON;
use crate::nucleo::plan_json;

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn grafico_svg() -> String {
    let r = plan_json(DEMO_JSON, "en").expect("demo is valid");
    let mut items = r.items.clone();
    items.sort_by(|a, b| b.score.cmp(&a.score));
    let (w, row_h) = (880, 44);
    let h = 96 + items.len() * row_h;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" font-family=\"sans-serif\" role=\"img\" aria-label=\"ARA 1319 selection gains\">\n<rect width=\"{w}\" height=\"{h}\" rx=\"24\" fill=\"#171106\"/>\n<text x=\"24\" y=\"42\" font-size=\"22\" font-weight=\"700\" fill=\"#f4f1ea\">ARA 1319 · Variety gain by selected fragment</text>\n");
    for (i, it) in items.iter().enumerate() {
        let y = 76 + i * row_h;
        let bw = 460 * it.score / 100;
        out.push_str(&format!(
            "<text x=\"24\" y=\"{}\" font-size=\"15\" fill=\"#e8e2d4\">{}</text><rect x=\"330\" y=\"{y}\" width=\"460\" height=\"22\" rx=\"11\" fill=\"#ffffff22\"/><rect x=\"330\" y=\"{y}\" width=\"{bw}\" height=\"22\" rx=\"11\" fill=\"#e8b93c\"/><text x=\"806\" y=\"{}\" font-size=\"15\" font-weight=\"700\" fill=\"#e8b93c\">{}</text>\n",
            y + 17, esc(&it.title), y + 17, it.score));
    }
    out.push_str("</svg>\n");
    out
}
