//! Composes the chart SVG: themed header, four metric panels, footer.

use std::fmt::Write;

use anyhow::Result;
use chrono::{DateTime, Duration, Timelike, Utc};

use super::theme::{LEVELS, Theme, level_color, level_name};
use super::{HEIGHT, WIDTH, y_range, zones};
use crate::air::config::AirConfig;
use crate::air::history::{Point, Series};
use crate::air::metric::{Level, Metric};

pub const HEADER: f64 = 430.0;
/// Panels sit in a 2×2 grid between the header and the footer.
const MARGIN: f64 = 30.0;
const GAP: f64 = 20.0;
const FOOTER: f64 = 40.0;
const CHAMFER: f64 = 26.0;

pub const TITLE_FONT: &str = "Russo One";
pub const MONO_FONT: &str = "JetBrains Mono";

/// Escapes text for SVG content and attributes.
pub fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn axis_number(v: f64) -> String {
    if v.abs() >= 100.0 {
        format!("{v:.0}")
    } else {
        let s = format!("{v:.1}");
        s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
    }
}

/// Round tick values inside `lo..hi`, about `n` of them.
fn ticks(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let raw = (hi - lo) / n as f64;
    let mag = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .into_iter()
        .map(|k| k * mag)
        .find(|s| *s >= raw)
        .unwrap_or(10.0 * mag);
    let mut v = (lo / step).ceil() * step;
    let mut out = Vec::new();
    while v <= hi {
        out.push(v);
        v += step;
    }
    out
}

pub fn document(
    cfg: &AirConfig,
    series: &Series,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    t: &Theme,
) -> Result<String> {
    let mut s = String::with_capacity(256 * 1024);
    let (w, h) = (WIDTH, HEIGHT);
    write!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#
    )?;
    defs(&mut s, t)?;
    write!(s, r#"<rect width="{w}" height="{h}" fill="url(#bg)"/>"#)?;
    // Backdrops are drawn for a 1200-wide canvas; keep them flush right.
    write!(
        s,
        r#"<g transform="translate({dx} 0)">"#,
        dx = w as f64 - 1200.0
    )?;
    t.backdrop(&mut s)?;
    s.push_str("</g>");
    header_text(&mut s, cfg, from, to, t)?;

    let gap = Duration::from_std(cfg.poll_interval * 3)?;
    let cw = (w as f64 - 2.0 * MARGIN - GAP) / 2.0;
    let ch = (h as f64 - HEADER - FOOTER - GAP) / 2.0;
    for (i, m) in Metric::ALL.into_iter().enumerate() {
        let x0 = MARGIN + (i % 2) as f64 * (cw + GAP);
        let top = HEADER + (i / 2) as f64 * (ch + GAP);
        let card = (x0, x0 + cw, top, top + ch);
        let points: &[Point] = series.get(&m).map_or(&[], Vec::as_slice);
        panel(&mut s, cfg, m, i, points, from, to, card, gap, t)?;
    }
    footer(&mut s, t)?;
    // Scanlines and vignette over everything.
    write!(
        s,
        r#"<rect width="{w}" height="{h}" fill="url(#scan)"/><rect width="{w}" height="{h}" fill="url(#vignette)"/></svg>"#
    )?;
    Ok(s)
}

