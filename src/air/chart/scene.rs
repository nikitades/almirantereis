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
    /// A cosy room: window to the night city, shelf, lamp.
    Interior,
    /// Aurora over snowy peaks.
    Aurora,
    /// Calm harbour: moon, cranes, water reflections.
    Harbor,
    /// Rainy alley with neon signs and puddles.
    Alley,
    /// Server racks with blinking lights.
    Servers,
    /// Lab with flasks and a gas cloud.
    Lab,
    /// Burning skyline under a red sky.
    Inferno,
    /// Thunderstorm with lightning and rain.
    Storm,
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
            Scene::Interior => "⌂ ДОМ K9",
            Scene::Aurora => "✶ СЕВЕР K9",
            Scene::Harbor => "≈ ПОРТ K9",
            Scene::Alley => "▤ ПЕРЕУЛОК",
            Scene::Servers => "▦ СЕРВЕРНАЯ",
            Scene::Lab => "⚗ ЛАБ K9",
            Scene::Inferno => "▲ ПЕКЛО",
            Scene::Storm => "ϟ ШТОРМ",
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
            Scene::Interior => interior(s, p),
            Scene::Aurora => aurora(s, p),
            Scene::Harbor => harbor(s, p),
            Scene::Alley => alley(s, p),
            Scene::Servers => servers(s, p),
            Scene::Lab => lab(s, p),
            Scene::Inferno => inferno(s, p),
            Scene::Storm => storm(s, p),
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
            r##"<rect x="{x:.0}" y="{top:.0}" width="{w:.0}" height="{h:.0}" fill="{fill}"/>"##
        )?;
        let mut wy = top + 10.0;
        while wy < base - 8.0 {
            let mut wx = x + 6.0;
            while wx < x + w - 8.0 {
                if r.next() < 0.28 {
                    write!(
                        s,
                        r##"<rect x="{wx:.0}" y="{wy:.0}" width="5" height="7" fill="{light}" fill-opacity="{o:.2}"/>"##,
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
        r##"<defs><radialGradient id="nv" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="{acc}" stop-opacity="0.22"/><stop offset="1" stop-color="{acc}" stop-opacity="0.02"/></radialGradient>
<clipPath id="nvclip"><circle cx="790" cy="212" r="196"/><circle cx="1000" cy="212" r="196"/></clipPath></defs>
<g clip-path="url(#nvclip)"><rect x="560" y="0" width="720" height="{HEADER}" fill="url(#nv)"/>"##
    )?;
    skyline(s, 7, 420.0, p.deep, acc)?;
    write!(
        s,
        r##"</g>
<g fill="none" stroke="{acc}" stroke-opacity="0.5" stroke-width="2"><circle cx="790" cy="212" r="196"/><circle cx="1000" cy="212" r="196"/></g>
<g stroke="{acc}" stroke-opacity="0.35" stroke-width="1"><line x1="600" y1="212" x2="1190" y2="212"/><line x1="895" y1="20" x2="895" y2="404"/></g>
<g font-family="{MONO_FONT}" font-size="15" fill="{acc}"><text x="560" y="34">● REC 02:14:55</text><text x="560" y="56" fill="{acc2}">IR ON · 4.0x</text></g>"##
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
            r##"<rect x="{x}" y="{y:.0}" width="{w}" height="{h:.0}" fill="{bg}"/>"##,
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
        r##"<polygon points="560,{horizon} 640,300 700,336 790,262 860,330 950,284 1040,340 1110,290 1200,330 1280,300 1280,{horizon}" fill="{deep}" stroke="{acc2}" stroke-width="2" stroke-opacity="0.8"/>
<rect x="560" y="{horizon}" width="720" height="{fh}" fill="{bg}"/>
<g stroke="{acc}" stroke-opacity="0.7" stroke-width="1.5">"##,
        deep = p.deep,
        bg = p.bg.1,
        fh = HEADER - horizon,
    )?;
    let mut gy = 0.0;
    let mut step = 4.0;
    while horizon + gy < HEADER {
        write!(
            s,
            r##"<line x1="560" y1="{y:.1}" x2="1280" y2="{y:.1}"/>"##,
            y = horizon + gy
        )?;
        gy += step;
        step *= 1.6;
    }
    for i in -10..=10 {
        let x = cx + i as f64 * 70.0;
        write!(
            s,
            r##"<line x1="{cx}" y1="{horizon}" x2="{x:.0}" y2="{HEADER}"/>"##
        )?;
    }
    s.push_str("</g>");
    Ok(())
}

fn rooftop(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2) = (p.accent, p.accent2);
    write!(
        s,
        r##"<circle cx="1068" cy="104" r="58" fill="{acc}" fill-opacity="0.5" filter="url(#blur)"/><circle cx="1068" cy="104" r="52" fill="{text}"/><circle cx="1088" cy="92" r="46" fill="{bg}"/>"##,
        text = p.text,
        bg = p.bg.0,
    )?;
    skyline(s, 3, 330.0, p.deep, acc)?;
    let mut r = Lcg(99);
    write!(
        s,
        r##"<g stroke="{acc}" stroke-opacity="0.16" stroke-width="1.2">"##
    )?;
    for _ in 0..140 {
        let (x, y) = (X0 + r.next() * 720.0, r.next() * HEADER);
        let len = 14.0 + r.next() * 24.0;
        write!(
            s,
            r##"<line x1="{x:.0}" y1="{y:.0}" x2="{x2:.0}" y2="{y2:.0}"/>"##,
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
        r##"<g font-family="{MONO_FONT}" font-size="17" font-weight="bold">"##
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
                r##"<text x="{x:.0}" y="{y:.0}" fill="{fill}" fill-opacity="{op:.2}">{c}</text>"##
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
        r##"<defs><radialGradient id="rad" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="{acc}" stop-opacity="0.18"/><stop offset="1" stop-color="{acc}" stop-opacity="0"/></radialGradient>
<linearGradient id="sweep" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="{acc}" stop-opacity="0"/><stop offset="1" stop-color="{acc}" stop-opacity="0.5"/></linearGradient></defs>
<circle cx="{cx}" cy="{cy}" r="205" fill="url(#rad)"/>
<g fill="none" stroke="{acc}" stroke-opacity="0.4" stroke-width="1.5"><circle cx="{cx}" cy="{cy}" r="70"/><circle cx="{cx}" cy="{cy}" r="140"/><circle cx="{cx}" cy="{cy}" r="205"/>
<line x1="{l}" y1="{cy}" x2="{rr}" y2="{cy}"/><line x1="{cx}" y1="10" x2="{cx}" y2="420"/></g>
<path d="M{cx},{cy} L{sx:.0},{sy:.0} A205,205 0 0 1 {ex:.0},{ey:.0} Z" fill="url(#sweep)"/>
<line x1="{cx}" y1="{cy}" x2="{ex:.0}" y2="{ey:.0}" stroke="{acc}" stroke-width="3" filter="url(#softglow)"/>"##,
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
            r##"<circle cx="{bx}" cy="{by}" r="6" fill="{acc2}" filter="url(#glow)"/><circle cx="{bx}" cy="{by}" r="14" fill="none" stroke="{acc2}" stroke-opacity="0.5"/><text x="{tx}" y="{ty}" font-family="{MONO_FONT}" font-size="13" fill="{acc2}">{label}</text>"##,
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
            r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="6" fill="{bg}" fill-opacity="0.85" stroke="{c}" stroke-width="3" filter="url(#softglow)"/><text x="{tx}" y="{ty}" font-family="{TITLE_FONT}" font-size="{size}" fill="{c}" text-anchor="middle" filter="url(#softglow)">{text}</text>"##,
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
        r##"<g fill="none" stroke-width="2" stroke-linecap="round">"##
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
            r##"<path d="{d}" stroke="{c}" stroke-opacity="{op}"/><circle cx="{x:.0}" cy="{y:.0}" r="4" fill="{c}" fill-opacity="{op}"/>"##
        )?;
    }
    s.push_str("</g>");
    write!(
        s,
        r##"<rect x="610" y="300" width="120" height="90" rx="6" fill="{deep}" stroke="{acc}" stroke-width="2"/><text x="670" y="352" font-family="{MONO_FONT}" font-size="18" font-weight="bold" fill="{acc}" text-anchor="middle">K9-CPU</text>"##,
        deep = p.deep,
    )?;
    for i in 0..6 {
        let x = 622.0 + i as f64 * 19.0;
        write!(
            s,
            r##"<rect x="{x}" y="290" width="6" height="10" fill="{acc}"/><rect x="{x}" y="390" width="6" height="10" fill="{acc}"/>"##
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
            r##"<rect x="{x:.0}" y="{y:.0}" width="{w:.0}" height="{h:.0}" fill="{c}" fill-opacity="{o:.2}"/>"##,
            o = 0.06 + r.next() * 0.3,
        )?;
    }
    write!(
        s,
        r##"<g font-family="{TITLE_FONT}" font-size="86"><text x="{x2}" y="230" fill="{a2}" fill-opacity="0.25">ERR 0x2077</text><text x="590" y="226" fill="{a}" fill-opacity="0.22">ERR 0x2077</text></g>
<text x="596" y="404" font-family="{MONO_FONT}" font-size="14" fill="{a2}">SIGNAL LOST · NOSE OK · RETRY 3/3</text>"##,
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
        r##"<defs><radialGradient id="planet" cx="0.35" cy="0.35" r="0.75"><stop offset="0" stop-color="{acc}"/><stop offset="1" stop-color="{deep}"/></radialGradient></defs>
<circle cx="1080" cy="120" r="96" fill="{acc}" fill-opacity="0.3" filter="url(#blur)"/>
<ellipse cx="1080" cy="120" rx="160" ry="30" fill="none" stroke="{acc2}" stroke-width="5" stroke-opacity="0.5" transform="rotate(-18 1080 120)"/>
<circle cx="1080" cy="120" r="88" fill="url(#planet)"/>
<path d="M928,160 A160,30 0 0 0 1232,80" fill="none" stroke="{acc2}" stroke-width="5" transform="rotate(-18 1080 120)" stroke-opacity="0.9"/>
<circle cx="640" cy="90" r="22" fill="{text}" fill-opacity="0.8"/><circle cx="648" cy="84" r="20" fill="{bg}"/>
<g transform="translate(660 330) rotate(-20)"><rect x="-30" y="-8" width="60" height="16" fill="{acc2}" fill-opacity="0.7"/><rect x="-8" y="-14" width="16" height="28" fill="{text}"/></g>
<text x="620" y="380" font-family="{MONO_FONT}" font-size="13" fill="{acc2}">K9-SAT · ОРБИТА 408 КМ</text>"##,
        deep = p.deep,
        text = p.text,
        bg = p.bg.0,
    )?;
    Ok(())
}

fn rain(s: &mut String, seed: u64, n: usize, color: &str, opacity: f64) -> Result<()> {
    let mut r = Lcg(seed);
    write!(
        s,
        r##"<g stroke="{color}" stroke-opacity="{opacity}" stroke-width="1.5">"##
    )?;
    for _ in 0..n {
        let (x, y) = (X0 + r.next() * 720.0, r.next() * HEADER);
        let l = 14.0 + r.next() * 18.0;
        write!(
            s,
            r##"<line x1="{x:.0}" y1="{y:.0}" x2="{x2:.0}" y2="{y2:.0}"/>"##,
            x2 = x - l * 0.3,
            y2 = y + l
        )?;
    }
    s.push_str("</g>");
    Ok(())
}

fn interior(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2, deep) = (p.accent, p.accent2, p.deep);
    // Wall, window with the city, shelf, poster, string lights.
    write!(
        s,
        r##"<rect x="560" y="0" width="720" height="{HEADER}" fill="{deep}" fill-opacity="0.55"/>
<g stroke="#000" stroke-opacity="0.18" stroke-width="2">{planks}</g>
<rect x="600" y="60" width="230" height="250" fill="{bg}" stroke="#2a2a2a" stroke-width="12"/>"##,
        bg = p.bg.0,
        planks = (0..12)
            .map(|i| format!(
                r##"<line x1="{x}" y1="0" x2="{x}" y2="{HEADER}"/>"##,
                x = 560 + i * 64
            ))
            .collect::<String>(),
    )?;
    write!(
        s,
        r##"<defs><clipPath id="win"><rect x="606" y="66" width="218" height="238"/></clipPath></defs><g clip-path="url(#win)">"##
    )?;
    stars(s, 91, 18, 140.0)?;
    write!(
        s,
        r##"<circle cx="780" cy="110" r="22" fill="#fff6d0" filter="url(#softglow)"/>"##
    )?;
    skyline(s, 33, 310.0, p.deep, acc)?;
    s.push_str("</g>");
    write!(
        s,
        r##"<line x1="715" y1="60" x2="715" y2="310" stroke="#2a2a2a" stroke-width="8"/><line x1="600" y1="185" x2="830" y2="185" stroke="#2a2a2a" stroke-width="8"/>
<rect x="590" y="306" width="250" height="14" fill="#3a2a1c" stroke="#000"/>
<rect x="1130" y="70" width="110" height="150" fill="{acc2}" fill-opacity="0.2" stroke="{acc2}" stroke-width="3"/><text x="1185" y="130" font-family="{TITLE_FONT}" font-size="22" fill="{acc2}" text-anchor="middle">ДЫШИ</text><text x="1185" y="160" font-family="{MONO_FONT}" font-size="12" fill="{acc2}" text-anchor="middle">ГЛУБЖЕ</text><circle cx="1185" cy="190" r="12" fill="none" stroke="{acc2}" stroke-width="3"/>
<path d="M560,30 C700,60 840,20 980,50 C1080,70 1180,30 1280,50" fill="none" stroke="#333" stroke-width="2"/>
<g filter="url(#glow)">{bulbs}</g>
<rect x="560" y="404" width="720" height="26" fill="#000" fill-opacity="0.45"/><path d="M640,410 h500" stroke="{acc}" stroke-opacity="0.3" stroke-width="2"/>"##,
        bulbs = (0..14)
            .map(|i| {
                let x = 580.0 + i as f64 * 50.0;
                let y = 40.0 + 14.0 * ((i as f64) * 1.3).sin();
                let c = if i % 2 == 0 { acc } else { acc2 };
                format!(r##"<circle cx="{x:.0}" cy="{y:.0}" r="5" fill="{c}"/>"##)
            })
            .collect::<String>(),
    )?;
    Ok(())
}

fn aurora(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2, deep) = (p.accent, p.accent2, p.deep);
    stars(s, 61, 60, 260.0)?;
    write!(
        s,
        r##"<defs><linearGradient id="aur" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{acc}" stop-opacity="0"/><stop offset="0.6" stop-color="{acc}" stop-opacity="0.55"/><stop offset="1" stop-color="{acc2}" stop-opacity="0"/></linearGradient></defs>
<g filter="url(#softglow)"><path d="M560,140 C660,60 760,180 880,90 C980,20 1080,140 1280,60 L1280,200 C1080,260 980,150 880,220 C760,300 660,170 560,250 Z" fill="url(#aur)"/>
<path d="M620,60 C720,0 820,110 960,40 C1060,-10 1160,80 1280,20 L1280,90 C1160,140 1060,60 960,110 C820,180 720,70 620,130 Z" fill="url(#aur)" opacity="0.6"/></g>
<polygon points="560,430 640,250 700,310 800,200 880,300 960,230 1060,320 1140,240 1280,330 1280,430" fill="{deep}" stroke="{acc}" stroke-opacity="0.5" stroke-width="2"/>
<g fill="#eef6ff" fill-opacity="0.85"><polygon points="800,200 770,250 790,246 800,262 812,244 830,250"/><polygon points="960,230 936,272 954,266 964,280 976,264 990,268"/><polygon points="1140,240 1116,282 1134,276 1146,290 1156,276 1170,282"/><polygon points="640,250 620,292 636,288 648,300 656,288"/></g>
<g fill="{deep}" stroke="#000" stroke-opacity="0.4">{trees}</g>"##,
        trees = (0..16)
            .map(|i| {
                let x = 570.0 + i as f64 * 46.0;
                let h = 40.0 + ((i * 37) % 30) as f64;
                format!(
                    r##"<polygon points="{x:.0},430 {a:.0},{t:.0} {b:.0},430"/>"##,
                    a = x + 14.0,
                    b = x + 28.0,
                    t = 430.0 - h
                )
            })
            .collect::<String>(),
    )?;
    Ok(())
}

