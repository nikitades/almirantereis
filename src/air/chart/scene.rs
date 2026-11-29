//! Header scenes behind the dog. Drawn for a 1200-wide canvas, in x 560..1200, y 0..HEADER.

use std::fmt::Write;

use anyhow::Result;

use super::svg::{HEADER, MONO_FONT, TITLE_FONT};
use super::theme::{Lcg, Palette};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Scene {
    /// Night-vision binocular view over a city.
    Viewport,
    /// Striped sunset, mountains and a perspective grid.
    Synthwave,
    /// Rain, moon and a rooftop with a targeting frame.
    Rooftop,
    /// Falling columns of characters.
    CodeRain,
    /// Radar rings, sweep and blips.
    Radar,
    /// Skyline with neon signs.
    Billboards,
    /// Circuit board traces around a chip.
    Circuit,
    /// Broken-signal bars and blocks.
    Glitch,
    /// Stars, a ringed planet and a satellite.
    Orbit,
}

const X0: f64 = 560.0;
const X1: f64 = 1200.0;

impl Scene {
    pub fn tag(self) -> &'static str {
        match self {
            Scene::Viewport => "◉ REC · K9 NVG",
            Scene::Synthwave => "▲ NEON K9",
            Scene::Rooftop => "■ СИСТЕМА К-9",
            Scene::CodeRain => "▒ K9://MATRIX",
            Scene::Radar => "◎ РАДАР K9",
            Scene::Billboards => "▣ НЕОН-КВАРТАЛ",
            Scene::Circuit => "◆ K9-CPU",
            Scene::Glitch => "▚ СБОЙ СИГНАЛА",
            Scene::Orbit => "● K9-SAT",
        }
    }

    pub fn draw(self, s: &mut String, p: &Palette) -> Result<()> {
        match self {
            Scene::Viewport => viewport(s, p),
            Scene::Synthwave => synthwave(s, p),
            Scene::Rooftop => rooftop(s, p),
            Scene::CodeRain => code_rain(s, p),
            Scene::Radar => radar(s, p),
            Scene::Billboards => billboards(s, p),
            Scene::Circuit => circuit(s, p),
            Scene::Glitch => glitch(s, p),
            Scene::Orbit => orbit(s, p),
        }
    }
}

fn skyline(s: &mut String, seed: u64, base: f64, fill: &str, light: &str) -> Result<()> {
    let mut r = Lcg(seed);
    let mut x = X0;
    while x < X1 + 80.0 {
        let w = 40.0 + r.next() * 60.0;
        let h = 50.0 + r.next() * 150.0;
        let top = base - h;
        write!(
            s,
            r#"<rect x="{x:.0}" y="{top:.0}" width="{w:.0}" height="{h:.0}" fill="{fill}"/>"#
        )?;
        let mut wy = top + 10.0;
        while wy < base - 8.0 {
            let mut wx = x + 6.0;
            while wx < x + w - 8.0 {
                if r.next() < 0.28 {
                    write!(
                        s,
                        r#"<rect x="{wx:.0}" y="{wy:.0}" width="5" height="7" fill="{light}" fill-opacity="{o:.2}"/>"#,
                        o = 0.3 + r.next() * 0.6
                    )?;
                }
                wx += 11.0;
            }
            wy += 14.0;
        }
        x += w + 4.0;
    }
    Ok(())
}

fn stars(s: &mut String, seed: u64, n: usize, ymax: f64) -> Result<()> {
    let mut r = Lcg(seed);
    for _ in 0..n {
        let (x, y) = (X0 + r.next() * (X1 - X0 + 80.0), 6.0 + r.next() * ymax);
        write!(
            s,
            r##"<circle cx="{x:.0}" cy="{y:.0}" r="{rad:.1}" fill="#fff" fill-opacity="{o:.2}"/>"##,
            rad = 0.8 + r.next() * 1.6,
            o = 0.3 + r.next() * 0.6,
        )?;
    }
    Ok(())
}

