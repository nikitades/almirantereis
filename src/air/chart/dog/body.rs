//! Bodies under the heads: sitting and standing in profile, lying head-on, peeking over a ledge.

use std::fmt::Write;

use anyhow::Result;

use super::{Affine, Dog, GEAR, Ink, Neck, limb, paw};
use crate::air::chart::mood::Mood;
use crate::air::chart::svg::{HEADER, MONO_FONT, esc};
use crate::air::chart::theme::Palette;

/// Sitting body frame: 360×460, the head sits at its top left.
pub fn sitting_frame() -> Affine {
    Affine::translate(800.0, 30.0).then(Affine::scale(0.8))
}

/// Standing body frame: 540×340, ground at y=330.
pub fn standing_frame(mood: Mood) -> Affine {
    let lean = if mood == Mood::Panic { -4.0 } else { 0.0 };
    Affine::translate(660.0, 96.0)
        .then(Affine::scale(0.88))
        .then(Affine::rotate(lean, 270.0, 200.0))
}

fn tail_path(mood: Mood, base: (f64, f64)) -> String {
    let (x, y) = base;
    match mood {
        Mood::Calm => format!(
            "M{x},{y} C{},{} {},{} {},{}",
            x + 40.0,
            y - 10.0,
            x + 70.0,
            y - 60.0,
            x + 56.0,
            y - 110.0
        ),
        Mood::Alert => format!(
            "M{x},{y} C{},{} {},{} {},{}",
            x + 40.0,
            y - 4.0,
            x + 80.0,
            y - 2.0,
            x + 118.0,
            y + 6.0
        ),
        Mood::Panic => format!(
            "M{x},{y} C{},{} {},{} {},{}",
            x + 20.0,
            y + 30.0,
            x - 10.0,
            y + 70.0,
            x - 40.0,
            y + 86.0
        ),
    }
}

fn wag(s: &mut String, ink: &Ink, x: f64, y: f64) -> Result<()> {
    write!(
        s,
        r##"<g fill="none" stroke="{rim}" stroke-width="3" stroke-linecap="round" stroke-opacity="0.8"><path d="M{a},{b} q18,-6 26,10"/><path d="M{c},{d} q20,-4 30,14"/></g>"##,
        rim = ink.rim,
        a = x + 20.0,
        b = y - 20.0,
        c = x + 30.0,
        d = y + 4.0,
    )?;
    Ok(())
}

fn patch_box(s: &mut String, d: &Dog, ink: &Ink, x: f64, y: f64, w: f64) -> Result<()> {
    write!(
        s,
        r##"<rect x="{x}" y="{y}" width="{w}" height="24" rx="3" fill="{a}"/><text x="{cx}" y="{ty}" font-family="{MONO_FONT}" font-weight="bold" font-size="15" fill="#000" text-anchor="middle">{t}</text>"##,
        a = ink.acc2,
        cx = x + w / 2.0,
        ty = y + 17.0,
        t = esc(d.patch),
    )?;
    Ok(())
}

