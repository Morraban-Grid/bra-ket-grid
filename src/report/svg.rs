//! Static SVG charts with a light surface, one y axis and a legend.

use std::fmt::Write;

use super::bitstring;
use crate::engine::{Report, SweepPoint};
use crate::quantum::ChannelKind;

const WIDTH: f64 = 760.0;
const HEIGHT: f64 = 420.0;
const LEFT: f64 = 60.0;
const RIGHT: f64 = 740.0;
const TOP: f64 = 80.0;
const BOTTOM: f64 = 340.0;
/// Colour-blind-checked categorical order.
const COLORS: [&str; 5] = ["#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac"];
const INK: &str = "#191919";
const MUTED: &str = "#666666";
const GRID: &str = "#e5e5e5";

fn text(out: &mut String, x: f64, y: f64, anchor: &str, fill: &str, content: &str) {
    let _ = writeln!(
        out,
        r#"<text x="{x:.1}" y="{y:.1}" text-anchor="{anchor}" fill="{fill}">{content}</text>"#
    );
}

/// Surface, title, legend and a y axis from `low` to 1.
fn frame(title: &str, series: &[&str], low: f64, x_title: &str) -> String {
    let mut out = format!(
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" "#,
            r#"viewBox="0 0 {w} {h}" font-family="sans-serif" font-size="12">"#,
            "\n",
            r##"<rect width="{w}" height="{h}" fill="#ffffff"/>"##,
            "\n"
        ),
        w = WIDTH,
        h = HEIGHT
    );
    let _ = writeln!(
        out,
        r#"<text x="{LEFT}" y="28" font-size="16" font-weight="bold" fill="{INK}">{title}</text>"#
    );
    let mut x = LEFT;
    for (name, color) in series.iter().zip(COLORS) {
        let _ = writeln!(
            out,
            r#"<rect x="{x}" y="44" width="12" height="12" rx="3" fill="{color}"/>"#
        );
        text(&mut out, x + 17.0, 54.0, "start", INK, name);
        x += 40.0 + 6.5 * name.len() as f64;
    }
    for i in 0..=4 {
        let value = low + (1.0 - low) * f64::from(i) / 4.0;
        let y = BOTTOM - (BOTTOM - TOP) * f64::from(i) / 4.0;
        let _ = writeln!(
            out,
            r#"<line x1="{LEFT}" y1="{y}" x2="{RIGHT}" y2="{y}" stroke="{GRID}"/>"#
        );
        text(
            &mut out,
            LEFT - 8.0,
            y + 4.0,
            "end",
            MUTED,
            &format!("{value:.2}"),
        );
    }
    text(
        &mut out,
        (LEFT + RIGHT) / 2.0,
        HEIGHT - 16.0,
        "middle",
        MUTED,
        x_title,
    );
    out
}

fn height(value: f64, low: f64) -> f64 {
    BOTTOM - (BOTTOM - TOP) * ((value - low) / (1.0 - low)).clamp(0.0, 1.0)
}

fn line(out: &mut String, points: &[(f64, f64)], color: &str) {
    let path: Vec<String> = (points.iter())
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect();
    let _ = writeln!(
        out,
        r#"<polyline points="{}" fill="none" stroke="{color}" stroke-width="2"/>"#,
        path.join(" ")
    );
    for (x, y) in points {
        let _ = writeln!(
            out,
            r##"<circle cx="{x:.1}" cy="{y:.1}" r="4" fill="{color}" stroke="#ffffff" stroke-width="1.5"/>"##
        );
    }
}