fn viewport(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2) = (p.accent, p.accent2);
    write!(
        s,
        r#"<defs><radialGradient id="nv" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="{acc}" stop-opacity="0.22"/><stop offset="1" stop-color="{acc}" stop-opacity="0.02"/></radialGradient>
<clipPath id="nvclip"><circle cx="790" cy="212" r="196"/><circle cx="1000" cy="212" r="196"/></clipPath></defs>
<g clip-path="url(#nvclip)"><rect x="560" y="0" width="720" height="{HEADER}" fill="url(#nv)"/>"#
    )?;
    skyline(s, 7, 420.0, p.deep, acc)?;
    write!(
        s,
        r#"</g>
<g fill="none" stroke="{acc}" stroke-opacity="0.5" stroke-width="2"><circle cx="790" cy="212" r="196"/><circle cx="1000" cy="212" r="196"/></g>
<g stroke="{acc}" stroke-opacity="0.35" stroke-width="1"><line x1="600" y1="212" x2="1190" y2="212"/><line x1="895" y1="20" x2="895" y2="404"/></g>
<g font-family="{MONO_FONT}" font-size="15" fill="{acc}"><text x="560" y="34">● REC 02:14:55</text><text x="560" y="56" fill="{acc2}">IR ON · 4.0x</text></g>"#
    )?;
    Ok(())
}

fn synthwave(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2) = (p.accent, p.accent2);
    let (cx, cy, r) = (905.0, 250.0, 176.0);
    stars(s, 42, 40, 200.0)?;
    write!(
        s,
        r##"<defs><linearGradient id="sun" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffe66d"/><stop offset="0.55" stop-color="{acc2}"/><stop offset="1" stop-color="{acc}"/></linearGradient></defs>
<circle cx="{cx}" cy="{cy}" r="{r}" fill="{acc}" fill-opacity="0.35" filter="url(#blur)"/>
<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#sun)"/>"##
    )?;
    let mut y = cy + 10.0;
    let mut h = 4.0;
    while y < cy + r {
        write!(
            s,
            r#"<rect x="{x}" y="{y:.0}" width="{w}" height="{h:.0}" fill="{bg}"/>"#,
            x = cx - r,
            w = 2.0 * r,
            bg = p.bg.0,
        )?;
        y += 22.0;
        h += 3.0;
    }
    let horizon = 372.0;
    write!(
        s,
        r#"<polygon points="560,{horizon} 640,300 700,336 790,262 860,330 950,284 1040,340 1110,290 1200,330 1280,300 1280,{horizon}" fill="{deep}" stroke="{acc2}" stroke-width="2" stroke-opacity="0.8"/>
<rect x="560" y="{horizon}" width="720" height="{fh}" fill="{bg}"/>
<g stroke="{acc}" stroke-opacity="0.7" stroke-width="1.5">"#,
        deep = p.deep,
        bg = p.bg.1,
        fh = HEADER - horizon,
    )?;
    let mut gy = 0.0;
    let mut step = 4.0;
    while horizon + gy < HEADER {
        write!(
            s,
            r#"<line x1="560" y1="{y:.1}" x2="1280" y2="{y:.1}"/>"#,
            y = horizon + gy
        )?;
        gy += step;
        step *= 1.6;
    }
    for i in -10..=10 {
        let x = cx + i as f64 * 70.0;
        write!(
            s,
            r#"<line x1="{cx}" y1="{horizon}" x2="{x:.0}" y2="{HEADER}"/>"#
        )?;
    }
    s.push_str("</g>");
    Ok(())
}