pub fn sitting(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let (rim, c) = (ink.rim, ink.coat);
    write!(
        s,
        r##"<ellipse cx="962" cy="402" rx="150" ry="10" fill="#000" fill-opacity="0.55"/><g transform="{}">"##,
        sitting_frame().svg()
    )?;
    // Tail behind the body.
    limb(
        s,
        &tail_path(d.mood, (318.0, 440.0)),
        14.0,
        ink,
        ink.coat_dark,
    )?;
    if d.mood == Mood::Calm {
        wag(s, ink, 360.0, 330.0)?;
    }
    write!(
        s,
        r##"<path d="M120,140 C142,170 150,196 148,226 C138,300 138,380 134,445 L112,447 C104,452 108,460 120,460 L306,460 C318,458 326,452 330,440 C345,410 335,375 310,340 C290,300 282,250 282,200 C280,160 270,130 250,104 Z" fill="{c}" stroke="{rim}" stroke-width="3" filter="url(#softglow)"/>
<path d="M150,230 C180,250 200,300 204,360 L200,456 L170,456 C176,380 170,300 150,230 Z" fill="#fff" fill-opacity="0.06"/>
<g fill="none" stroke="{rim}" stroke-width="2" stroke-opacity="0.6"><path d="M300,350 C266,370 248,414 242,458"/><path d="M188,458 C190,400 194,330 200,280"/><path d="M150,230 C170,240 186,260 196,286"/><path d="M230,200 l10,16 M246,240 l10,16 M262,290 l10,14"/></g>"##
    )?;
    paw(s, 128.0, 450.0, 0.9, ink)?;
    paw(s, 182.0, 452.0, 0.9, ink)?;
    paw(s, 262.0, 452.0, 0.8, ink)?;
    match d.neck {
        Neck::Vest => {
            write!(
                s,
                r##"<path d="M146,214 C180,196 236,200 262,236 L274,310 C230,322 176,318 148,300 C150,270 150,240 146,214 Z" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/>
<g fill="{GEAR}" stroke="{rim}" stroke-width="1.5"><rect x="160" y="262" width="30" height="34" rx="3"/><rect x="196" y="264" width="30" height="34" rx="3"/><rect x="232" y="264" width="30" height="34" rx="3"/></g>"##
            )?;
            patch_box(s, d, ink, 176.0, 224.0, 64.0)?;
        }
        Neck::Harness => {
            write!(
                s,
                r##"<path d="M150,236 C190,252 240,252 264,232" fill="none" stroke="{GEAR}" stroke-width="16"/><path d="M152,300 C190,312 240,314 278,300" fill="none" stroke="{GEAR}" stroke-width="16"/>
<path d="M150,236 C190,252 240,252 264,232 M152,300 C190,312 240,314 278,300" fill="none" stroke="{a}" stroke-width="1.5"/><rect x="234" y="190" width="40" height="12" rx="4" fill="{GEAR}" stroke="{a}" stroke-width="1.5"/>"##,
                a = ink.acc2
            )?;
            patch_box(s, d, ink, 180.0, 254.0, 56.0)?;
        }
        _ => {}
    }
    s.push_str("</g>");
    Ok(())
}

