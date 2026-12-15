//! Head-on Malinois. Frame: 400 wide, centre x=200, ear tips y≈8, eyes y≈201, chin y≈384.

use std::fmt::Write;

use anyhow::Result;

use super::{Dog, Eyewear, GEAR, Hat, IRIS, Ink, MOUTH, Neck, TEETH, TONGUE, sweat};
use crate::air::chart::mood::Mood;
use crate::air::chart::svg::{MONO_FONT, TITLE_FONT, esc};

const HEAD: &str = "M116,152 C128,120 156,104 176,110 C190,102 210,102 224,110 C244,104 272,120 284,152 C302,192 302,232 282,262 C264,288 248,306 240,336 C232,364 216,382 200,384 C184,382 168,364 160,336 C152,306 136,288 118,262 C98,232 98,192 116,152 Z";
const MIRROR: &str = "translate(400 0) scale(-1 1)";

/// Both sides: the left-side markup, then the same mirrored.
fn both(s: &mut String, left: &str) {
    s.push_str(left);
    let _ = write!(s, r##"<g transform="{MIRROR}">{left}</g>"##);
}

pub fn chest(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    write!(
        s,
        r##"<path d="M128,286 C104,340 72,390 44,436 L356,436 C328,390 296,340 272,286 Z" fill="{c}" stroke="{rim}" stroke-width="3" filter="url(#softglow)"/>
<path d="M150,300 C170,350 186,380 200,420 C214,380 230,350 250,300 C230,330 170,330 150,300 Z" fill="#fff" fill-opacity="0.07"/>
<g fill="none" stroke="{rim}" stroke-width="1.6" stroke-opacity="0.35"><path d="M120,330 C110,360 96,390 84,420"/><path d="M280,330 C290,360 304,390 316,420"/><path d="M170,360 l-6,18 M186,380 l-4,16 M214,380 l4,16 M230,360 l6,18"/></g>"##,
        c = ink.coat,
        rim = ink.rim,
    )?;
    neck(s, d, ink, true)
}

/// Neckwear; `chest` when the chest is drawn (bust), otherwise just a collar-like band.
fn neck(s: &mut String, d: &Dog, ink: &Ink, chest: bool) -> Result<()> {
    let (rim, acc, acc2) = (ink.rim, ink.acc, ink.acc2);
    let patch = esc(d.patch);
    match (d.neck, chest) {
        (Neck::Harness, true) => write!(
            s,
            r##"<path d="M66,402 C140,374 260,374 334,402 L346,436 L54,436 Z" fill="{GEAR}" stroke="{acc2}" stroke-width="2"/>
<path d="M120,300 L92,400 M280,300 L308,400" stroke="{GEAR}" stroke-width="16"/><path d="M120,300 L92,400 M280,300 L308,400" stroke="{acc2}" stroke-width="1.5" stroke-opacity="0.7"/>
<rect x="88" y="380" width="16" height="22" rx="3" fill="#888"/><rect x="296" y="380" width="16" height="22" rx="3" fill="#888"/>
<rect x="164" y="388" width="72" height="30" rx="4" fill="{acc2}"/><text x="200" y="410" font-family="{MONO_FONT}" font-weight="bold" font-size="18" fill="#000" text-anchor="middle">{patch}</text>"##
        )?,
        (Neck::Vest, true) => write!(
            s,
            r##"<path d="M78,372 C140,350 260,350 322,372 L340,436 L60,436 Z" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/>
<g fill="none" stroke="#000" stroke-opacity="0.6" stroke-width="3"><path d="M86,392 H314 M82,408 H318 M78,424 H322"/></g>
<g fill="{GEAR}" stroke="{rim}" stroke-width="1.5"><rect x="96" y="392" width="44" height="40" rx="4"/><rect x="260" y="392" width="44" height="40" rx="4"/></g>
<g stroke="{acc}" stroke-width="2"><line x1="100" y1="400" x2="136" y2="400"/><line x1="264" y1="400" x2="300" y2="400"/></g>
<rect x="166" y="376" width="68" height="28" rx="3" fill="{acc}"/><text x="200" y="397" font-family="{MONO_FONT}" font-weight="bold" font-size="17" fill="#000" text-anchor="middle">{patch}</text>
<rect x="176" y="410" width="48" height="10" fill="{acc2}" fill-opacity="0.8"/>"##
        )?,
        (Neck::Bandana, _) => write!(
            s,
            r##"<path d="M124,300 C160,318 240,318 276,300 L276,318 C250,340 230,380 200,410 C170,380 150,340 124,318 Z" fill="{acc2}" stroke="#000" stroke-width="2"/>
<g fill="#000" fill-opacity="0.35"><circle cx="170" cy="336" r="4"/><circle cx="200" cy="350" r="4"/><circle cx="230" cy="336" r="4"/><circle cx="185" cy="372" r="4"/><circle cx="215" cy="372" r="4"/><circle cx="200" cy="392" r="3"/></g>
<path d="M140,318 C170,330 230,330 260,318" fill="none" stroke="#fff" stroke-opacity="0.35" stroke-width="2"/>"##
        )?,
        (Neck::Scarf, _) => write!(
            s,
            r##"<path d="M118,292 C160,318 240,318 282,292 L288,326 C240,352 160,352 112,326 Z" fill="{acc}" stroke="#000" stroke-width="2"/>
<g stroke="#000" stroke-opacity="0.3" stroke-width="6"><line x1="140" y1="308" x2="132" y2="336"/><line x1="180" y1="316" x2="176" y2="344"/><line x1="220" y1="316" x2="224" y2="344"/><line x1="260" y1="308" x2="268" y2="336"/></g>
<path d="M240,330 C250,360 244,400 236,436 L272,436 C278,400 276,356 268,326 Z" fill="{acc}" stroke="#000" stroke-width="2"/>
<g stroke="{acc}" stroke-width="3"><line x1="242" y1="436" x2="240" y2="446"/><line x1="252" y1="436" x2="251" y2="446"/><line x1="262" y1="436" x2="262" y2="446"/></g>"##
        )?,
        _ => write!(
            s,
            r##"<path d="M126,296 C160,318 240,318 274,296 L278,316 C240,340 160,340 122,316 Z" fill="{GEAR}" stroke="{acc2}" stroke-width="2"/>
<g fill="#999"><circle cx="146" cy="318" r="3"/><circle cx="254" cy="318" r="3"/></g>
<circle cx="200" cy="350" r="15" fill="{acc2}" stroke="#000" stroke-width="2"/><rect x="196" y="330" width="8" height="8" fill="#aaa"/>
<text x="200" y="355" font-family="{MONO_FONT}" font-weight="bold" font-size="11" fill="#000" text-anchor="middle">{tag}</text>"##,
            tag = esc(&d.patch.chars().take(3).collect::<String>()),
        )?,
    }
    Ok(())
}

fn ear_angles(mood: Mood) -> (f64, f64) {
    match mood {
        Mood::Calm => (-10.0, -10.0),
        // One ear cocked.
        Mood::Alert => (6.0, -16.0),
        Mood::Panic => (-64.0, -64.0),
    }
}

fn ear(ink: &Ink, angle: f64) -> String {
    format!(
        r##"<g transform="rotate({angle} 146 131)"><path d="M114,156 C104,104 96,54 92,8 C128,40 158,80 178,112 Z" fill="{c}" stroke="{rim}" stroke-width="3"/><path d="M124,140 C114,100 107,64 104,38 C130,64 150,92 164,116 Z" fill="{mask}" stroke="{rim}" stroke-width="1.5" stroke-opacity="0.6"/><g stroke="{c0}" stroke-width="1.5" stroke-opacity="0.8" fill="none"><path d="M122,132 l-8,-16 M130,128 l-7,-18 M138,124 l-4,-14"/></g></g>"##,
        c = ink.coat,
        rim = ink.rim,
        mask = ink.mask,
        c0 = ink.coat_dark,
    )
}

fn tufts(ink: &Ink, k: f64) -> String {
    let pts = [
        (101.0, 220.0, 0.0),
        (101.0, 236.0, 1.0),
        (106.0, 244.0, 0.0),
        (108.0, 260.0, 1.1),
        (118.0, 264.0, 0.0),
        (122.0, 282.0, 1.0),
        (134.0, 282.0, 0.0),
        (140.0, 300.0, 0.7),
        (150.0, 302.0, 0.0),
    ];
    let mut d = String::new();
    for (i, (x, y, out)) in pts.into_iter().enumerate() {
        let x = x - out * 15.0 * k;
        let _ = write!(d, "{}{x:.1},{y:.1} ", if i == 0 { "M" } else { "L" });
    }
    format!(
        r##"<path d="{d}L146,262 L112,226 Z" fill="{c}"/><path d="{d}" fill="none" stroke="{rim}" stroke-width="2.5" stroke-linejoin="round"/>"##,
        c = ink.coat,
        rim = ink.rim,
    )
}

pub fn head(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let (rim, mask) = (ink.rim, ink.mask);
    let panic = d.mood == Mood::Panic;
    if d.pose != super::Pose::Bust {
        neck(s, d, ink, false)?;
    }
    if panic {
        // Shaking: a ghost outline.
        write!(
            s,
            r##"<path d="{HEAD}" transform="translate(-9 2)" fill="none" stroke="{rim}" stroke-opacity="0.3" stroke-width="2"/><path d="{HEAD}" transform="translate(9 -2)" fill="none" stroke="{rim}" stroke-opacity="0.3" stroke-width="2"/>"##
        )?;
    }
    let (la, ra) = ear_angles(d.mood);
    let hat_under_ears = matches!(d.hat, Hat::Helmet | Hat::Beanie);
    if !hat_under_ears {
        s.push_str(&ear(ink, la));
        write!(s, r##"<g transform="{MIRROR}">{}</g>"##, ear(ink, ra))?;
    }
    both(s, &tufts(ink, if panic { 1.9 } else { 1.0 }));
    write!(
        s,
        r##"<defs><clipPath id="dhead"><path d="{HEAD}"/></clipPath></defs>
<path d="{HEAD}" fill="{c}" stroke="{rim}" stroke-width="3" filter="url(#softglow)"/>
<g clip-path="url(#dhead)"><rect x="90" y="100" width="220" height="290" fill="url(#dshade)"/>
<ellipse cx="200" cy="150" rx="60" ry="34" fill="#fff" fill-opacity="0.06"/></g>
<path d="M200,112 L186,176 L200,190 L214,176 Z" fill="{mask}" fill-opacity="0.5"/>
<g fill="none" stroke="{rim}" stroke-width="1.4" stroke-opacity="0.3"><path d="M170,124 C174,140 176,156 176,170"/><path d="M230,124 C226,140 224,156 224,170"/><path d="M120,236 C130,250 140,262 150,272"/><path d="M280,236 C270,250 260,262 250,272"/><path d="M134,214 l-10,8 M138,224 l-10,8 M266,214 l10,8 M262,224 l10,8"/></g>"##,
        c = ink.coat,
    )?;
    if panic {
        write!(
            s,
            r##"<path d="M172,110 L176,88 L186,104 L194,82 L202,102 L210,84 L216,104 L226,90 L228,110 Z" fill="{c}" stroke="{rim}" stroke-width="2.5" stroke-linejoin="round"/>"##,
            c = ink.coat,
        )?;
    }
    hat_back(s, d, ink)?;
    if hat_under_ears {
        s.push_str(&ear(ink, la));
        write!(s, r##"<g transform="{MIRROR}">{}</g>"##, ear(ink, ra))?;
    }
    // Black mask, nose, whisker dots.
    write!(
        s,
        r##"<path d="M146,226 C168,212 232,212 254,226 C256,282 244,330 238,346 C230,370 214,384 200,384 C186,384 170,370 162,346 C156,330 144,282 146,226 Z" fill="{mask}" fill-opacity="0.92"/>
<path d="M160,240 C176,232 224,232 240,240" fill="none" stroke="#fff" stroke-opacity="0.08" stroke-width="6"/>
<g fill="{rim}" fill-opacity="0.55"><circle cx="174" cy="300" r="2.2"/><circle cx="166" cy="312" r="2.2"/><circle cx="178" cy="316" r="2.2"/><circle cx="226" cy="300" r="2.2"/><circle cx="234" cy="312" r="2.2"/><circle cx="222" cy="316" r="2.2"/></g>"##
    )?;
    brows(s, d, ink)?;
    if d.eyewear != Eyewear::GasMask {
        mouth(s, d.mood, ink)?;
        write!(
            s,
            r##"<path d="M176,324 C182,312 218,312 224,324 C226,340 212,352 200,354 C188,352 174,340 176,324 Z" fill="#050505" stroke="{rim}" stroke-width="1.5"/><ellipse cx="191" cy="324" rx="7" ry="3.5" fill="#fff" fill-opacity="0.45"/><path d="M194,340 Q200,346 206,340" fill="none" stroke="#333" stroke-width="2"/>"##
        )?;
    }
    eyewear(s, d, ink)?;
    hat_front(s, d, ink)?;
    match d.mood {
        Mood::Calm => s.push_str(
            r##"<g fill="#ff6f91" fill-opacity="0.32"><ellipse cx="124" cy="270" rx="18" ry="10"/><ellipse cx="276" cy="270" rx="18" ry="10"/></g>"##,
        ),
        Mood::Alert => {}
        Mood::Panic => {
            sweat(s, 304.0, 160.0, 1.1)?;
            sweat(s, 92.0, 196.0, 0.9)?;
            sweat(s, 318.0, 222.0, 0.7)?;
            write!(
                s,
                r##"<g fill="none" stroke="{rim}" stroke-width="3" stroke-linecap="round"><path d="M64,180 q-14,16 0,32 M48,170 q-18,26 0,52"/><path d="M336,180 q14,16 0,32 M352,170 q18,26 0,52"/></g>"##
            )?;
        }
    }
    Ok(())
}

fn brows(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let left = match d.mood {
        Mood::Calm => "M126,160 Q146,146 170,156",
        Mood::Alert => "M124,146 L172,164",
        Mood::Panic => "M126,166 L170,140",
    };
    let w = if d.mood == Mood::Calm { 6 } else { 8 };
    let markup = format!(
        r##"<path d="{left}" fill="none" stroke="{m}" stroke-width="{w}" stroke-linecap="round"/><path d="{left}" fill="none" stroke="{c}" stroke-width="2" stroke-linecap="round" stroke-opacity="0.8"/>"##,
        m = ink.mask,
        c = ink.rim,
    );
    both(s, &markup);
    Ok(())
}

fn mouth(s: &mut String, mood: Mood, ink: &Ink) -> Result<()> {
    let rim = ink.rim;
    match mood {
        Mood::Calm => write!(
            s,
            r##"<path d="M164,348 C180,362 220,362 236,348 C232,372 216,386 200,386 C184,386 168,372 164,348 Z" fill="{MOUTH}" stroke="{rim}" stroke-width="2"/>
<path d="M184,364 C182,404 218,404 216,364 Z" fill="{TONGUE}" stroke="#000" stroke-width="1.5"/><path d="M200,368 L200,392" stroke="#c0466a" stroke-width="2"/>
<path d="M156,342 C162,352 168,354 174,352 M244,342 C238,352 232,354 226,352" fill="none" stroke="{rim}" stroke-width="2.5" stroke-linecap="round"/>"##
        )?,
        Mood::Alert => write!(
            s,
            r##"<path d="M200,354 L200,364 M178,374 C188,364 212,364 222,374" fill="none" stroke="{rim}" stroke-width="2.5" stroke-linecap="round"/>"##
        )?,
        Mood::Panic => write!(
            s,
            r##"<path d="M150,330 C144,384 166,428 200,430 C234,428 256,384 250,330 Z" fill="{mask}" stroke="{rim}" stroke-width="2.5"/>
<path d="M170,352 C172,340 228,340 230,352 C236,392 222,418 200,420 C178,418 164,392 170,352 Z" fill="{MOUTH}"/>
<path d="M172,350 L178,364 L184,348 L190,362 L196,348 L204,348 L210,362 L216,348 L222,364 L228,350 Z" fill="{TEETH}"/>
<path d="M178,414 L184,402 L190,416 Z M210,416 L216,402 L222,414 Z" fill="{TEETH}"/>
<ellipse cx="200" cy="408" rx="16" ry="8" fill="{TONGUE}"/>"##,
            mask = ink.mask,
        )?,
    }
    Ok(())
}

/// A visible eye at (x, y) following the mood.
pub fn eye(s: &mut String, x: f64, y: f64, mood: Mood, ink: &Ink, k: f64) -> Result<()> {
    write!(
        s,
        r##"<g transform="translate({x:.1} {y:.1}) scale({k:.2})"><ellipse cx="0" cy="0" rx="28" ry="20" fill="{m}" fill-opacity="0.75"/>"##,
        m = ink.mask,
    )?;
    match mood {
        Mood::Calm => s.push_str(
            r##"<path d="M-16,5 Q0,-14 16,5" fill="none" stroke="#050505" stroke-width="6" stroke-linecap="round"/><path d="M-12,4 Q0,-8 12,4" fill="none" stroke="#fff" stroke-opacity="0.25" stroke-width="2"/>"##,
        ),
        Mood::Alert => write!(
            s,
            r##"<ellipse cx="0" cy="2" rx="16" ry="10" fill="#f6f1e6"/><circle cx="-4" cy="2" r="8.5" fill="{IRIS}"/><circle cx="-4" cy="2" r="4.5" fill="#000"/><circle cx="-7" cy="-1" r="2" fill="#fff"/><path d="M-18,-6 L18,0" stroke="#050505" stroke-width="5" stroke-linecap="round"/>"##
        )?,
        Mood::Panic => s.push_str(
            r##"<circle cx="0" cy="0" r="19" fill="#fdfdf6" stroke="#050505" stroke-width="2.5"/><circle cx="1" cy="1" r="4" fill="#000"/><circle cx="-1" cy="-1" r="1.4" fill="#fff"/><path d="M-14,8 l5,-3 M14,9 l-5,-4" stroke="#e0425f" stroke-width="1.2"/>"##,
        ),
    }
    s.push_str("</g>");
    Ok(())
}

fn goggle_pair(s: &mut String, ink: &Ink, cracked: bool) -> Result<()> {
    let rim = ink.rim;
    write!(
        s,
        r##"<rect x="96" y="188" width="208" height="24" fill="{GEAR}"/><line x1="96" y1="188" x2="304" y2="188" stroke="{rim}" stroke-width="1.5" stroke-opacity="0.6"/>
<rect x="176" y="186" width="48" height="30" rx="6" fill="#151515" stroke="{rim}" stroke-width="2"/>
<circle cx="150" cy="201" r="39" fill="url(#dgear)" stroke="{rim}" stroke-width="3"/><circle cx="250" cy="201" r="39" fill="url(#dgear)" stroke="{rim}" stroke-width="3"/>
<g stroke="#000" stroke-width="2" stroke-opacity="0.6"><circle cx="150" cy="201" r="33" fill="none"/><circle cx="250" cy="201" r="33" fill="none"/></g>
<circle cx="150" cy="201" r="26" fill="url(#dlens)" filter="url(#glow)"/><circle cx="250" cy="201" r="26" fill="url(#dlens2)" filter="url(#glow)"/>
<path d="M134,190 A18,18 0 0 1 152,180 M234,190 A18,18 0 0 1 252,180" fill="none" stroke="#fff" stroke-width="3" stroke-opacity="0.8"/>
<g fill="#777"><circle cx="118" cy="174" r="2.5"/><circle cx="182" cy="174" r="2.5"/><circle cx="218" cy="174" r="2.5"/><circle cx="282" cy="174" r="2.5"/></g>"##
    )?;
    if cracked {
        s.push_str(r##"<path d="M236,186 L248,200 L240,208 L256,214 L250,226 M248,200 L262,196 L268,186" fill="none" stroke="#fff" stroke-width="2.2"/>"##);
    }
    Ok(())
}

fn ir_light(s: &mut String, ink: &Ink, x: f64, y: f64) -> Result<()> {
    write!(
        s,
        r##"<rect x="{x0}" y="{y0}" width="28" height="22" rx="3" fill="#101010" stroke="{rim}" stroke-width="1.5"/><circle cx="{x}" cy="{y}" r="5" fill="#ff2a2a" filter="url(#glow)"/>"##,
        x0 = x - 14.0,
        y0 = y - 11.0,
        rim = ink.rim,
    )?;
    Ok(())
}

fn eyewear(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let (rim, lens) = (ink.rim, ink.lens);
    let panic = d.mood == Mood::Panic;
    match d.eyewear {
        Eyewear::Binocular => {
            goggle_pair(s, ink, panic)?;
            ir_light(s, ink, 200.0, 162.0)?;
        }
        Eyewear::Quad => {
            write!(
                s,
                r##"<rect x="96" y="190" width="208" height="22" fill="{GEAR}"/>
<rect x="132" y="150" width="136" height="20" rx="6" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/><rect x="190" y="120" width="20" height="34" fill="{GEAR}" stroke="{rim}" stroke-width="1.5"/>
<g stroke="{rim}" stroke-width="2.5" fill="url(#dgear)"><ellipse cx="120" cy="208" rx="20" ry="26"/><ellipse cx="280" cy="208" rx="20" ry="26"/><circle cx="172" cy="198" r="28"/><circle cx="228" cy="198" r="28"/></g>
<g filter="url(#glow)"><ellipse cx="120" cy="208" rx="11" ry="16" fill="url(#dlens2)"/><ellipse cx="280" cy="208" rx="11" ry="16" fill="url(#dlens2)"/><circle cx="172" cy="198" r="18" fill="url(#dlens)"/><circle cx="228" cy="198" r="18" fill="url(#dlens)"/></g>
<path d="M160,190 A12,12 0 0 1 172,182 M216,190 A12,12 0 0 1 228,182" fill="none" stroke="#fff" stroke-width="2.5" stroke-opacity="0.8"/>"##
            )?;
            if panic {
                s.push_str(r##"<path d="M218,186 L230,198 L222,206 L236,212" fill="none" stroke="#fff" stroke-width="2"/>"##);
            }
        }
        Eyewear::Mono => {
            eye(s, 150.0, 205.0, d.mood, ink, 1.0)?;
            write!(
                s,
                r##"<path d="M96,196 L214,196 L214,214 L96,214 Z" fill="{GEAR}"/>
<rect x="240" y="138" width="24" height="34" fill="{GEAR}" stroke="{rim}" stroke-width="1.5"/>
<circle cx="252" cy="201" r="40" fill="url(#dgear)" stroke="{rim}" stroke-width="3"/><circle cx="252" cy="201" r="31" fill="#0d0d0d" stroke="{rim}" stroke-width="1.5" stroke-opacity="0.6"/>
<circle cx="252" cy="201" r="22" fill="url(#dlens)" filter="url(#glow)"/><circle cx="252" cy="201" r="9" fill="none" stroke="#fff" stroke-opacity="0.5" stroke-width="1.5"/>
<path d="M238,190 A15,15 0 0 1 252,182" fill="none" stroke="#fff" stroke-width="3" stroke-opacity="0.8"/>"##
            )?;
        }
        Eyewear::Visor => {
            let hud = match d.mood {
                Mood::Calm => "AIR OK ✓",
                Mood::Alert => "SCAN ▸▸▸",
                Mood::Panic => "!! CO₂ !!",
            };
            write!(
                s,
                r##"<path d="M92,180 C140,164 260,164 308,180 L302,230 C260,240 140,240 98,230 Z" fill="#06080a" stroke="{rim}" stroke-width="3"/>
<path d="M100,184 C140,170 260,170 300,184 L296,224 C260,232 140,232 104,224 Z" fill="{lens}" fill-opacity="0.45" filter="url(#glow)"/>
<path d="M112,190 C150,180 250,180 288,190" fill="none" stroke="#fff" stroke-opacity="0.5" stroke-width="3"/>
<g stroke="#000" stroke-opacity="0.35"><line x1="104" y1="204" x2="296" y2="204"/><line x1="104" y1="212" x2="296" y2="212"/><line x1="104" y1="220" x2="296" y2="220"/></g>
<text x="200" y="215" font-family="{MONO_FONT}" font-weight="bold" font-size="20" fill="#000" fill-opacity="0.85" text-anchor="middle">{hud}</text>"##
            )?;
        }
        Eyewear::Up => {
            eye(s, 150.0, 205.0, d.mood, ink, 1.0)?;
            eye(s, 250.0, 205.0, d.mood, ink, 1.0)?;
            write!(
                s,
                r##"<path d="M108,140 C150,124 250,124 292,140 L292,152 C250,138 150,138 108,152 Z" fill="{GEAR}"/>
<g stroke="{rim}" stroke-width="2.5" fill="url(#dgear)"><circle cx="164" cy="126" r="24"/><circle cx="236" cy="126" r="24"/></g><rect x="184" y="116" width="32" height="18" rx="4" fill="#151515" stroke="{rim}" stroke-width="1.5"/>
<g fill="{lens}" fill-opacity="0.3"><circle cx="164" cy="126" r="15"/><circle cx="236" cy="126" r="15"/></g>
<path d="M152,118 A12,12 0 0 1 164,112 M224,118 A12,12 0 0 1 236,112" fill="none" stroke="#fff" stroke-width="2" stroke-opacity="0.6"/>"##
            )?;
        }
        Eyewear::GasMask => {
            eye(s, 150.0, 203.0, d.mood, ink, 0.9)?;
            eye(s, 250.0, 203.0, d.mood, ink, 0.9)?;
            write!(
                s,
                r##"<path d="M136,238 C150,222 250,222 264,238 L254,330 C244,378 156,378 146,330 Z" fill="url(#dgear)" stroke="{rim}" stroke-width="2.5"/>
<path d="M136,250 L92,236 M264,250 L308,236 M120,198 L96,190 M280,198 L304,190" stroke="{GEAR}" stroke-width="10"/>
<g fill="{lens}" fill-opacity="0.14" stroke="#1d1d1d" stroke-width="9"><circle cx="150" cy="203" r="32"/><circle cx="250" cy="203" r="32"/></g>
<g fill="none" stroke="{rim}" stroke-width="2"><circle cx="150" cy="203" r="37"/><circle cx="250" cy="203" r="37"/></g>
<path d="M136,190 A16,16 0 0 1 150,180 M236,190 A16,16 0 0 1 250,180" fill="none" stroke="#fff" stroke-width="3" stroke-opacity="0.7"/>
<circle cx="200" cy="340" r="38" fill="#2a2c2e" stroke="{rim}" stroke-width="2.5"/><circle cx="200" cy="340" r="26" fill="#111"/>
<g stroke="#555" stroke-width="3"><line x1="180" y1="328" x2="220" y2="328"/><line x1="176" y1="340" x2="224" y2="340"/><line x1="180" y1="352" x2="220" y2="352"/></g>
<g fill="#444" stroke="{rim}" stroke-width="1.5"><ellipse cx="140" cy="300" rx="14" ry="20"/><ellipse cx="260" cy="300" rx="14" ry="20"/></g>"##
            )?;
        }
    }
    let _ = lens;
    Ok(())
}

fn hat_back(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let (rim, acc, acc2) = (ink.rim, ink.acc, ink.acc2);
    match d.hat {
        Hat::Helmet => write!(
            s,
            r##"<path d="M96,166 C92,58 308,58 304,166 C270,146 130,146 96,166 Z" fill="url(#dgear)" stroke="{rim}" stroke-width="3"/>
<path d="M112,150 C110,82 290,82 288,150" fill="none" stroke="#000" stroke-opacity="0.4" stroke-width="4" stroke-dasharray="10 8"/>
<rect x="88" y="132" width="16" height="34" rx="3" fill="{GEAR}" stroke="{rim}" stroke-width="1.5"/><rect x="296" y="132" width="16" height="34" rx="3" fill="{GEAR}" stroke="{rim}" stroke-width="1.5"/>
<rect x="182" y="80" width="36" height="26" rx="4" fill="{GEAR}" stroke="{acc}" stroke-width="2"/><circle cx="200" cy="93" r="4" fill="{acc}" filter="url(#glow)"/>
<rect x="120" y="94" width="34" height="16" rx="2" fill="{acc2}" fill-opacity="0.7" transform="rotate(-14 137 102)"/>"##
        )?,
        Hat::Beanie => write!(
            s,
            r##"<path d="M102,164 C96,54 304,54 298,164 Z" fill="{acc2}" stroke="#000" stroke-width="2.5"/>
<g stroke="#000" stroke-opacity="0.25" stroke-width="5"><path d="M110,120 C150,104 250,104 290,120"/><path d="M106,96 C150,78 250,78 294,96"/></g>
<path d="M98,140 C150,126 250,126 302,140 L302,170 C250,156 150,156 98,170 Z" fill="{acc}" stroke="#000" stroke-width="2.5"/>
<g stroke="#000" stroke-opacity="0.35" stroke-width="2">{ribs}</g>
<g fill="{acc}" stroke="#000" stroke-width="2"><circle cx="200" cy="52" r="20"/></g><g fill="#fff" fill-opacity="0.35"><circle cx="193" cy="45" r="5"/><circle cx="206" cy="56" r="4"/></g>
<rect x="244" y="138" width="34" height="18" rx="2" fill="#000" fill-opacity="0.75"/><text x="261" y="152" font-family="{MONO_FONT}" font-weight="bold" font-size="11" fill="{acc}" text-anchor="middle">K-9</text>"##,
            ribs = (0..21)
                .map(|i| {
                    let x = 104 + i * 9;
                    format!(r##"<line x1="{x}" y1="138" x2="{x}" y2="166"/>"##)
                })
                .collect::<String>(),
        )?,
        _ => {}
    }
    Ok(())
}

fn hat_front(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let (rim, acc, acc2) = (ink.rim, ink.acc, ink.acc2);
    match d.hat {
        Hat::Headset => write!(
            s,
            r##"<path d="M102,150 C96,22 304,22 298,150" fill="none" stroke="{GEAR}" stroke-width="14"/><path d="M102,150 C96,22 304,22 298,150" fill="none" stroke="{rim}" stroke-width="2" stroke-opacity="0.7"/>
<g fill="url(#dgear)" stroke="{rim}" stroke-width="2.5"><rect x="78" y="120" width="40" height="68" rx="14"/><rect x="282" y="120" width="40" height="68" rx="14"/></g>
<g fill="{acc}"><rect x="86" y="134" width="6" height="40" rx="3"/><rect x="308" y="134" width="6" height="40" rx="3"/></g>
<path d="M304,186 C306,260 280,320 240,348" fill="none" stroke="{GEAR}" stroke-width="7"/><path d="M304,186 C306,260 280,320 240,348" fill="none" stroke="{rim}" stroke-width="1.5" stroke-opacity="0.6"/>
<rect x="222" y="340" width="24" height="16" rx="7" fill="#222" stroke="{rim}" stroke-width="1.5"/><circle cx="96" cy="128" r="3" fill="{acc2}" filter="url(#glow)"/>"##
        )?,
        Hat::Headband => write!(
            s,
            r##"<path d="M110,134 C160,116 240,116 290,134 L292,156 C240,138 160,138 108,156 Z" fill="{acc2}" stroke="#000" stroke-width="2"/>
<text x="200" y="146" font-family="{TITLE_FONT}" font-size="15" fill="#000" text-anchor="middle">{t}</text>
<path d="M292,140 C322,140 340,160 352,186 L338,190 C330,170 314,156 292,152 Z M292,146 C320,156 330,180 334,206 L320,206 C318,184 308,166 290,156 Z" fill="{acc2}" stroke="#000" stroke-width="2"/>"##,
            t = match d.mood {
                Mood::Calm => "ДЫШИ",
                Mood::Alert => "ДОЗОР",
                Mood::Panic => "SOS",
            },
        )?,
        _ => {}
    }
    let _ = acc;
    Ok(())
}