fn rooftop(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2) = (p.accent, p.accent2);
    write!(
        s,
        r#"<circle cx="1068" cy="104" r="58" fill="{acc}" fill-opacity="0.5" filter="url(#blur)"/><circle cx="1068" cy="104" r="52" fill="{text}"/><circle cx="1088" cy="92" r="46" fill="{bg}"/>"#,
        text = p.text,
        bg = p.bg.0,
    )?;
    skyline(s, 3, 330.0, p.deep, acc)?;
    let mut r = Lcg(99);
    write!(
        s,
        r#"<g stroke="{acc}" stroke-opacity="0.16" stroke-width="1.2">"#
    )?;
    for _ in 0..140 {
        let (x, y) = (X0 + r.next() * 720.0, r.next() * HEADER);
        let len = 14.0 + r.next() * 24.0;
        write!(
            s,
            r#"<line x1="{x:.0}" y1="{y:.0}" x2="{x2:.0}" y2="{y2:.0}"/>"#,
            x2 = x - len * 0.25,
            y2 = y + len,
        )?;
    }
    s.push_str("</g>");
    write!(
        s,
        r##"<polygon points="600,388 1280,388 1280,{HEADER} 560,{HEADER}" fill="#000" fill-opacity="0.6" stroke="{acc}" stroke-width="2"/>
<line x1="1130" y1="388" x2="1130" y2="150" stroke="{acc}" stroke-width="3"/><line x1="1110" y1="190" x2="1150" y2="190" stroke="{acc}" stroke-width="2"/>
<circle cx="1130" cy="148" r="5" fill="{acc2}" filter="url(#glow)"/>
<g fill="none" stroke="{acc2}" stroke-width="3"><path d="M740,30 h-24 v24"/><path d="M1060,30 h24 v24"/><path d="M740,392 h-24 v-24"/><path d="M1060,392 h24 v-24"/></g>
<text x="716" y="22" font-family="{MONO_FONT}" font-size="14" fill="{acc2}">ЦЕЛЬ: МАЛИНУА · СВОЙ · ID#K9-07</text>"##
    )?;
    Ok(())
}

fn code_rain(s: &mut String, p: &Palette) -> Result<()> {
    const CHARS: &[char] = &[
        '0', '1', 'В', 'О', 'З', 'Д', 'У', 'Х', 'C', 'O', '2', 'P', 'M', 'K', '9', 'Г', 'А', 'Ж',
        'Ф', 'Ы', '7', '#', '%', '$',
    ];
    let mut r = Lcg(2077);
    write!(
        s,
        r#"<g font-family="{MONO_FONT}" font-size="17" font-weight="bold">"#
    )?;
    let mut x = X0 + 6.0;
    while x < X1 + 80.0 {
        let start = -60.0 + r.next() * 260.0;
        let len = 6 + (r.next() * 16.0) as usize;
        for i in 0..len {
            let y = start + i as f64 * 20.0;
            if !(0.0..HEADER).contains(&y) {
                continue;
            }
            let c = CHARS[(r.next() * CHARS.len() as f64) as usize % CHARS.len()];
            let head = i + 1 == len;
            let (fill, op) = if head {
                (p.text, 0.95)
            } else {
                (p.accent, 0.15 + 0.6 * i as f64 / len as f64)
            };
            write!(
                s,
                r#"<text x="{x:.0}" y="{y:.0}" fill="{fill}" fill-opacity="{op:.2}">{c}</text>"#
            )?;
        }
        x += 22.0;
    }
    s.push_str("</g>");
    Ok(())
}

