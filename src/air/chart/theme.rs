//! Picture styles: palette, header backdrop and the Malinois on duty.

use std::fmt::Write;

use anyhow::Result;

use super::WIDTH;
use super::svg::{HEADER, MONO_FONT, esc};
use crate::air::metric::Level;

pub const LEVELS: [Level; 4] = [Level::Green, Level::Yellow, Level::Red, Level::Black];

/// Neon traffic light, the same in every style so levels always read the same.
pub fn level_color(level: Level) -> &'static str {
    match level {
        Level::Green => "#3dff8b",
        Level::Yellow => "#ffe14d",
        Level::Red => "#ff3864",
        Level::Black => "#c44dff",
    }
}

pub fn level_name(level: Level) -> &'static str {
    match level {
        Level::Green => "норма",
        Level::Yellow => "повышено",
        Level::Red => "высоко",
        Level::Black => "опасно",
    }
}

pub struct Theme {
    pub name: &'static str,
    pub tag: &'static str,
    pub bg: (&'static str, &'static str),
    pub accent: &'static str,
    pub accent2: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    pub grid: &'static str,
    pub card: &'static str,
    pub backdrop: fn(&mut String, &Theme) -> Result<()>,
}

pub const THEMES: [Theme; 3] = [
    Theme {
        name: "ШАБЛОН 1/3 · НОЧНОЙ ДОЗОР",
        tag: "◉ REC · K9 NVG · МАЛИНУА НА ПОСТУ",
        bg: ("#010c05", "#03140a"),
        accent: "#39ff6a",
        accent2: "#00ffd0",
        text: "#d9ffe0",
        muted: "#5f9a6c",
        grid: "#1d4a2b",
        card: "#041a0c",
        backdrop: patrol,
    },
    Theme {
        name: "ШАБЛОН 2/3 · НЕОН-ПАТРУЛЬ",
        tag: "▲ NEON K9 · СИНТВЕЙВ-ДОЗОР",
        bg: ("#0d0221", "#1a0533"),
        accent: "#ff2fd6",
        accent2: "#00e5ff",
        text: "#f7ecff",
        muted: "#a084c8",
        grid: "#3f2468",
        card: "#160634",
        backdrop: neon,
    },
    Theme {
        name: "ШАБЛОН 3/3 · СИСТЕМА К-9",
        tag: "■ СИСТЕМА К-9 · ОХРАНА ВОЗДУХА",
        bg: ("#0e0902", "#1b1104"),
        accent: "#ffb000",
        accent2: "#ff5e1a",
        text: "#ffeccc",
        muted: "#a88752",
        grid: "#4a3410",
        card: "#1c1205",
        backdrop: sentinel,
    },
];

/// The dog art with this theme's colours filled in.
fn dog(art: &str, coat: (&str, &str), mask: &str, rim: &str, lens: &str, acc2: &str) -> String {
    art.replace("%COAT1%", coat.0)
        .replace("%COAT2%", coat.1)
        .replace("%MASK%", mask)
        .replace("%RIM%", rim)
        .replace("%LENS%", lens)
        .replace("%ACC2%", acc2)
}