/// Standing (or running) body; `near` draws the legs on the viewer's side, otherwise the far legs,
/// tail and torso.
pub fn standing(s: &mut String, d: &Dog, ink: &Ink, near: bool) -> Result<()> {
    let (rim, c) = (ink.rim, ink.coat);
    let run = d.mood == Mood::Panic;
    let frame = standing_frame(d.mood);
    if !near {
        write!(
            s,
            r##"<ellipse cx="900" cy="{gy}" rx="210" ry="10" fill="#000" fill-opacity="0.5"/>"##,
            gy = frame.apply((270.0, 330.0)).1 + 4.0
        )?;
    }
    write!(s, r##"<g transform="{}">"##, frame.svg())?;
    let (front, hind): ([&str; 2], [&str; 2]) = if run {
        (
            [
                "M150,196 C120,240 96,262 60,280",
                "M178,196 C170,250 150,284 120,316",
            ],
            [
                "M440,184 C480,220 520,250 556,262",
                "M416,190 C440,240 470,280 500,312",
            ],
        )
    } else {
        (
            [
                "M146,196 C142,240 140,280 132,318",
                "M178,196 C178,240 176,280 170,320",
            ],
            [
                "M450,182 C482,230 478,270 462,318",
                "M420,188 C446,236 444,276 430,318",
            ],
        )
    };
    if near {
        limb(s, front[0], 30.0, ink, ink.coat_dark)?;
        limb(s, hind[0], 34.0, ink, ink.coat_dark)?;
        let (fx, fy) = end(front[0]);
        let (hx, hy) = end(hind[0]);
        paw(s, fx - 6.0, fy + 4.0, 0.8, ink)?;
        paw(s, hx - 6.0, hy + 4.0, 0.8, ink)?;
        s.push_str("</g>");
        if run {
            // Speed lines and dust.
            let o = frame.apply((560.0, 150.0));
            write!(
                s,
                r##"<g stroke="{rim}" stroke-width="3" stroke-linecap="round" stroke-opacity="0.7">{lines}</g><g fill="{rim}" fill-opacity="0.18">{dust}</g>"##,
                lines = (0..5)
                    .map(|i| {
                        let y = o.1 - 60.0 + i as f64 * 34.0;
                        let x = o.0 + 10.0 + (i % 2) as f64 * 20.0;
                        format!(
                            r##"<line x1="{x:.0}" y1="{y:.0}" x2="{x2:.0}" y2="{y:.0}"/>"##,
                            x2 = x + 70.0
                        )
                    })
                    .collect::<String>(),
                dust = (0..4)
                    .map(|i| {
                        let (x, y) =
                            frame.apply((470.0 + i as f64 * 34.0, 330.0 - (i % 2) as f64 * 12.0));
                        format!(
                            r##"<circle cx="{x:.0}" cy="{y:.0}" r="{r}"/>"##,
                            r = 10 + i * 4
                        )
                    })
                    .collect::<String>(),
            )?;
        }
        return Ok(());
    }
    limb(s, front[1], 26.0, ink, "#000")?;
    limb(s, front[1], 22.0, ink, ink.coat_dark)?;
    limb(s, hind[1], 30.0, ink, ink.coat_dark)?;
    let (fx, fy) = end(front[1]);
    let (hx, hy) = end(hind[1]);
    paw(s, fx - 6.0, fy + 4.0, 0.7, ink)?;
    paw(s, hx - 6.0, hy + 4.0, 0.7, ink)?;
    limb(
        s,
        &tail_path(d.mood, (474.0, 140.0)),
        16.0,
        ink,
        ink.coat_dark,
    )?;
    if d.mood == Mood::Calm {
        wag(s, ink, 520.0, 60.0)?;
    }
    write!(
        s,
        r##"<path d="M104,124 C124,96 190,92 222,100 C300,106 380,98 432,110 C474,120 490,150 480,182 C470,208 442,216 410,214 C330,218 250,220 190,216 C150,214 118,198 110,170 Z" fill="{c}" stroke="{rim}" stroke-width="3" filter="url(#softglow)"/>
<path d="M150,206 C200,214 300,216 400,206 C380,196 300,194 200,196 Z" fill="#fff" fill-opacity="0.06"/>
<path d="M120,120 C170,112 230,110 300,108 C360,106 410,108 440,116 C420,130 380,134 320,132 C240,130 170,132 120,140 Z" fill="{m}" fill-opacity="0.45"/>
<g fill="none" stroke="{rim}" stroke-width="2" stroke-opacity="0.5"><path d="M420,130 C450,150 456,180 440,206"/><path d="M160,130 C150,160 156,190 170,208"/><path d="M260,180 l12,18 M300,182 l12,18 M340,180 l12,18"/></g>"##,
        m = ink.mask,
    )?;
    match d.neck {
        Neck::Vest => {
            write!(
                s,
                r##"<path d="M196,102 C260,96 330,96 384,104 L390,210 C330,216 260,216 200,212 Z" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/>
<g fill="{GEAR}" stroke="{rim}" stroke-width="1.5"><rect x="214" y="160" width="40" height="40" rx="4"/><rect x="264" y="162" width="40" height="40" rx="4"/><rect x="314" y="160" width="40" height="40" rx="4"/></g>
<g stroke="#000" stroke-opacity="0.5" stroke-width="3"><line x1="200" y1="124" x2="388" y2="124"/><line x1="200" y1="140" x2="388" y2="140"/></g>"##
            )?;
            patch_box(s, d, ink, 256.0, 112.0, 68.0)?;
        }
        Neck::Harness => {
            write!(
                s,
                r##"<g fill="none" stroke="{GEAR}" stroke-width="18"><path d="M196,100 C190,150 194,190 204,216"/><path d="M360,100 C354,150 356,190 364,212"/><path d="M196,150 C250,140 310,140 360,148"/></g>
<g fill="none" stroke="{a}" stroke-width="1.5"><path d="M196,100 C190,150 194,190 204,216"/><path d="M360,100 C354,150 356,190 364,212"/></g><path d="M250,96 C256,70 300,70 306,96" fill="none" stroke="{GEAR}" stroke-width="10"/>"##,
                a = ink.acc2
            )?;
            patch_box(s, d, ink, 250.0, 132.0, 60.0)?;
        }
        _ => {}
    }
    s.push_str("</g>");
    Ok(())
}

/// The last point of a path (its last coordinate pair).
fn end(d: &str) -> (f64, f64) {
    let last = d.split_whitespace().last().unwrap_or("0,0");
    let (x, y) = last.split_once(',').unwrap_or(("0", "0"));
    (x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0))
}

