//! Meme overlays on top of the dog.

use std::fmt::Write;

use anyhow::Result;

use super::dog::Dog;
use super::svg::{HEADER, MONO_FONT, TITLE_FONT, esc};
use super::theme::{Palette, level_color};
use crate::air::metric::Level;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Meme {
    Plain,
    /// Speech bubble, two lines.
    Bubble(&'static str, &'static str),
    /// Thought cloud, two lines.
    Thought(&'static str, &'static str),
    /// Top and bottom image-macro text.
    Caption(&'static str, &'static str),
    /// Doge-style words scattered around.
    Doge([&'static str; 4]),
    /// Laser beams from the lenses.
    Laser,
    /// Pixel sunglasses over the goggles.
    DealWithIt,
    /// A tilted holographic sticker.
    Sticker(&'static str),
    /// A warning banner across the bottom of the header.
    Banner(&'static str),
    /// A rubber stamp.
    Stamp(&'static str),
}

/// The header area right of the title, where overlays may draw.
const CLIP: &str =
    r##"<clipPath id="memeclip"><rect x="540" y="0" width="740" height="430"/></clipPath>"##;

impl Meme {
    pub fn draw(self, s: &mut String, p: &Palette, dog: &Dog) -> Result<()> {
        match self {
            Meme::Plain => Ok(()),
            Meme::Bubble(a, b) => bubble(s, a, b),
            Meme::Thought(a, b) => thought(s, a, b, dog),
            Meme::Caption(a, b) => caption(s, a, b),
            Meme::Doge(words) => doge(s, p, words),
            Meme::Laser => laser(s, dog),
            Meme::DealWithIt => deal_with_it(s, dog),
            Meme::Sticker(t) => sticker(s, p, t),
            Meme::Banner(t) => banner(s, t),
            Meme::Stamp(t) => stamp(s, p, t),
        }
    }
}

fn bubble(s: &mut String, a: &str, b: &str) -> Result<()> {
    let longest = a.chars().count().max(b.chars().count()) as f64;
    let w = (longest * 13.5 + 40.0).max(150.0);
    let (x, y, h) = (520.0, 96.0, 84.0);
    write!(
        s,
        r##"<g filter="url(#softglow)"><path d="M{x},{y} h{w} v{h} h-{t1} l40,34 l-6,-34 h-{t2} Z" fill="#fff" stroke="#000" stroke-width="3" stroke-linejoin="round"/></g>
<g font-family="{TITLE_FONT}" font-size="22" fill="#111" text-anchor="middle"><text x="{cx}" y="{y1}">{a}</text><text x="{cx}" y="{y2}">{b}</text></g>"##,
        t1 = w * 0.3,
        t2 = w * 0.7 + 34.0,
        cx = x + w / 2.0,
        y1 = y + 36.0,
        y2 = y + 66.0,
        a = esc(a),
        b = esc(b),
    )?;
    Ok(())
}

fn thought(s: &mut String, a: &str, b: &str, dog: &Dog) -> Result<()> {
    let longest = a.chars().count().max(b.chars().count()) as f64;
    let w = (longest * 13.0 + 60.0).max(170.0);
    let (x, y) = (530.0, 40.0);
    let (cx, cy) = (x + w / 2.0, y + 50.0);
    let mut puffs = String::new();
    let n = (w / 34.0) as usize;
    for i in 0..=n {
        let px = x + 16.0 + i as f64 * (w - 32.0) / n as f64;
        let _ = write!(
            puffs,
            r##"<circle cx="{px:.0}" cy="{a:.0}" r="22"/><circle cx="{px:.0}" cy="{b:.0}" r="22"/>"##,
            a = y + 14.0,
            b = y + 86.0
        );
    }
    let eye = dog.eyes()[0];
    let (tx, ty) = (eye.0 - 60.0, eye.1 - 30.0);
    let mut dots = String::new();
    for i in 1..=3 {
        let k = i as f64 / 4.0;
        let _ = write!(
            dots,
            r##"<circle cx="{:.0}" cy="{:.0}" r="{}"/>"##,
            cx + (tx - cx) * k,
            y + 110.0 + (ty - y - 110.0) * k,
            10 - i * 2
        );
    }
    write!(
        s,
        r##"<g fill="#fff" stroke="#000" stroke-width="3">{puffs}<rect x="{x}" y="{ry}" width="{w}" height="72" rx="30"/>{dots}</g><g fill="#fff">{inner}<rect x="{x}" y="{ry}" width="{w}" height="72" rx="30"/></g>
<g font-family="{TITLE_FONT}" font-size="21" fill="#111" text-anchor="middle"><text x="{cx}" y="{y1}">{a}</text><text x="{cx}" y="{y2}">{b}</text></g>"##,
        inner = puffs.replace("r=\"22\"", "r=\"19\""),
        ry = y + 14.0,
        y1 = cy - 4.0,
        y2 = cy + 24.0,
        a = esc(a),
        b = esc(b),
    )?;
    Ok(())
}

fn caption(s: &mut String, a: &str, b: &str) -> Result<()> {
    let style = r##"font-family="Russo One" font-size="34" fill="#fff" stroke="#000" stroke-width="7" stroke-linejoin="round" paint-order="stroke" text-anchor="middle""##;
    write!(
        s,
        r##"<text x="910" y="48" {style}>{a}</text><text x="910" y="414" {style}>{b}</text>"##,
        a = esc(a),
        b = esc(b),
    )?;
    Ok(())
}

fn doge(s: &mut String, p: &Palette, words: [&str; 4]) -> Result<()> {
    let colors = [p.accent, p.accent2, level_color(Level::Yellow), p.text];
    let spots = [
        (600.0, 70.0, -8.0),
        (1030.0, 62.0, 6.0),
        (585.0, 340.0, 5.0),
        (1040.0, 300.0, -7.0),
    ];
    for ((word, (x, y, rot)), c) in words.into_iter().zip(spots).zip(colors) {
        // Keep long words inside the picture.
        let x: f64 = f64::min(x, 1186.0 - word.chars().count() as f64 * 15.0);
        write!(
            s,
            r##"<text x="{x}" y="{y}" transform="rotate({rot} {x} {y})" font-family="{TITLE_FONT}" font-size="28" fill="{c}" stroke="#000" stroke-width="4" paint-order="stroke" filter="url(#softglow)">{w}</text>"##,
            w = esc(word),
        )?;
    }
    Ok(())
}

fn laser(s: &mut String, dog: &Dog) -> Result<()> {
    write!(s, r##"<defs>{CLIP}</defs><g clip-path="url(#memeclip)">"##)?;
    let eyes = dog.eyes();
    let n = eyes.len();
    for (i, &(x, y)) in eyes.iter().enumerate() {
        // Head-on beams fan out towards the viewer; profile beams go where the dog looks.
        let (tx, ty) = if dog.looks_left() {
            (540.0, y - 80.0 + i as f64 * 120.0)
        } else if n == 1 || i == 0 {
            (540.0, HEADER)
        } else {
            (1280.0, HEADER)
        };
        write!(
            s,
            r##"<line x1="{x:.1}" y1="{y:.1}" x2="{tx}" y2="{ty:.1}" stroke="#ff1a1a" stroke-width="16" stroke-linecap="round" stroke-opacity="0.8" filter="url(#bigglow)"/><line x1="{x:.1}" y1="{y:.1}" x2="{tx}" y2="{ty:.1}" stroke="#fff" stroke-width="4" stroke-linecap="round"/><circle cx="{x:.1}" cy="{y:.1}" r="14" fill="#fff" filter="url(#bigglow)"/>"##
        )?;
    }
    s.push_str("</g>");
    Ok(())
}

fn deal_with_it(s: &mut String, dog: &Dog) -> Result<()> {
    // Classic pixel shades on a 12-px grid: a bar, two lenses, white glints.
    const ROWS: [&str; 4] = [
        "##################",
        "##.####..#####.####",
        " ######   ######  ",
        "  ####     ####   ",
    ];
    let (cx, cy) = dog.shades_at();
    let cell = 12.0 * dog.face_scale();
    let (w, h) = (ROWS[0].len() as f64 * cell, ROWS.len() as f64 * cell);
    let (x0, y0) = (cx - w / 2.0, cy - h / 2.0);
    for (r, row) in ROWS.iter().enumerate() {
        for (c, ch) in row.chars().enumerate() {
            let fill = match ch {
                '#' => "#000",
                '.' => "#fff",
                _ => continue,
            };
            write!(
                s,
                r##"<rect x="{x:.1}" y="{y:.1}" width="{cell:.1}" height="{cell:.1}" fill="{fill}"/>"##,
                x = x0 + c as f64 * cell,
                y = y0 + r as f64 * cell,
            )?;
        }
    }
    write!(
        s,
        r##"<text x="910" y="418" font-family="{MONO_FONT}" font-size="34" font-weight="bold" fill="#fff" stroke="#000" stroke-width="6" paint-order="stroke" text-anchor="middle">DEAL WITH IT</text>"##
    )?;
    Ok(())
}

fn sticker(s: &mut String, p: &Palette, t: &str) -> Result<()> {
    let w = (t.chars().count() as f64 * 14.0 + 40.0).max(120.0);
    let (x, y) = (1180.0 - w, 26.0);
    write!(
        s,
        r##"<defs><linearGradient id="holo" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{a}"/><stop offset="0.5" stop-color="#fff"/><stop offset="1" stop-color="{b}"/></linearGradient></defs>
<g transform="rotate(8 {cx} {cy})"><rect x="{x}" y="{y}" width="{w}" height="54" rx="27" fill="#000" fill-opacity="0.5" transform="translate(5 6)"/><rect x="{x}" y="{y}" width="{w}" height="54" rx="27" fill="url(#holo)" stroke="#fff" stroke-width="4"/>
<text x="{cx}" y="{ty}" font-family="{TITLE_FONT}" font-size="22" fill="#111" text-anchor="middle">{t}</text></g>"##,
        a = p.accent,
        b = p.accent2,
        cx = x + w / 2.0,
        cy = y + 27.0,
        ty = y + 35.0,
        t = esc(t),
    )?;
    Ok(())
}

fn banner(s: &mut String, t: &str) -> Result<()> {
    let text = format!("{t}  ✕  {t}  ✕  {t}");
    write!(
        s,
        r##"<g transform="rotate(-3 920 384)"><rect x="540" y="362" width="760" height="44" fill="#ff1f3d" stroke="#000" stroke-width="3"/><rect x="540" y="366" width="760" height="4" fill="#fff" fill-opacity="0.6"/><rect x="540" y="398" width="760" height="4" fill="#fff" fill-opacity="0.6"/>
<text x="920" y="393" font-family="{TITLE_FONT}" font-size="22" fill="#fff" text-anchor="middle" letter-spacing="2">{t}</text></g>"##,
        t = esc(&text),
    )?;
    Ok(())
}

fn stamp(s: &mut String, p: &Palette, t: &str) -> Result<()> {
    let w = t.chars().count() as f64 * 22.0 + 40.0;
    let (cx, cy) = (1060.0, 338.0);
    write!(
        s,
        r##"<g transform="rotate(-14 {cx} {cy})" opacity="0.88"><rect x="{x}" y="{y}" width="{w}" height="62" rx="8" fill="none" stroke="{c}" stroke-width="6"/><rect x="{x2}" y="{y2}" width="{w2}" height="50" rx="5" fill="none" stroke="{c}" stroke-width="2"/>
<text x="{cx}" y="{ty}" font-family="{TITLE_FONT}" font-size="32" fill="{c}" text-anchor="middle" letter-spacing="3">{t}</text></g>"##,
        c = p.accent,
        x = cx - w / 2.0,
        y = cy - 31.0,
        x2 = cx - w / 2.0 + 6.0,
        y2 = cy - 25.0,
        w2 = w - 12.0,
        ty = cy + 12.0,
        t = esc(t),
    )?;
    Ok(())
}
