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
    /// Top and bottom image-macro text.
    Caption(&'static str, &'static str),
    /// Doge-style words scattered around.
    Doge([&'static str; 4]),
    /// Laser beams from the lenses.
    Laser,
    /// Pixel sunglasses over the goggles.
    DealWithIt,
}

/// The header area right of the title, where overlays may draw.
const CLIP: &str =
    r#"<clipPath id="memeclip"><rect x="540" y="0" width="740" height="430"/></clipPath>"#;

impl Meme {
    pub fn draw(self, s: &mut String, p: &Palette, dog: Dog) -> Result<()> {
        match self {
            Meme::Plain => Ok(()),
            Meme::Bubble(a, b) => bubble(s, a, b),
            Meme::Caption(a, b) => caption(s, a, b),
            Meme::Doge(words) => doge(s, p, words),
            Meme::Laser => laser(s, dog),
            Meme::DealWithIt => deal_with_it(s, dog),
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

fn caption(s: &mut String, a: &str, b: &str) -> Result<()> {
    let style = r##"font-family="Russo One" font-size="34" fill="#fff" stroke="#000" stroke-width="7" stroke-linejoin="round" paint-order="stroke" text-anchor="middle""##;
    write!(
        s,
        r#"<text x="910" y="48" {style}>{a}</text><text x="910" y="414" {style}>{b}</text>"#,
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
        write!(
            s,
            r##"<text x="{x}" y="{y}" transform="rotate({rot} {x} {y})" font-family="{TITLE_FONT}" font-size="28" fill="{c}" stroke="#000" stroke-width="4" paint-order="stroke" filter="url(#softglow)">{w}</text>"##,
            w = esc(word),
        )?;
    }
    Ok(())
}

fn laser(s: &mut String, dog: Dog) -> Result<()> {
    write!(s, r#"<defs>{CLIP}</defs><g clip-path="url(#memeclip)">"#)?;
    let eyes = dog.eyes();
    for (i, &(x, y)) in eyes.iter().enumerate() {
        // Head-on beams fan out towards the viewer; profile beams go where the dog looks.
        let (tx, ty) = match dog {
            Dog::Front => (if i == 0 { 540.0 } else { 1280.0 }, HEADER),
            Dog::Profile => (540.0, if i == 0 { 120.0 } else { 260.0 }),
            Dog::Sitting => (540.0, 150.0),
        };
        write!(
            s,
            r##"<line x1="{x}" y1="{y}" x2="{tx}" y2="{ty}" stroke="#ff1a1a" stroke-width="16" stroke-linecap="round" stroke-opacity="0.8" filter="url(#bigglow)"/><line x1="{x}" y1="{y}" x2="{tx}" y2="{ty}" stroke="#fff" stroke-width="4" stroke-linecap="round"/><circle cx="{x}" cy="{y}" r="14" fill="#fff" filter="url(#bigglow)"/>"##
        )?;
    }
    s.push_str("</g>");
    Ok(())
}

fn deal_with_it(s: &mut String, dog: Dog) -> Result<()> {
    // Classic pixel shades on a 12-px grid: a bar, two lenses, white glints.
    const ROWS: [&str; 4] = [
        "##################",
        "#.####..#####.####",
        " ######   ######  ",
        "  ####     ####   ",
    ];
    let eyes = dog.eyes();
    let (ex, ey) = eyes
        .iter()
        .fold((0.0, 0.0), |(x, y), &(a, b)| (x + a, y + b));
    let (cx, cy) = (ex / eyes.len() as f64, ey / eyes.len() as f64);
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
                r#"<rect x="{x:.1}" y="{y:.1}" width="{cell:.1}" height="{cell:.1}" fill="{fill}"/>"#,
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