fn defs(s: &mut String, t: &Theme) -> Result<()> {
    write!(
        s,
        r##"<defs>
<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{b0}"/><stop offset="1" stop-color="{b1}"/></linearGradient>
<radialGradient id="vignette" cx="0.5" cy="0.45" r="0.75"><stop offset="0.6" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity="0.55"/></radialGradient>
<pattern id="scan" width="4" height="4" patternUnits="userSpaceOnUse"><rect width="4" height="1" fill="#000" fill-opacity="0.22"/></pattern>
<pattern id="hatch" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="3" height="10" fill="#fff" fill-opacity="0.07"/></pattern>
<linearGradient id="area" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{a}" stop-opacity="0.28"/><stop offset="1" stop-color="{a}" stop-opacity="0"/></linearGradient>
<linearGradient id="card" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{c}" stop-opacity="0.92"/><stop offset="1" stop-color="{c}" stop-opacity="0.78"/></linearGradient>
<filter id="glow" x="-0.5" y="-0.5" width="2" height="2"><feGaussianBlur stdDeviation="5" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
<filter id="softglow" x="-0.3" y="-0.3" width="1.6" height="1.6"><feGaussianBlur stdDeviation="2.5" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
<filter id="bigglow" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="14" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter>
<filter id="blur" x="-1" y="-1" width="3" height="3"><feGaussianBlur stdDeviation="22"/></filter>
</defs>"##,
        b0 = t.p.bg.0,
        b1 = t.p.bg.1,
        a = t.p.accent,
        c = t.p.card,
    )?;
    Ok(())
}

