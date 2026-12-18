//! Deterministic SVG chart: aperture by telescope.
use crate::nucleo::{filter, Filter};

pub fn chart_svg() -> String {
    let list = filter(&Filter::default());
    let (w, pad) = (960.0, 170.0);
    let row = 34.0;
    let h = 70.0 + row * list.len() as f64;
    let max = list.iter().map(|t| t.aperture_m).fold(0.0f64, f64::max).max(1.0);
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\">", w, h);
    s += &format!("<rect width=\"{}\" height=\"{}\" rx=\"18\" fill=\"#0b0d14\"/>", w, h);
    s += "<text x=\"24\" y=\"36\" fill=\"#eef1f8\" font-size=\"19\" font-weight=\"bold\">Aperture by space telescope (m) — ARA 1483</text>";
    for (i, t) in list.iter().enumerate() {
        let y = 56.0 + row * i as f64;
        let bw = (w - pad - 90.0) * t.aperture_m / max;
        let col = if t.status == "active" { "#facc15" } else { "#38bdf8" };
        s += &format!("<text x=\"{}\" y=\"{:.0}\" text-anchor=\"end\" fill=\"#c6cce0\" font-size=\"14\">{}</text>", pad - 12.0, y + 16.0, t.name);
        s += &format!("<rect x=\"{}\" y=\"{:.0}\" width=\"{:.1}\" height=\"18\" rx=\"9\" fill=\"{}\"/>", pad, y, bw.max(2.0), col);
        s += &format!("<text x=\"{:.1}\" y=\"{:.0}\" fill=\"#eef1f8\" font-size=\"13\">{}</text>", pad + bw + 8.0, y + 15.0, t.aperture_m);
    }
    s += "</svg>\n";
    s
}