fn harbor(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2, deep) = (p.accent, p.accent2, p.deep);
    stars(s, 17, 34, 200.0)?;
    write!(
        s,
        r##"<circle cx="1100" cy="100" r="46" fill="#fff4d6" filter="url(#softglow)"/><circle cx="1084" cy="92" r="8" fill="#000" fill-opacity="0.08"/><circle cx="1112" cy="116" r="6" fill="#000" fill-opacity="0.08"/>
<g fill="{deep}" stroke="{acc}" stroke-opacity="0.6" stroke-width="2"><path d="M640,300 L640,130 L650,130 L650,300 Z M620,140 L760,140 L760,150 L620,150 Z M740,150 L740,220"/><path d="M860,300 L860,110 L872,110 L872,300 Z M840,120 L1000,120 L1000,132 L840,132 Z M990,132 L990,200"/></g>
<rect x="720" y="210" width="40" height="24" fill="{acc2}" fill-opacity="0.6"/><rect x="972" y="190" width="40" height="24" fill="{acc}" fill-opacity="0.6"/>
<path d="M560,300 L1280,300 L1280,{HEADER} L560,{HEADER} Z" fill="{bg}"/>
<g fill="{deep}"><rect x="600" y="270" width="180" height="30"/><rect x="620" y="250" width="40" height="20" fill="{acc}" fill-opacity="0.7"/><rect x="664" y="250" width="40" height="20" fill="{acc2}" fill-opacity="0.7"/><rect x="708" y="250" width="40" height="20" fill="{acc}" fill-opacity="0.5"/></g>
<g stroke="#fff4d6" stroke-opacity="0.45" stroke-width="3">{glints}</g>
<g stroke="{acc}" stroke-opacity="0.25" stroke-width="2">{waves}</g>"##,
        bg = p.bg.1,
        glints = (0..9)
            .map(|i| {
                let y = 312.0 + i as f64 * 12.0;
                let w = 60.0 - i as f64 * 5.0;
                format!(r##"<line x1="{a:.0}" y1="{y:.0}" x2="{b:.0}" y2="{y:.0}"/>"##, a = 1100.0 - w / 2.0, b = 1100.0 + w / 2.0)
            })
            .collect::<String>(),
        waves = (0..6)
            .map(|i| format!(r##"<path d="M560,{y} q30,-6 60,0 t60,0 t60,0 t60,0 t60,0 t60,0 t60,0 t60,0 t60,0 t60,0 t60,0 t60,0" fill="none"/>"##, y = 320 + i * 18))
            .collect::<String>(),
    )?;
    Ok(())
}

fn alley(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2, deep) = (p.accent, p.accent2, p.deep);
    write!(
        s,
        r##"<polygon points="560,0 760,0 820,300 560,430" fill="{deep}"/><polygon points="1280,0 1060,0 1000,300 1280,430" fill="{deep}"/>
<polygon points="760,0 1060,0 1000,300 820,300" fill="{bg}"/>
<g fill="#000" fill-opacity="0.35">{bricks}</g>
<g font-family="{TITLE_FONT}" filter="url(#softglow)"><rect x="600" y="70" width="120" height="44" rx="6" fill="none" stroke="{acc}" stroke-width="3"/><text x="660" y="100" font-size="22" fill="{acc}" text-anchor="middle">РАМЕН</text>
<rect x="1110" y="110" width="140" height="44" rx="6" fill="none" stroke="{acc2}" stroke-width="3"/><text x="1180" y="140" font-size="22" fill="{acc2}" text-anchor="middle">24/7 K9</text>
<text x="640" y="220" font-size="38" fill="{acc2}" transform="rotate(-90 640 220)">ОТЕЛЬ</text></g>
<g stroke="#555" stroke-width="3" fill="none"><path d="M760,40 C860,70 960,70 1060,40"/><path d="M780,120 C860,140 960,140 1040,120"/></g>
<g fill="{acc}" fill-opacity="0.55">{lanterns}</g>
<polygon points="820,300 1000,300 1280,430 560,430" fill="#000" fill-opacity="0.4"/>
<g fill="{acc}" fill-opacity="0.18"><ellipse cx="760" cy="400" rx="70" ry="8"/><ellipse cx="1080" cy="410" rx="90" ry="9"/></g><g fill="{acc2}" fill-opacity="0.18"><ellipse cx="920" cy="360" rx="50" ry="6"/></g>
<rect x="1150" y="300" width="60" height="80" fill="#1a1a1a" stroke="{acc}" stroke-opacity="0.4"/><rect x="1146" y="296" width="68" height="10" fill="#222"/>"##,
        bg = p.bg.1,
        bricks = (0..30)
            .map(|i| {
                let x = 570.0 + (i % 5) as f64 * 34.0 + if (i / 5) % 2 == 0 { 0.0 } else { 16.0 };
                let y = 160.0 + (i / 5) as f64 * 24.0;
                format!(r##"<rect x="{x:.0}" y="{y:.0}" width="28" height="18"/>"##)
            })
            .collect::<String>(),
        lanterns = (0..5)
            .map(|i| format!(
                r##"<ellipse cx="{x}" cy="{y}" rx="8" ry="11"/>"##,
                x = 790 + i * 50,
                y = 60 + (i % 2) * 8
            ))
            .collect::<String>(),
    )?;
    rain(s, 909, 120, "#cfe8ff", 0.35)
}

fn servers(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2) = (p.accent, p.accent2);
    let mut r = Lcg(8080);
    write!(
        s,
        r##"<rect x="560" y="0" width="720" height="{HEADER}" fill="#000" fill-opacity="0.3"/>"##
    )?;
    for i in 0..6 {
        let x = 580.0 + i as f64 * 112.0;
        write!(
            s,
            r##"<rect x="{x:.0}" y="30" width="96" height="390" fill="#101317" stroke="#2c323a" stroke-width="3"/>"##
        )?;
        for j in 0..14 {
            let y = 44.0 + j as f64 * 26.0;
            write!(
                s,
                r##"<rect x="{a:.0}" y="{y:.0}" width="80" height="20" fill="#181c22" stroke="#000"/>"##,
                a = x + 8.0
            )?;
            for k in 0..4 {
                if r.next() < 0.6 {
                    let c = if r.next() < 0.75 { acc } else { acc2 };
                    write!(
                        s,
                        r##"<circle cx="{cx:.0}" cy="{cy:.0}" r="2.4" fill="{c}"/>"##,
                        cx = x + 16.0 + k as f64 * 8.0,
                        cy = y + 10.0
                    )?;
                }
            }
            write!(
                s,
                r##"<rect x="{a:.0}" y="{b:.0}" width="28" height="6" fill="#000" fill-opacity="0.6"/>"##,
                a = x + 52.0,
                b = y + 7.0
            )?;
        }
    }
    write!(
        s,
        r##"<g stroke="{acc}" stroke-opacity="0.35" stroke-width="2" fill="none"><path d="M560,20 H1280"/><path d="M620,20 V30 M732,20 V30 M844,20 V30 M956,20 V30 M1068,20 V30"/></g>
<rect x="560" y="420" width="720" height="10" fill="{acc}" fill-opacity="0.2"/>"##
    )?;
    Ok(())
}

fn lab(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, acc2, deep) = (p.accent, p.accent2, p.deep);
    write!(
        s,
        r##"<rect x="560" y="0" width="720" height="{HEADER}" fill="{deep}" fill-opacity="0.5"/>
<g stroke="{acc}" stroke-opacity="0.15">{tiles}</g>
<rect x="560" y="330" width="720" height="18" fill="#2a2f35" stroke="#000"/><rect x="560" y="348" width="720" height="82" fill="#15181c"/>
<g stroke="#000" stroke-width="2.5">
<path d="M610,330 L610,250 L600,250 L600,240 L640,240 L640,250 L630,250 L630,330 Z" fill="{acc}" fill-opacity="0.35"/>
<path d="M680,330 C650,330 650,290 690,270 L690,220 L710,220 L710,270 C750,290 750,330 720,330 Z" fill="{acc2}" fill-opacity="0.45"/>
<path d="M1120,330 L1120,230 L1140,230 L1140,330 Z M1160,330 L1160,200 L1180,200 L1180,330 Z M1200,330 L1200,250 L1220,250 L1220,330 Z" fill="{acc}" fill-opacity="0.4"/></g>
<rect x="1110" y="300" width="120" height="30" fill="#333" stroke="#000"/>
<g fill="{acc2}" fill-opacity="0.35" filter="url(#blur)"><circle cx="700" cy="200" r="50"/><circle cx="1170" cy="170" r="44"/></g>
<g fill="{acc2}" fill-opacity="0.7"><circle cx="700" cy="250" r="5"/><circle cx="710" cy="232" r="3.5"/><circle cx="694" cy="214" r="3"/></g>
<rect x="760" y="60" width="140" height="80" fill="#0b0e10" stroke="{acc}" stroke-width="2"/><path d="M770,120 L790,100 L810,112 L830,80 L850,96 L870,74 L890,90" fill="none" stroke="{acc}" stroke-width="2"/>
<text x="830" y="78" font-family="{MONO_FONT}" font-size="11" fill="{acc}" text-anchor="middle">ГАЗОАНАЛИЗ</text>
<path d="M1040,40 L1080,40 L1060,74 Z" fill="#ffd400" stroke="#000" stroke-width="2"/><text x="1060" y="66" font-family="{TITLE_FONT}" font-size="16" fill="#000" text-anchor="middle">!</text>"##,
        tiles = (0..12)
            .map(|i| format!(r##"<line x1="{x}" y1="0" x2="{x}" y2="330"/><line x1="560" y1="{y}" x2="1280" y2="{y}"/>"##, x = 560 + i * 60, y = i * 30))
            .collect::<String>(),
    )?;
    Ok(())
}

fn inferno(s: &mut String, p: &Palette) -> Result<()> {
    let deep = p.deep;
    write!(
        s,
        r##"<defs><linearGradient id="hell" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#300000" stop-opacity="0"/><stop offset="1" stop-color="#ff3a00" stop-opacity="0.6"/></linearGradient></defs>
<rect x="560" y="0" width="720" height="{HEADER}" fill="url(#hell)"/>"##
    )?;
    skyline(s, 666, 430.0, deep, "#ffb347")?;
    let mut r = Lcg(451);
    s.push_str(r##"<g filter="url(#softglow)">"##);
    for _ in 0..9 {
        let x = X0 + r.next() * 700.0;
        let h = 60.0 + r.next() * 120.0;
        let w = 30.0 + r.next() * 30.0;
        write!(
            s,
            r##"<path d="M{a:.0},430 C{a:.0},{m:.0} {x:.0},{t1:.0} {x:.0},{t:.0} C{x:.0},{t1:.0} {b:.0},{m:.0} {b:.0},430 Z" fill="#ff5a00" fill-opacity="0.8"/><path d="M{c:.0},430 C{c:.0},{m2:.0} {x:.0},{t2:.0} {x:.0},{t3:.0} C{x:.0},{t2:.0} {d:.0},{m2:.0} {d:.0},430 Z" fill="#ffd84a"/>"##,
            a = x - w,
            b = x + w,
            c = x - w * 0.5,
            d = x + w * 0.5,
            t = 430.0 - h,
            t1 = 430.0 - h * 0.6,
            m = 430.0 - h * 0.3,
            t3 = 430.0 - h * 0.6,
            t2 = 430.0 - h * 0.4,
            m2 = 430.0 - h * 0.2,
        )?;
    }
    s.push_str("</g>");
    for _ in 0..30 {
        let (x, y) = (X0 + r.next() * 720.0, r.next() * 380.0);
        write!(
            s,
            r##"<circle cx="{x:.0}" cy="{y:.0}" r="{rad:.1}" fill="#ffb347" fill-opacity="{o:.2}"/>"##,
            rad = 1.0 + r.next() * 2.5,
            o = 0.4 + r.next() * 0.6
        )?;
    }
    Ok(())
}

fn storm(s: &mut String, p: &Palette) -> Result<()> {
    let (acc, deep) = (p.accent, p.deep);
    write!(
        s,
        r##"<g fill="#2a2d36" fill-opacity="0.9"><ellipse cx="700" cy="40" rx="200" ry="70"/><ellipse cx="950" cy="20" rx="240" ry="80"/><ellipse cx="1180" cy="50" rx="200" ry="80"/></g>
<g fill="#3a3e4a" fill-opacity="0.8"><ellipse cx="820" cy="70" rx="140" ry="40"/><ellipse cx="1080" cy="80" rx="150" ry="40"/></g>
<rect x="560" y="0" width="720" height="{HEADER}" fill="#cfe2ff" fill-opacity="0.05"/>
<path d="M1010,90 L980,170 L1004,170 L960,270 L1040,150 L1012,150 L1046,90 Z" fill="#fff" filter="url(#glow)"/>
<path d="M700,100 L688,150 L702,150 L680,210 L716,140 L700,140 L716,100 Z" fill="{acc}" filter="url(#glow)"/>"##
    )?;
    skyline(s, 4242, 430.0, deep, acc)?;
    rain(s, 777, 200, "#cfe8ff", 0.4)
}