fn header_text(
    s: &mut String,
    cfg: &AirConfig,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    t: &Theme,
) -> Result<()> {
    let tz = cfg.timezone;
    let span = format!(
        "{} → {}",
        from.with_timezone(&tz).format("%d.%m %H:%M"),
        to.with_timezone(&tz).format("%d.%m %H:%M")
    );
    let (acc, acc2, text, muted) = (t.p.accent, t.p.accent2, t.p.text, t.p.muted);
    let tag = esc(&t.tag());
    write!(
        s,
        r#"<g font-family="{MONO_FONT}">
<text x="52" y="64" font-size="17" fill="{acc}" letter-spacing="3" filter="url(#softglow)">{tag}</text>
<rect x="52" y="78" width="260" height="2" fill="{acc}" fill-opacity="0.7"/>
<rect x="318" y="78" width="40" height="2" fill="{acc2}"/>
</g>
<g font-family="{TITLE_FONT}" font-size="104">
<text x="56" y="196" fill="{acc2}" fill-opacity="0.75">ВОЗДУХ</text>
<text x="50" y="192" fill="{text}" filter="url(#glow)">ВОЗДУХ</text>
</g>
<text x="54" y="252" font-family="{TITLE_FONT}" font-size="40" fill="{acc}" filter="url(#softglow)" letter-spacing="4">24 ЧАСА</text>
<text x="54" y="292" font-family="{MONO_FONT}" font-size="20" fill="{muted}">{span}</text>"#,
        span = esc(&span),
    )?;
    // Legend.
    let mut x = 54.0;
    for level in LEVELS {
        let c = level_color(level);
        let name = level_name(level);
        write!(
            s,
            r#"<rect x="{x}" y="372" width="18" height="18" fill="{c}" filter="url(#softglow)"/><text x="{tx}" y="388" font-family="{MONO_FONT}" font-size="18" fill="{text}">{name}</text>"#,
            tx = x + 28.0,
        )?;
        x += 28.0 + name.chars().count() as f64 * 11.0 + 30.0;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn panel(
    s: &mut String,
    cfg: &AirConfig,
    m: Metric,
    index: usize,
    points: &[Point],
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    card: (f64, f64, f64, f64),
    gap: Duration,
    t: &Theme,
) -> Result<()> {
    let mc = cfg.metric(m);
    let (x0, x1, top, bottom) = card;
    let (plot_x0, plot_x1) = (x0 + 84.0, x1 - 30.0);
    let (acc, acc2, text, muted, grid) = (t.p.accent, t.p.accent2, t.p.text, t.p.muted, t.p.grid);

    // Card with chamfered corners and bright corner brackets.
    let c = CHAMFER;
    write!(
        s,
        r#"<polygon points="{a},{top} {x1},{top} {x1},{b} {d},{bottom} {x0},{bottom} {x0},{e}" fill="url(#card)" stroke="{acc}" stroke-opacity="0.45" stroke-width="1.5"/>
<polyline points="{x0},{e2} {x0},{e} {a},{top} {a2},{top}" fill="none" stroke="{acc}" stroke-width="4" filter="url(#softglow)"/>
<polyline points="{x1},{b2} {x1},{b} {d},{bottom} {d2},{bottom}" fill="none" stroke="{acc2}" stroke-width="4" filter="url(#softglow)"/>"#,
        a = x0 + c,
        a2 = x0 + c + 90.0,
        b = bottom - c,
        b2 = bottom - c - 60.0,
        d = x1 - c,
        d2 = x1 - c - 90.0,
        e = top + c,
        e2 = top + c + 60.0,
    )?;

    // Caption: tag, label, current value; stats on the right.
    let values: Vec<f64> = points.iter().map(|p| p.value).collect();
    write!(
        s,
        r#"<text x="{lx}" y="{y0}" font-family="{MONO_FONT}" font-size="13" fill="{acc}" letter-spacing="2">// 0{n} · {key}</text>"#,
        lx = x0 + 32.0,
        y0 = top + 30.0,
        n = index + 1,
        key = m.key().to_uppercase(),
    )?;
    write!(
        s,
        r#"<text x="{lx}" y="{y}" font-family="{TITLE_FONT}" font-size="32" fill="{text}">{label}"#,
        lx = x0 + 32.0,
        y = top + 68.0,
        label = esc(m.label()).replace(
            '₂',
            r#"<tspan baseline-shift="sub" font-size="21">2</tspan>"#
        ),
    )?;
    if let Some(last) = points.last() {
        let lc = level_color(mc.level(last.value));
        write!(
            s,
            r#"<tspan dx="18" fill="{lc}" filter="url(#softglow)">{v}</tspan>"#,
            v = esc(&m.format_value(last.value)),
        )?;
    }
    s.push_str("</text>");
    if !values.is_empty() {
        let min = values.iter().copied().fold(f64::INFINITY, f64::min);
        let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let avg = values.iter().sum::<f64>() / values.len() as f64;
        write!(
            s,
            r#"<text x="{x}" y="{y}" font-family="{MONO_FONT}" font-size="15" fill="{muted}" text-anchor="end">МИН <tspan fill="{text}">{a}</tspan>  ·  СР <tspan fill="{text}">{b}</tspan>  ·  МАКС <tspan fill="{text}">{c}</tspan></text>"#,
            x = x1 - 30.0,
            y = top + 30.0,
            a = m.format_number(min),
            b = m.format_number(avg),
            c = m.format_number(max),
        )?;
    }

    // Plot area.
    let (py0, py1) = (top + 92.0, bottom - 46.0);
    let (lo, hi) = y_range(mc, &values);
    let span = (to - from).num_seconds() as f64;
    let xs =
        |at: DateTime<Utc>| plot_x0 + (at - from).num_seconds() as f64 / span * (plot_x1 - plot_x0);
    let ys = |v: f64| py1 - (v - lo) / (hi - lo) * (py1 - py0);

    // Line glow limited to this plot: objectBoundingBox filters drop flat (zero-height) lines.
    write!(
        s,
        r#"<defs><filter id="pglow{index}" filterUnits="userSpaceOnUse" x="{fx}" y="{fy}" width="{fw}" height="{fh}"><feGaussianBlur stdDeviation="5" result="b"/><feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge></filter></defs>"#,
        fx = plot_x0 - 20.0,
        fy = py0 - 20.0,
        fw = plot_x1 - plot_x0 + 40.0,
        fh = py1 - py0 + 40.0,
    )?;

    // Zone bands.
    let all = zones(mc);
    for z in &all {
        let (a, b) = (z.lo.max(lo), z.hi.min(hi));
        if a >= b {
            continue;
        }
        let op = if z.level == Level::Green { 0.06 } else { 0.15 };
        let (ry, rh) = (ys(b), ys(a) - ys(b));
        write!(
            s,
            r#"<rect x="{plot_x0}" y="{ry:.1}" width="{pw}" height="{rh:.1}" fill="{c}" fill-opacity="{op}"/>"#,
            pw = plot_x1 - plot_x0,
            c = level_color(z.level),
        )?;
        if z.level == Level::Black {
            write!(
                s,
                r#"<rect x="{plot_x0}" y="{ry:.1}" width="{pw}" height="{rh:.1}" fill="url(#hatch)"/>"#,
                pw = plot_x1 - plot_x0,
            )?;
        }
    }

    // Grid: values.
    for v in ticks(lo, hi, 4) {
        let y = ys(v);
        write!(
            s,
            r#"<line x1="{plot_x0}" y1="{y:.1}" x2="{plot_x1}" y2="{y:.1}" stroke="{grid}" stroke-width="1" stroke-dasharray="2 6"/><text x="{lx}" y="{ty:.1}" font-family="{MONO_FONT}" font-size="15" fill="{muted}" text-anchor="end">{n}</text>"#,
            lx = plot_x0 - 14.0,
            ty = y + 5.0,
            n = axis_number(v),
        )?;
    }
    // Grid: every third local hour.
    let tz = cfg.timezone;
    let mut at = from.with_timezone(&tz);
    at = at - Duration::minutes(at.minute() as i64) - Duration::seconds(at.second() as i64)
        + Duration::hours(1);
    while at.with_timezone(&Utc) <= to {
        if at.hour().is_multiple_of(3) {
            let x = xs(at.with_timezone(&Utc));
            write!(
                s,
                r#"<line x1="{x:.1}" y1="{py0}" x2="{x:.1}" y2="{py1}" stroke="{grid}" stroke-width="1" stroke-dasharray="2 6"/><text x="{x:.1}" y="{ty}" font-family="{MONO_FONT}" font-size="15" fill="{muted}" text-anchor="middle">{l}</text>"#,
                ty = py1 + 28.0,
                l = at.format("%H:%M"),
            )?;
        }
        at += Duration::hours(1);
    }
    write!(
        s,
        r#"<line x1="{plot_x0}" y1="{py1}" x2="{plot_x1}" y2="{py1}" stroke="{acc}" stroke-opacity="0.6" stroke-width="1.5"/>"#
    )?;

    // Threshold lines on the edge of every non-green zone facing green, labelled with the value.
    let green_hi = all
        .iter()
        .find(|z| z.level == Level::Green)
        .map_or(f64::INFINITY, |z| z.hi);
    for z in all.iter().filter(|z| z.level != Level::Green) {
        let above = z.lo >= green_hi;
        let edge = if above { z.lo } else { z.hi };
        if !(edge > lo && edge < hi) {
            continue;
        }
        let (y, c) = (ys(edge), level_color(z.level));
        let ty = if above { y - 7.0 } else { y + 18.0 };
        write!(
            s,
            r#"<line x1="{plot_x0}" y1="{y:.1}" x2="{plot_x1}" y2="{y:.1}" stroke="{c}" stroke-opacity="0.8" stroke-width="1.5" stroke-dasharray="10 6"/><text x="{tx}" y="{ty:.1}" font-family="{MONO_FONT}" font-size="14" font-weight="bold" fill="{c}">{n}</text>"#,
            tx = plot_x0 + 8.0,
            n = axis_number(edge),
        )?;
    }

    if points.is_empty() {
        let (cx, cy) = ((plot_x0 + plot_x1) / 2.0, (py0 + py1) / 2.0 + 12.0);
        write!(
            s,
            r#"<text x="{gx}" y="{cy}" font-family="{TITLE_FONT}" font-size="34" fill="{acc2}" fill-opacity="0.6" text-anchor="middle">НЕТ СИГНАЛА</text><text x="{cx}" y="{cy}" font-family="{TITLE_FONT}" font-size="34" fill="{muted}" text-anchor="middle" filter="url(#softglow)">НЕТ СИГНАЛА</text>"#,
            gx = cx + 4.0,
        )?;
        return Ok(());
    }

    // Split into runs without gaps; each run gets an area fill and level-coloured strokes.
    let mut runs: Vec<&[Point]> = Vec::new();
    let mut start = 0;
    for i in 1..points.len() {
        if points[i].at - points[i - 1].at > gap {
            runs.push(&points[start..i]);
            start = i;
        }
    }
    runs.push(&points[start..]);

    for run in &runs {
        if run.len() < 2 {
            continue;
        }
        let mut d = format!("M{:.1},{py1}", xs(run[0].at));
        for p in *run {
            write!(d, " L{:.1},{:.1}", xs(p.at), ys(p.value))?;
        }
        write!(d, " L{:.1},{py1} Z", xs(run[run.len() - 1].at))?;
        write!(s, r#"<path d="{d}" fill="url(#area)"/>"#)?;
    }
    for run in &runs {
        // Consecutive segments of the same level become one polyline.
        let mut seg: Vec<String> = Vec::new();
        let mut seg_level: Option<Level> = None;
        let flush = |s: &mut String, seg: &mut Vec<String>, level: Option<Level>| -> Result<()> {
            if let (Some(level), true) = (level, seg.len() >= 2) {
                write!(
                    s,
                    r#"<polyline points="{p}" fill="none" stroke="{c}" stroke-width="3.5" stroke-linejoin="round" stroke-linecap="round" filter="url(#pglow{index})"/>"#,
                    p = seg.join(" "),
                    c = level_color(level),
                )?;
            }
            seg.clear();
            Ok(())
        };
        for w in run.windows(2) {
            let level = mc.level(w[0].value).max(mc.level(w[1].value));
            let a = format!("{:.1},{:.1}", xs(w[0].at), ys(w[0].value));
            if seg_level != Some(level) {
                flush(s, &mut seg, seg_level)?;
                seg.push(a);
                seg_level = Some(level);
            } else if seg.is_empty() {
                seg.push(a);
            }
            seg.push(format!("{:.1},{:.1}", xs(w[1].at), ys(w[1].value)));
        }
        flush(s, &mut seg, seg_level)?;
    }

    // The latest point, with a pulse ring and a crosshair tick.
    let last = points[points.len() - 1];
    let (lx, ly) = (xs(last.at), ys(last.value));
    let c = level_color(mc.level(last.value));
    write!(
        s,
        r#"<circle cx="{lx:.1}" cy="{ly:.1}" r="16" fill="{c}" fill-opacity="0.18"/><circle cx="{lx:.1}" cy="{ly:.1}" r="11" fill="none" stroke="{c}" stroke-width="2"/><circle cx="{lx:.1}" cy="{ly:.1}" r="5" fill="{c}" filter="url(#softglow)"/>"#
    )?;
    Ok(())
}

fn footer(s: &mut String, t: &Theme) -> Result<()> {
    let (muted, acc) = (t.p.muted, t.p.accent);
    let y = HEIGHT as f64 - 14.0;
    write!(
        s,
        r#"<g font-family="{MONO_FONT}" font-size="14" letter-spacing="2"><text x="34" y="{y}" fill="{muted}">SYS://CO2-AWARE · K9 AIR UNIT</text><text x="{x}" y="{y}" fill="{acc}" text-anchor="end">{name}</text></g>"#,
        x = WIDTH as f64 - 34.0,
        name = esc(&t.footer()),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_are_round() {
        assert_eq!(ticks(0.0, 100.0, 4), vec![0.0, 25.0, 50.0, 75.0, 100.0]);
        assert_eq!(ticks(512.0, 1340.0, 4), vec![750.0, 1000.0, 1250.0]);
    }
}