/// Grouped bars of ideal and noisy probabilities, for up to 16 states.
pub fn probabilities_svg(report: &Report) -> String {
    let mut states: Vec<usize> = (0..report.counts.len()).collect();
    if states.len() > 16 {
        // Keep the 16 most relevant states, in basis order.
        let weight = |i: usize| report.ideal_probabilities[i].max(report.noisy_probabilities[i]);
        states.sort_by(|&a, &b| weight(b).total_cmp(&weight(a)));
        states.truncate(16);
        states.sort_unstable();
    }
    let title = if report.counts.len() > 16 {
        "Measurement probabilities (16 most likely states)"
    } else {
        "Measurement probabilities"
    };
    let mut out = frame(title, &["ideal", "noisy"], 0.0, "basis state");
    let slot = (RIGHT - LEFT) / states.len() as f64;
    let bar = (slot * 0.35).min(40.0);
    for (k, &i) in states.iter().enumerate() {
        let center = LEFT + slot * (k as f64 + 0.5);
        let values = [report.ideal_probabilities[i], report.noisy_probabilities[i]];
        for (s, value) in values.into_iter().enumerate() {
            let x = center - bar - 1.0 + s as f64 * (bar + 2.0);
            let y = height(value, 0.0);
            let h = BOTTOM - y;
            let r = h.min(4.0);
            let _ = writeln!(
                out,
                r#"<path d="M{x:.1},{BOTTOM}v-{a:.1}q0,-{r:.1} {r:.1},-{r:.1}h{w:.1}q{r:.1},0 {r:.1},{r:.1}v{a:.1}z" fill="{color}"/>"#,
                a = h - r,
                w = (bar - 2.0 * r).max(0.0),
                color = COLORS[s]
            );
        }
        let label = bitstring(i, report.qubits);
        text(&mut out, center, BOTTOM + 18.0, "middle", INK, &label);
    }
    out + "</svg>\n"
}

/// Fidelity and purity after each gate.
pub fn metrics_svg(report: &Report) -> String {
    let lowest = (report.steps.iter())
        .map(|s| s.metrics.fidelity.min(s.metrics.purity))
        .fold(1.0, f64::min);
    let low = axis_floor(lowest);
    let mut out = frame(
        "State quality after each gate",
        &["fidelity", "purity"],
        low,
        "gate",
    );
    let last = (report.steps.len() - 1).max(1) as f64;
    let x = |i: usize| LEFT + 20.0 + (RIGHT - LEFT - 40.0) * i as f64 / last;
    for (s, color) in COLORS.into_iter().take(2).enumerate() {
        let points: Vec<(f64, f64)> = (report.steps.iter().enumerate())
            .map(|(i, step)| {
                let m = &step.metrics;
                (x(i), height([m.fidelity, m.purity][s], low))
            })
            .collect();
        line(&mut out, &points, color);
    }
    // Label every gate if they fit, otherwise every k-th one.
    let every = report.steps.len().div_ceil(10);
    for (i, step) in report.steps.iter().enumerate().step_by(every) {
        text(&mut out, x(i), BOTTOM + 18.0, "middle", INK, &step.label);
    }
    out + "</svg>\n"
}

/// Final fidelity against noise strength, one line per channel.
pub fn sweep_svg(points: &[SweepPoint]) -> String {
    let channels: Vec<ChannelKind> = (ChannelKind::ALL.into_iter())
        .filter(|k| points.iter().any(|p| p.channel == *k))
        .collect();
    let names: Vec<&str> = channels.iter().map(|c| c.name()).collect();
    let low = axis_floor(points.iter().map(|p| p.fidelity).fold(1.0, f64::min));
    let max = points.iter().map(|p| p.p).fold(f64::MIN_POSITIVE, f64::max);
    let mut out = frame(
        "Final fidelity by noise channel",
        &names,
        low,
        "noise strength p",
    );
    let x = |p: f64| LEFT + (RIGHT - LEFT) * p / max;
    for (channel, color) in channels.iter().zip(COLORS) {
        let series: Vec<(f64, f64)> = (points.iter())
            .filter(|p| p.channel == *channel)
            .map(|p| (x(p.p), height(p.fidelity, low)))
            .collect();
        line(&mut out, &series, color);
    }
    for i in 0..=4 {
        let p = max * f64::from(i) / 4.0;
        text(
            &mut out,
            x(p),
            BOTTOM + 18.0,
            "middle",
            MUTED,
            &format!("{p:.3}"),
        );
    }
    out + "</svg>\n"
}

/// A round axis minimum below the data.
fn axis_floor(lowest: f64) -> f64 {
    ((lowest * 10.0).floor() / 10.0).clamp(0.0, 0.9)
}