/// Lying head-on: haunch behind, chest and forelegs in front, the head goes on top.
pub fn sphinx(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let (rim, c) = (ink.rim, ink.coat);
    write!(
        s,
        r##"<ellipse cx="960" cy="424" rx="230" ry="12" fill="#000" fill-opacity="0.5"/>"##
    )?;
    limb(
        s,
        &tail_path(d.mood, (1150.0, 400.0)),
        16.0,
        ink,
        ink.coat_dark,
    )?;
    if d.mood == Mood::Calm {
        wag(s, ink, 1190.0, 300.0)?;
    }
    write!(
        s,
        r##"<path d="M940,300 C990,230 1110,222 1160,290 C1190,330 1190,396 1168,424 L930,424 Z" fill="{c}" stroke="{rim}" stroke-width="3" filter="url(#softglow)"/>
<path d="M1000,280 C1060,262 1120,276 1150,310" fill="none" stroke="{rim}" stroke-width="2" stroke-opacity="0.5"/>
<path d="M812,310 C796,250 984,250 968,310 C982,350 992,390 990,420 L790,420 C788,390 798,350 812,310 Z" fill="{c}" stroke="{rim}" stroke-width="3"/>
<path d="M850,300 C870,340 880,380 890,416 C900,380 910,340 930,300 Z" fill="#fff" fill-opacity="0.08"/>"##
    )?;
    limb(s, "M826,300 L816,400", 40.0, ink, ink.coat_dark)?;
    limb(s, "M956,300 L966,400", 40.0, ink, ink.coat_dark)?;
    paw(s, 812.0, 410.0, 1.0, ink)?;
    paw(s, 970.0, 410.0, 1.0, ink)?;
    Ok(())
}

/// The ledge the dog peeks over, with the paws on it.
pub fn ledge(s: &mut String, d: &Dog, ink: &Ink, p: &Palette) -> Result<()> {
    let (acc, deep) = (p.accent, p.deep);
    let top = 384.0;
    write!(
        s,
        r##"<rect x="560" y="{top}" width="720" height="{h}" fill="{deep}"/><rect x="560" y="{top}" width="720" height="8" fill="{acc}" fill-opacity="0.75"/>
<g fill="#000" fill-opacity="0.35">{bolts}</g>"##,
        h = HEADER - top,
        bolts = (0..12)
            .map(|i| format!(
                r##"<circle cx="{}" cy="{}" r="3"/>"##,
                580 + i * 60,
                top + 24.0
            ))
            .collect::<String>(),
    )?;
    if d.mood == Mood::Panic {
        write!(
            s,
            r##"<defs><pattern id="tape" width="40" height="40" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="20" height="40" fill="#ffd400"/><rect x="20" width="20" height="40" fill="#111"/></pattern></defs><rect x="560" y="{y}" width="720" height="16" fill="url(#tape)"/>"##,
            y = top + 10.0
        )?;
    }
    let head = d.head();
    let (lx, _) = head.apply((140.0, 0.0));
    let (rx, _) = head.apply((260.0, 0.0));
    paw(s, lx - 10.0, top - 2.0, 1.0, ink)?;
    paw(s, rx + 10.0, top - 2.0, 1.0, ink)?;
    Ok(())
}