fn radar(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2) = (p.accent, p.accent2);
    let (cx, cy) = (900.0, 215.0);
    write!(
        s,
        r#"<defs><radialGradient id="rad" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="{acc}" stop-opacity="0.18"/><stop offset="1" stop-color="{acc}" stop-opacity="0"/></radialGradient>
<linearGradient id="sweep" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="{acc}" stop-opacity="0"/><stop offset="1" stop-color="{acc}" stop-opacity="0.5"/></linearGradient></defs>
<circle cx="{cx}" cy="{cy}" r="205" fill="url(#rad)"/>
<g fill="none" stroke="{acc}" stroke-opacity="0.4" stroke-width="1.5"><circle cx="{cx}" cy="{cy}" r="70"/><circle cx="{cx}" cy="{cy}" r="140"/><circle cx="{cx}" cy="{cy}" r="205"/>
<line x1="{l}" y1="{cy}" x2="{rr}" y2="{cy}"/><line x1="{cx}" y1="10" x2="{cx}" y2="420"/></g>
<path d="M{cx},{cy} L{sx:.0},{sy:.0} A205,205 0 0 1 {ex:.0},{ey:.0} Z" fill="url(#sweep)"/>
<line x1="{cx}" y1="{cy}" x2="{ex:.0}" y2="{ey:.0}" stroke="{acc}" stroke-width="3" filter="url(#softglow)"/>"#,
        l = cx - 215.0,
        rr = cx + 215.0,
        sx = cx + 205.0 * (-2.4f64).cos(),
        sy = cy + 205.0 * (-2.4f64).sin(),
        ex = cx + 205.0 * (-1.6f64).cos(),
        ey = cy + 205.0 * (-1.6f64).sin(),
    )?;
    for (bx, by, label) in [
        (760.0, 120.0, "CO2"),
        (1030.0, 300.0, "PM2.5"),
        (1000.0, 110.0, "PM10"),
        (720.0, 330.0, "H2O"),
    ] {
        write!(
            s,
            r#"<circle cx="{bx}" cy="{by}" r="6" fill="{acc2}" filter="url(#glow)"/><circle cx="{bx}" cy="{by}" r="14" fill="none" stroke="{acc2}" stroke-opacity="0.5"/><text x="{tx}" y="{ty}" font-family="{MONO_FONT}" font-size="13" fill="{acc2}">{label}</text>"#,
            tx = bx + 18.0,
            ty = by + 4.0,
        )?;
    }
    Ok(())
}

fn billboards(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2) = (p.accent, p.accent2);
    skyline(s, 11, 430.0, p.deep, acc2)?;
    for (x, y, w, h, text, c, size) in [
        (590.0, 70.0, 150.0, 54.0, "ПРОВЕТРИ", acc, 24.0),
        (1020.0, 40.0, 170.0, 54.0, "ВОЗДУХ 24/7", acc2, 22.0),
        (600.0, 250.0, 110.0, 50.0, "ГАВ", acc2, 28.0),
        (1100.0, 200.0, 150.0, 46.0, "PM2.5 BAR", acc, 20.0),
    ] {
        write!(
            s,
            r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" fill="{bg}" fill-opacity="0.85" stroke="{c}" stroke-width="3" filter="url(#softglow)"/><text x="{tx}" y="{ty}" font-family="{TITLE_FONT}" font-size="{size}" fill="{c}" text-anchor="middle" filter="url(#softglow)">{text}</text>"#,
            bg = p.bg.0,
            tx = x + w / 2.0,
            ty = y + h / 2.0 + size * 0.36,
        )?;
    }
    Ok(())
}