/// Tiny deterministic generator so every picture of a style looks the same.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn skyline(s: &mut String, seed: u64, x0: f64, base: f64, fill: &str, light: &str) -> Result<()> {
    let mut r = Lcg(seed);
    let mut x = x0;
    while x < WIDTH as f64 {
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

fn patrol(s: &mut String, t: &Theme) -> Result<()> {
    let (acc, acc2) = (t.accent, t.accent2);
    // Night-vision viewport behind the dog.
    write!(
        s,
        r#"<defs><radialGradient id="nv" cx="0.5" cy="0.5" r="0.5"><stop offset="0" stop-color="{acc}" stop-opacity="0.22"/><stop offset="1" stop-color="{acc}" stop-opacity="0.02"/></radialGradient>
<clipPath id="nvclip"><circle cx="790" cy="212" r="196"/><circle cx="1000" cy="212" r="196"/></clipPath></defs>
<g clip-path="url(#nvclip)"><rect x="560" y="0" width="640" height="{HEADER}" fill="url(#nv)"/>"#
    )?;
    skyline(s, 7, 560.0, 420.0, "#052a12", acc)?;
    write!(
        s,
        r#"</g>
<g fill="none" stroke="{acc}" stroke-opacity="0.5" stroke-width="2"><circle cx="790" cy="212" r="196"/><circle cx="1000" cy="212" r="196"/></g>
<g stroke="{acc}" stroke-opacity="0.35" stroke-width="1"><line x1="600" y1="212" x2="1190" y2="212"/><line x1="895" y1="20" x2="895" y2="404"/></g>
<g font-family="{MONO_FONT}" font-size="15" fill="{acc}"><text x="560" y="34">● REC 02:14:55</text><text x="560" y="56" fill="{acc2}">IR ON · 4.0x</text></g>
<g transform="translate(700 26) scale(0.98)">"#
    )?;
    s.push_str(&dog(
        include_str!("../../../assets/dogs/patrol.svg"),
        ("#1d3b22", "#0b2412"),
        "#06120a",
        acc,
        "#b8ff3d",
        acc2,
    ));
    s.push_str("</g>");
    Ok(())
}

fn neon(s: &mut String, t: &Theme) -> Result<()> {
    let (acc, acc2) = (t.accent, t.accent2);
    let (cx, cy, r) = (905.0, 250.0, 176.0);
    write!(
        s,
        r##"<defs><linearGradient id="sun" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffe66d"/><stop offset="0.55" stop-color="#ff7ab6"/><stop offset="1" stop-color="{acc}"/></linearGradient></defs>
<circle cx="{cx}" cy="{cy}" r="{r}" fill="{acc}" fill-opacity="0.35" filter="url(#blur)"/>
<circle cx="{cx}" cy="{cy}" r="{r}" fill="url(#sun)"/>"##
    )?;
    // Stripes cut through the lower half of the sun.
    let mut y = cy + 10.0;
    let mut h = 4.0;
    while y < cy + r {
        write!(
            s,
            r##"<rect x="{x}" y="{y:.0}" width="{w}" height="{h:.0}" fill="#130429"/>"##,
            x = cx - r,
            w = 2.0 * r,
        )?;
        y += 22.0;
        h += 3.0;
    }
    // Mountains, horizon and the perspective floor grid.
    let horizon = 372.0;
    write!(
        s,
        r##"<polygon points="560,{horizon} 640,300 700,336 790,262 860,330 950,284 1040,340 1110,290 1200,330 1200,{horizon}" fill="#1b0838" stroke="{acc2}" stroke-width="2" stroke-opacity="0.8"/>
<rect x="560" y="{horizon}" width="640" height="{fh}" fill="#12032a"/>
<g stroke="{acc}" stroke-opacity="0.7" stroke-width="1.5">"##,
        fh = HEADER - horizon,
    )?;
    let mut gy = 0.0;
    let mut step = 4.0;
    while horizon + gy < HEADER {
        write!(
            s,
            r#"<line x1="560" y1="{y:.1}" x2="1200" y2="{y:.1}"/>"#,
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
    // Sparkles.
    let mut rng = Lcg(42);
    for _ in 0..40 {
        let (x, y) = (560.0 + rng.next() * 640.0, 10.0 + rng.next() * 200.0);
        write!(
            s,
            r##"<circle cx="{x:.0}" cy="{y:.0}" r="{r:.1}" fill="#fff" fill-opacity="{o:.2}"/>"##,
            r = 0.8 + rng.next() * 1.6,
            o = 0.3 + rng.next() * 0.6,
        )?;
    }
    write!(s, r#"<g transform="translate(712 0)">"#)?;
    s.push_str(&dog(
        include_str!("../../../assets/dogs/neon.svg"),
        ("#3a2252", "#1a0c30"),
        "#0c0418",
        acc2,
        acc,
        acc2,
    ));
    s.push_str("</g>");
    Ok(())
}

fn sentinel(s: &mut String, t: &Theme) -> Result<()> {
    let (acc, acc2) = (t.accent, t.accent2);
    write!(
        s,
        r##"<circle cx="1068" cy="104" r="58" fill="{acc}" fill-opacity="0.5" filter="url(#blur)"/><circle cx="1068" cy="104" r="52" fill="#ffd27a"/><circle cx="1088" cy="92" r="46" fill="{bg}"/>"##,
        bg = t.bg.0,
    )?;
    skyline(s, 3, 560.0, 330.0, "#1d1406", acc)?;
    // Rain.
    let mut r = Lcg(99);
    write!(
        s,
        r#"<g stroke="{acc}" stroke-opacity="0.16" stroke-width="1.2">"#
    )?;
    for _ in 0..140 {
        let (x, y) = (560.0 + r.next() * 660.0, r.next() * HEADER);
        let len = 14.0 + r.next() * 24.0;
        write!(
            s,
            r#"<line x1="{x:.0}" y1="{y:.0}" x2="{x2:.0}" y2="{y2:.0}"/>"#,
            x2 = x - len * 0.25,
            y2 = y + len,
        )?;
    }
    s.push_str("</g>");
    // Rooftop with an antenna, and a targeting frame around the dog.
    write!(
        s,
        r##"<polygon points="600,{rt} 1200,{rt} 1200,{HEADER} 560,{HEADER}" fill="#0a0702" stroke="{acc}" stroke-width="2"/>
<line x1="1130" y1="{rt}" x2="1130" y2="150" stroke="{acc}" stroke-width="3"/><line x1="1110" y1="190" x2="1150" y2="190" stroke="{acc}" stroke-width="2"/>
<circle cx="1130" cy="148" r="5" fill="{acc2}" filter="url(#glow)"/>
<g fill="none" stroke="{acc2}" stroke-width="3"><path d="M740,30 h-24 v24"/><path d="M1060,30 h24 v24"/><path d="M740,{fb} h-24 v-24"/><path d="M1060,{fb} h24 v-24"/></g>
<text x="716" y="22" font-family="{MONO_FONT}" font-size="14" fill="{acc2}">ЦЕЛЬ: МАЛИНУА · СВОЙ · {id}</text>"##,
        rt = 388.0,
        fb = 392.0,
        id = esc("ID#K9-07"),
    )?;
    write!(s, r#"<g transform="translate(786 34) scale(0.8)">"#)?;
    s.push_str(&dog(
        include_str!("../../../assets/dogs/sentinel.svg"),
        ("#5a3a12", "#2a1a06"),
        "#120b02",
        acc,
        "#ff8a1a",
        acc2,
    ));
    s.push_str("</g>");
    Ok(())
}
