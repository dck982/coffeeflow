//! Tracé d'une infusion simulée : CSV et SVG, sans dépendance.

use std::fmt::Write;
use std::path::Path;

use crate::metrics::Row;

pub fn csv(trace: &[Row]) -> String {
    let mut out = String::from(
        "t_s,pressure_bar,weight_g,pump_pct,setpoint_bar,flow_ml_s,net_flow_ml_s,cup_flow_g_s,phase,regulation\n",
    );
    let num = |v: f64| {
        if v.is_nan() {
            String::new()
        } else {
            format!("{v:.3}")
        }
    };
    for r in trace {
        let _ = writeln!(
            out,
            "{:.2},{:.3},{:.1},{:.0},{},{},{:.3},{},{},{}",
            r.t_s,
            r.pressure_bar,
            r.weight_g,
            r.pump_pct,
            num(r.setpoint_bar),
            num(r.flow_ml_s),
            r.net_flow_ml_s,
            num(r.cup_flow_g_s),
            r.phase,
            r.regulation
        );
    }
    out
}

/// Courbes de pression (0 à 10 bar), débit Digmesa (0 à 10 ml/s), commande
/// de pompe (0 à 100 %) et poids (0 à 25 g, sur la même hauteur) ; les
/// débuts de phase sont des filets verticaux.
pub fn svg(title: &str, trace: &[Row], phase_starts: &[(f64, String)]) -> String {
    let (width, height, margin) = (900.0, 420.0, 50.0);
    let t_max = trace.last().map_or(1.0, |r| r.t_s).max(1.0);
    let x = |t: f64| margin + t / t_max * (width - 2.0 * margin);
    let y = |v: f64, max: f64| height - margin - v.clamp(0.0, max) / max * (height - 2.0 * margin);
    let line = |value: &dyn Fn(&Row) -> f64, max: f64, color: &str| {
        let points: Vec<String> = trace
            .iter()
            .filter(|r| !value(r).is_nan())
            .map(|r| format!("{:.1},{:.1}", x(r.t_s), y(value(r), max)))
            .collect();
        format!(
            "<polyline fill=\"none\" stroke=\"{color}\" stroke-width=\"1.5\" points=\"{}\"/>",
            points.join(" ")
        )
    };
    let mut body = String::new();
    for (t, name) in phase_starts {
        let _ = write!(
            body,
            "<line x1=\"{0:.1}\" x2=\"{0:.1}\" y1=\"{1}\" y2=\"{2}\" stroke=\"#bbb\"/>\
             <text x=\"{0:.1}\" y=\"{3}\" font-size=\"11\" fill=\"#666\">{4}</text>",
            x(*t),
            margin,
            height - margin,
            margin - 6.0,
            name
        );
    }
    body.push_str(&line(&|r| r.pressure_bar, 10.0, "#1f77b4"));
    body.push_str(&line(&|r| r.flow_ml_s, 10.0, "#d62728"));
    body.push_str(&line(&|r| r.pump_pct, 100.0, "#999999"));
    body.push_str(&line(&|r| r.weight_g, 25.0, "#2ca02c"));
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         style=\"border:1px solid #ccc\"><text x=\"{margin}\" y=\"16\" font-size=\"13\">{title}</text>\
         {body}<text x=\"{margin}\" y=\"{}\" font-size=\"11\">0 à {t_max:.0} s ; pression 0-10 bar (bleu), \
         débit Digmesa 0-10 ml/s (rouge), pompe 0-100 % (gris), poids 0-25 g (vert)</text></svg>\n",
        height - 15.0
    )
}

pub fn write(dir: &Path, stem: &str, trace: &[Row], title: &str, phase_starts: &[(f64, String)]) {
    if let Err(e) = std::fs::create_dir_all(dir) {
        eprintln!("{} : {e}", dir.display());
        return;
    }
    for (ext, text) in [
        ("csv", csv(trace)),
        ("svg", svg(title, trace, phase_starts)),
    ] {
        let path = dir.join(format!("{stem}.{ext}"));
        if let Err(e) = std::fs::write(&path, text) {
            eprintln!("{} : {e}", path.display());
        }
    }
}