fn circuit(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2) = (p.accent, p.accent2);
    let mut r = Lcg(404);
    write!(
        s,
        r#"<g fill="none" stroke-width="2" stroke-linecap="round">"#
    )?;
    for i in 0..26 {
        let mut x = X0 + 10.0 + r.next() * 700.0;
        let mut y = 10.0 + r.next() * 400.0;
        let mut d = format!("M{x:.0},{y:.0}");
        for _ in 0..4 {
            if r.next() < 0.5 {
                x += (r.next() - 0.5) * 220.0;
            } else {
                y += (r.next() - 0.5) * 180.0;
            }
            y = y.clamp(8.0, HEADER - 8.0);
            write!(d, " L{x:.0},{y:.0}")?;
        }
        let (c, op) = if i % 5 == 0 { (acc2, 0.9) } else { (acc, 0.35) };
        write!(
            s,
            r#"<path d="{d}" stroke="{c}" stroke-opacity="{op}"/><circle cx="{x:.0}" cy="{y:.0}" r="4" fill="{c}" fill-opacity="{op}"/>"#
        )?;
    }
    s.push_str("</g>");
    write!(
        s,
        r#"<rect x="610" y="300" width="120" height="90" rx="6" fill="{deep}" stroke="{acc}" stroke-width="2"/><text x="670" y="352" font-family="{MONO_FONT}" font-size="18" font-weight="bold" fill="{acc}" text-anchor="middle">K9-CPU</text>"#,
        deep = p.deep,
    )?;
    for i in 0..6 {
        let x = 622.0 + i as f64 * 19.0;
        write!(
            s,
            r#"<rect x="{x}" y="290" width="6" height="10" fill="{acc}"/><rect x="{x}" y="390" width="6" height="10" fill="{acc}"/>"#
        )?;
    }
    Ok(())
}

fn glitch(s: &mut String, p: &Palette) -> Result<()> {
    let mut r = Lcg(1337);
    for _ in 0..34 {
        let y = r.next() * HEADER;
        let x = X0 + r.next() * 600.0;
        let w = 40.0 + r.next() * 320.0;
        let h = 2.0 + r.next() * 18.0;
        let c = match (r.next() * 3.0) as u8 {
            0 => p.accent,
            1 => p.accent2,
            _ => p.text,
        };
        write!(
            s,
            r#"<rect x="{x:.0}" y="{y:.0}" width="{w:.0}" height="{h:.0}" fill="{c}" fill-opacity="{o:.2}"/>"#,
            o = 0.06 + r.next() * 0.3,
        )?;
    }
    write!(
        s,
        r#"<g font-family="{TITLE_FONT}" font-size="86"><text x="{x2}" y="230" fill="{a2}" fill-opacity="0.25">ERR 0x2077</text><text x="590" y="226" fill="{a}" fill-opacity="0.22">ERR 0x2077</text></g>
<text x="596" y="404" font-family="{MONO_FONT}" font-size="14" fill="{a2}">SIGNAL LOST · NOSE OK · RETRY 3/3</text>"#,
        a = p.accent,
        a2 = p.accent2,
        x2 = 596.0,
    )?;
    Ok(())
}

fn orbit(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2) = (p.accent, p.accent2);
    stars(s, 7, 90, 420.0)?;
    write!(
        s,
        r#"<defs><radialGradient id="planet" cx="0.35" cy="0.35" r="0.75"><stop offset="0" stop-color="{acc}"/><stop offset="1" stop-color="{deep}"/></radialGradient></defs>
<circle cx="1080" cy="120" r="96" fill="{acc}" fill-opacity="0.3" filter="url(#blur)"/>
<ellipse cx="1080" cy="120" rx="160" ry="30" fill="none" stroke="{acc2}" stroke-width="5" stroke-opacity="0.5" transform="rotate(-18 1080 120)"/>
<circle cx="1080" cy="120" r="88" fill="url(#planet)"/>
<path d="M928,160 A160,30 0 0 0 1232,80" fill="none" stroke="{acc2}" stroke-width="5" transform="rotate(-18 1080 120)" stroke-opacity="0.9"/>
<circle cx="640" cy="90" r="22" fill="{text}" fill-opacity="0.8"/><circle cx="648" cy="84" r="20" fill="{bg}"/>
<g transform="translate(660 330) rotate(-20)"><rect x="-30" y="-8" width="60" height="16" fill="{acc2}" fill-opacity="0.7"/><rect x="-8" y="-14" width="16" height="28" fill="{text}"/></g>
<text x="620" y="380" font-family="{MONO_FONT}" font-size="13" fill="{acc2}">K9-SAT · ОРБИТА 408 КМ</text>"#,
        deep = p.deep,
        text = p.text,
        bg = p.bg.0,
    )?;
    Ok(())
}
