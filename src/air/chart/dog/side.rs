//! Malinois in profile, facing left. Frame: nose tip x≈34 y≈210, eye (224,164),
//! ear tip (318,14), neck down to y=400 between x 248 and 446.

use std::fmt::Write;

use anyhow::Result;

use super::{Dog, Eyewear, GEAR, Hat, IRIS, Ink, MOUTH, Neck, Pose, TEETH, TONGUE, sweat};
use crate::air::chart::mood::Mood;
use crate::air::chart::svg::{MONO_FONT, TITLE_FONT, esc};

const OUTLINE: &str = "M248,400 C244,340 224,300 190,282 C160,268 130,262 110,256 C94,251 80,246 70,241 C58,236 48,232 44,228 C35,223 32,212 40,205 C46,190 70,185 96,183 L190,164 C214,158 232,140 252,133 C270,126 284,118 294,108 C320,100 350,110 374,132 C392,152 412,192 426,252 L446,400";
const JAW: &str = "M182,236 C140,240 96,242 58,236 C52,235 47,232 44,228 C48,233 58,238 70,242 C82,247 96,252 110,256 C130,262 160,268 190,282 Z";
/// Hinge of the jaw.
const HX: f64 = 184.0;
const HY: f64 = 236.0;

fn ear_angle(mood: Mood) -> f64 {
    match mood {
        Mood::Calm => 10.0,
        Mood::Alert => -6.0,
        Mood::Panic => 62.0,
    }
}

fn jaw_angle(mood: Mood) -> f64 {
    match mood {
        Mood::Calm => 13.0,
        Mood::Alert => 0.0,
        Mood::Panic => 27.0,
    }
}

pub fn head(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let (rim, mask, c) = (ink.rim, ink.mask, ink.coat);
    let panic = d.mood == Mood::Panic;
    let ea = ear_angle(d.mood);
    if d.eyewear == Eyewear::Binocular && d.mood == Mood::Alert {
        // Searchlight from the tubes.
        write!(
            s,
            r##"<polygon points="120,124 -160,50 -160,310 116,190" fill="{l}" fill-opacity="0.08"/>"##,
            l = ink.lens
        )?;
    }
    // Far ear.
    write!(
        s,
        r##"<g transform="rotate({ea} 285 105)"><path d="M258,116 C258,80 260,50 262,22 C284,46 304,72 320,100 Z" fill="{mask}" stroke="{rim}" stroke-width="2" stroke-opacity="0.6"/></g>"##
    )?;
    if panic {
        write!(
            s,
            r##"<path d="M374,132 L396,140 L388,158 L412,170 L402,186 L426,204 L414,220 L436,244 L426,252 Z" fill="{c}" stroke="{rim}" stroke-width="2.5" stroke-linejoin="round"/>
<path d="{OUTLINE}" transform="translate(-8 3)" fill="none" stroke="{rim}" stroke-opacity="0.3" stroke-width="2"/>"##
        )?;
    }
    write!(
        s,
        r##"<defs><clipPath id="dside"><path d="{OUTLINE} Z"/></clipPath></defs>
<path d="{OUTLINE} Z" fill="{c}" filter="url(#softglow)"/>
<g clip-path="url(#dside)"><rect x="30" y="100" width="420" height="300" fill="url(#dshade)"/><ellipse cx="300" cy="170" rx="80" ry="40" fill="#fff" fill-opacity="0.06"/></g>
<path d="{OUTLINE}" fill="none" stroke="{rim}" stroke-width="3" stroke-linejoin="round"/>
<g fill="none" stroke="{rim}" stroke-width="1.5" stroke-opacity="0.4"><path d="M300,250 C320,290 330,330 332,380"/><path d="M350,230 C370,280 380,330 384,390"/><path d="M262,300 C280,330 290,360 292,396"/><path d="M250,190 C270,200 290,214 300,236"/><path d="M330,170 l14,18 M346,166 l14,20"/></g>"##
    )?;
    mouth(s, d.mood, ink, d.eyewear == Eyewear::GasMask)?;
    // Muzzle mask and nose.
    write!(
        s,
        r##"<path d="M40,205 C46,190 70,185 96,183 L196,163 C206,186 206,222 196,240 C170,244 120,242 70,240 C58,236 48,232 44,228 C35,223 32,212 40,205 Z" fill="{mask}" fill-opacity="0.88"/>
<path d="M70,192 C110,186 160,176 192,170" fill="none" stroke="#fff" stroke-opacity="0.1" stroke-width="5"/>
<ellipse cx="48" cy="209" rx="15" ry="12" fill="#050505" stroke="{rim}" stroke-width="1.5"/><ellipse cx="44" cy="204" rx="6" ry="3" fill="#fff" fill-opacity="0.45"/>
<g fill="{rim}" fill-opacity="0.6"><circle cx="92" cy="214" r="2"/><circle cx="104" cy="220" r="2"/><circle cx="100" cy="206" r="2"/><circle cx="114" cy="212" r="2"/></g>"##
    )?;
    neck(s, d, ink)?;
    hat_back(s, d, ink)?;
    // Near ear over any hat.
    write!(
        s,
        r##"<g transform="rotate({ea} 330 118)"><path d="M290,118 C298,82 306,46 318,14 C340,48 360,92 374,132 C350,118 320,112 290,118 Z" fill="{c}" stroke="{rim}" stroke-width="3"/><path d="M302,110 C308,82 312,58 318,40 C332,66 344,92 352,116 Z" fill="{mask}" stroke="{rim}" stroke-width="1.5" stroke-opacity="0.6"/><g stroke="{c0}" stroke-width="1.5" fill="none"><path d="M314,104 l-2,-18 M326,106 l0,-20 M338,110 l2,-18"/></g></g>"##,
        c0 = ink.coat_dark,
    )?;
    brow(s, d.mood, ink)?;
    eyewear(s, d, ink)?;
    hat_front(s, d, ink)?;
    match d.mood {
        Mood::Calm => s.push_str(
            r##"<ellipse cx="180" cy="210" rx="20" ry="10" fill="#ff6f91" fill-opacity="0.3"/>"##,
        ),
        Mood::Alert => {}
        Mood::Panic => {
            sweat(s, 270.0, 90.0, 1.1)?;
            sweat(s, 236.0, 60.0, 0.8)?;
            write!(
                s,
                r##"<g fill="none" stroke="{rim}" stroke-width="3" stroke-linecap="round"><path d="M440,140 q16,14 4,34 M460,124 q22,24 6,56"/></g>"##
            )?;
        }
    }
    Ok(())
}

fn mouth(s: &mut String, mood: Mood, ink: &Ink, masked: bool) -> Result<()> {
    let (rim, mask, c) = (ink.rim, ink.mask, ink.coat);
    let a = if masked { 0.0 } else { jaw_angle(mood) };
    if a == 0.0 {
        write!(
            s,
            r##"<path d="M58,236 C96,242 140,238 178,228" fill="none" stroke="{rim}" stroke-width="2" stroke-opacity="0.8"/>"##
        )?;
        return Ok(());
    }
    // Cavity between the upper lip and the dropped jaw.
    let (sin, cos) = (-a).to_radians().sin_cos();
    let rot = |x: f64, y: f64| {
        let (dx, dy) = (x - HX, y - HY);
        (HX + dx * cos - dy * sin, HY + dx * sin + dy * cos)
    };
    let (t1x, t1y) = rot(50.0, 236.0);
    let (t2x, t2y) = rot(110.0, 256.0);
    write!(
        s,
        r##"<path d="M{HX},{HY} L56,232 C48,234 44,240 {t1x:.1},{t1y:.1} L{t2x:.1},{t2y:.1} Z" fill="{MOUTH}" stroke="{rim}" stroke-width="1.5"/>"##
    )?;
    if mood == Mood::Panic {
        // Upper teeth along the lip.
        let mut teeth = String::new();
        for i in 0..7 {
            let x = 64.0 + i as f64 * 15.0;
            let y = 236.0 - i as f64 * 0.6;
            let _ = write!(teeth, "M{x:.0},{y:.1} l6,12 l6,-12 ");
        }
        write!(s, r##"<path d="{teeth}Z" fill="{TEETH}"/>"##)?;
    } else {
        write!(s, r##"<path d="M62,236 l5,13 l5,-13 Z" fill="{TEETH}"/>"##)?;
    }
    write!(
        s,
        r##"<g transform="rotate({na} {HX} {HY})"><path d="{JAW}" fill="{c}" stroke="{rim}" stroke-width="2.5"/><path d="M182,240 C140,244 96,246 58,240 C52,239 47,236 44,232 C60,244 90,252 120,256 C140,254 160,250 180,246 Z" fill="{mask}" fill-opacity="0.85"/>"##,
        na = -a,
    )?;
    if mood == Mood::Calm {
        write!(
            s,
            r##"<path d="M164,236 C124,240 86,244 64,252 C50,268 62,290 82,284 C98,270 130,254 168,246 Z" fill="{TONGUE}" stroke="#000" stroke-width="1.5"/><path d="M150,242 C120,250 96,262 78,276" fill="none" stroke="#c0466a" stroke-width="2"/>"##
        )?;
    } else {
        let mut teeth = String::new();
        for i in 0..5 {
            let x = 70.0 + i as f64 * 18.0;
            let _ = write!(teeth, "M{x:.0},240 l6,-11 l6,11 ");
        }
        write!(
            s,
            r##"<path d="{teeth}Z" fill="{TEETH}"/><ellipse cx="120" cy="246" rx="34" ry="6" fill="{TONGUE}"/>"##
        )?;
    }
    s.push_str("</g>");
    Ok(())
}

fn brow(s: &mut String, mood: Mood, ink: &Ink) -> Result<()> {
    let d = match mood {
        Mood::Calm => "M200,140 Q222,128 246,138",
        Mood::Alert => "M198,128 L246,144",
        Mood::Panic => "M200,146 L244,122",
    };
    write!(
        s,
        r##"<path d="{d}" fill="none" stroke="{m}" stroke-width="8" stroke-linecap="round"/><path d="{d}" fill="none" stroke="{r}" stroke-width="2" stroke-linecap="round" stroke-opacity="0.8"/>"##,
        m = ink.mask,
        r = ink.rim,
    )?;
    Ok(())
}

fn side_eye(s: &mut String, mood: Mood, ink: &Ink) -> Result<()> {
    write!(
        s,
        r##"<ellipse cx="224" cy="166" rx="26" ry="18" fill="{m}" fill-opacity="0.8"/>"##,
        m = ink.mask
    )?;
    match mood {
        Mood::Calm => s.push_str(
            r##"<path d="M208,170 Q222,152 238,168" fill="none" stroke="#050505" stroke-width="6" stroke-linecap="round"/>"##,
        ),
        Mood::Alert => write!(
            s,
            r##"<path d="M206,166 Q222,154 240,164 Q224,176 206,166 Z" fill="#f6f1e6"/><circle cx="214" cy="165" r="6.5" fill="{IRIS}"/><circle cx="213" cy="165" r="3.4" fill="#000"/><path d="M204,160 L242,160" stroke="#050505" stroke-width="4" stroke-linecap="round"/>"##
        )?,
        Mood::Panic => s.push_str(
            r##"<circle cx="222" cy="164" r="16" fill="#fdfdf6" stroke="#050505" stroke-width="2.5"/><circle cx="214" cy="164" r="3.5" fill="#000"/>"##,
        ),
    }
    Ok(())
}

fn tubes(s: &mut String, ink: &Ink, dx: f64, dy: f64, dim: bool) -> Result<()> {
    let rim = ink.rim;
    let op = if dim { 0.55 } else { 1.0 };
    write!(
        s,
        r##"<g transform="translate({dx} {dy}) rotate(-8 190 158)" opacity="{op}"><rect x="120" y="122" width="84" height="30" rx="6" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/><rect x="112" y="156" width="92" height="30" rx="6" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/><rect x="150" y="122" width="6" height="64" fill="#0a0a0a"/><g stroke="#000" stroke-opacity="0.5" stroke-width="2"><line x1="132" y1="124" x2="132" y2="150"/><line x1="124" y1="158" x2="124" y2="184"/></g><ellipse cx="120" cy="137" rx="7" ry="14" fill="url(#dlens)" filter="url(#glow)"/><ellipse cx="112" cy="171" rx="7" ry="14" fill="url(#dlens)" filter="url(#glow)"/></g>"##
    )?;
    Ok(())
}

fn strap(s: &mut String, ink: &Ink) -> Result<()> {
    write!(
        s,
        r##"<path d="M210,150 C260,140 330,150 404,178" fill="none" stroke="{GEAR}" stroke-width="16"/><path d="M210,150 C260,140 330,150 404,178" fill="none" stroke="{rim}" stroke-width="2" stroke-opacity="0.6"/>"##,
        rim = ink.rim
    )?;
    Ok(())
}

fn eyewear(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let (rim, lens) = (ink.rim, ink.lens);
    match d.eyewear {
        Eyewear::Binocular | Eyewear::Quad => {
            strap(s, ink)?;
            if d.eyewear == Eyewear::Quad {
                tubes(s, ink, 26.0, -22.0, true)?;
            }
            write!(
                s,
                r##"<rect x="190" y="132" width="70" height="56" rx="10" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/>"##
            )?;
            tubes(s, ink, 0.0, 0.0, false)?;
            write!(
                s,
                r##"<rect x="222" y="110" width="26" height="22" rx="3" fill="#101010" stroke="{rim}" stroke-width="1.5"/><circle cx="235" cy="121" r="5" fill="#ff2a2a" filter="url(#glow)"/>"##
            )?;
            if d.mood == Mood::Panic {
                s.push_str(r##"<path d="M106,160 L118,172 L110,180 L124,188" fill="none" stroke="#fff" stroke-width="2"/>"##);
            }
        }
        Eyewear::Mono => {
            strap(s, ink)?;
            write!(
                s,
                r##"<rect x="194" y="136" width="58" height="50" rx="9" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/>
<g transform="rotate(-6 194 160)"><rect x="124" y="144" width="74" height="32" rx="6" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/><rect x="136" y="140" width="10" height="40" rx="2" fill="#0a0a0a"/><ellipse cx="124" cy="160" rx="7" ry="15" fill="url(#dlens)" filter="url(#glow)"/></g>
<rect x="206" y="116" width="20" height="18" rx="3" fill="#101010" stroke="{rim}" stroke-width="1.5"/><circle cx="216" cy="125" r="4" fill="#ff2a2a" filter="url(#glow)"/>"##
            )?;
        }
        Eyewear::Visor => {
            let hud = match d.mood {
                Mood::Calm => "OK",
                Mood::Alert => "SCAN",
                Mood::Panic => "!!!",
            };
            write!(
                s,
                r##"<path d="M170,134 L318,114 L326,184 L174,200 Z" fill="#06080a" stroke="{rim}" stroke-width="3"/>
<path d="M176,140 L312,122 L318,178 L180,192 Z" fill="{lens}" fill-opacity="0.45" filter="url(#glow)"/>
<path d="M184,146 L306,130" stroke="#fff" stroke-opacity="0.5" stroke-width="3"/>
<text x="246" y="170" font-family="{MONO_FONT}" font-weight="bold" font-size="18" fill="#000" fill-opacity="0.8" text-anchor="middle" transform="rotate(-7 246 164)">{hud}</text>
<path d="M318,140 C350,146 380,160 404,178" fill="none" stroke="{GEAR}" stroke-width="14"/>"##
            )?;
        }
        Eyewear::Up => {
            side_eye(s, d.mood, ink)?;
            write!(
                s,
                r##"<path d="M250,112 C290,96 340,104 390,134" fill="none" stroke="{GEAR}" stroke-width="12"/>
<g transform="translate(14 -10) rotate(-12 250 110)"><rect x="210" y="86" width="56" height="44" rx="9" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/><rect x="160" y="92" width="56" height="24" rx="5" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/><ellipse cx="160" cy="104" rx="5" ry="11" fill="{lens}" fill-opacity="0.35"/></g>"##
            )?;
        }
        Eyewear::GasMask => {
            side_eye(s, d.mood, ink)?;
            write!(
                s,
                r##"<path d="M32,206 C38,180 120,170 204,154 L220,248 C160,268 86,262 40,236 C30,228 28,214 32,206 Z" fill="url(#dgear)" stroke="{rim}" stroke-width="2.5"/>
<path d="M200,170 L330,130 M210,236 L340,214" stroke="{GEAR}" stroke-width="10"/>
<circle cx="224" cy="164" r="26" fill="{lens}" fill-opacity="0.14" stroke="#1d1d1d" stroke-width="8"/><circle cx="224" cy="164" r="31" fill="none" stroke="{rim}" stroke-width="2"/>
<g transform="rotate(-20 110 246)"><rect x="80" y="226" width="62" height="48" rx="10" fill="#2a2c2e" stroke="{rim}" stroke-width="2.5"/><g stroke="#555" stroke-width="3"><line x1="92" y1="236" x2="92" y2="264"/><line x1="104" y1="236" x2="104" y2="264"/><line x1="116" y1="236" x2="116" y2="264"/><line x1="128" y1="236" x2="128" y2="264"/></g></g>"##
            )?;
        }
    }
    Ok(())
}

fn neck(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let (acc, acc2, rim) = (ink.acc, ink.acc2, ink.rim);
    let bust = d.pose == Pose::Profile;
    let patch = esc(d.patch);
    match d.neck {
        Neck::Bandana => write!(
            s,
            r##"<path d="M238,330 C300,316 380,314 442,326 L444,346 C400,340 330,344 268,356 C262,380 252,404 236,418 C232,392 232,360 238,330 Z" fill="{acc2}" stroke="#000" stroke-width="2"/>
<g fill="#000" fill-opacity="0.35"><circle cx="250" cy="360" r="4"/><circle cx="246" cy="386" r="4"/><circle cx="300" cy="334" r="4"/><circle cx="360" cy="330" r="4"/><circle cx="420" cy="332" r="4"/></g>"##
        )?,
        Neck::Scarf => write!(
            s,
            r##"<path d="M236,318 C300,300 380,298 442,312 L446,354 C380,342 300,346 244,364 Z" fill="{acc}" stroke="#000" stroke-width="2"/>
<g stroke="#000" stroke-opacity="0.3" stroke-width="6"><line x1="280" y1="312" x2="284" y2="352"/><line x1="330" y1="306" x2="332" y2="346"/><line x1="380" y1="304" x2="380" y2="344"/></g>
<path d="M430,320 C470,318 500,334 524,362 L506,376 C488,354 462,342 432,344 Z" fill="{acc}" stroke="#000" stroke-width="2"/>"##
        )?,
        Neck::Harness | Neck::Vest if bust => write!(
            s,
            r##"<path d="M244,352 C300,336 380,330 444,340 L446,400 L248,400 Z" fill="url(#dgear)" stroke="{rim}" stroke-width="2"/>
<g stroke="#000" stroke-opacity="0.6" stroke-width="3"><path d="M252,366 C310,352 380,348 444,354 M254,382 C310,368 380,364 444,370"/></g>
<rect x="318" y="350" width="64" height="26" rx="3" fill="{acc2}"/><text x="350" y="369" font-family="{MONO_FONT}" font-weight="bold" font-size="16" fill="#000" text-anchor="middle">{patch}</text>"##
        )?,
        _ => write!(
            s,
            r##"<path d="M240,346 C300,330 380,326 440,340 L444,372 C380,360 300,364 246,380 Z" fill="{GEAR}" stroke="{acc2}" stroke-width="2"/>
<rect x="326" y="346" width="48" height="22" rx="3" fill="{acc2}" fill-opacity="0.9"/><text x="350" y="363" font-family="{MONO_FONT}" font-weight="bold" font-size="14" fill="#000" text-anchor="middle">{patch}</text>
<circle cx="262" cy="392" r="12" fill="{acc}" stroke="#000" stroke-width="2"/><rect x="258" y="370" width="8" height="10" fill="#aaa"/>"##
        )?,
    }
    Ok(())
}

fn hat_back(s: &mut String, d: &Dog, ink: &Ink) -> Result<()> {
    let (rim, acc, acc2) = (ink.rim, ink.acc, ink.acc2);
    match d.hat {
        Hat::Helmet => write!(
            s,
            r##"<path d="M176,156 C176,92 236,56 300,58 C356,60 396,100 402,156 C330,134 250,136 176,156 Z" fill="url(#dgear)" stroke="{rim}" stroke-width="3"/>
<path d="M196,140 C200,96 250,74 300,74 C346,76 378,104 386,140" fill="none" stroke="#000" stroke-opacity="0.4" stroke-width="4" stroke-dasharray="10 8"/>
<rect x="176" y="112" width="30" height="24" rx="4" fill="{GEAR}" stroke="{acc}" stroke-width="2"/><circle cx="190" cy="124" r="4" fill="{acc}" filter="url(#glow)"/>
<rect x="300" y="128" width="60" height="14" rx="3" fill="{GEAR}" stroke="{rim}" stroke-width="1.5"/><rect x="246" y="84" width="40" height="16" fill="{acc2}" fill-opacity="0.7" transform="rotate(-8 266 92)"/>"##
        )?,
        Hat::Beanie => write!(
            s,
            r##"<path d="M190,154 C192,84 250,52 310,54 C366,58 400,100 404,154 Z" fill="{acc2}" stroke="#000" stroke-width="2.5"/>
<g stroke="#000" stroke-opacity="0.25" stroke-width="5"><path d="M210,110 C250,90 330,86 390,110"/><path d="M230,82 C270,66 330,64 370,82"/></g>
<path d="M186,138 C260,124 340,124 406,140 L406,168 C340,152 260,152 186,166 Z" fill="{acc}" stroke="#000" stroke-width="2.5"/>
<g stroke="#000" stroke-opacity="0.35" stroke-width="2">{ribs}</g>
<circle cx="318" cy="48" r="20" fill="{acc}" stroke="#000" stroke-width="2"/>"##,
            ribs = (0..24)
                .map(|i| {
                    let x = 190 + i * 9;
                    format!(r##"<line x1="{x}" y1="136" x2="{x}" y2="164"/>"##)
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
            r##"<path d="M300,120 C296,50 250,36 214,60" fill="none" stroke="{GEAR}" stroke-width="13"/><path d="M300,120 C296,50 250,36 214,60" fill="none" stroke="{rim}" stroke-width="2" stroke-opacity="0.6"/>
<rect x="276" y="112" width="48" height="64" rx="16" fill="url(#dgear)" stroke="{rim}" stroke-width="2.5"/><rect x="290" y="126" width="20" height="36" rx="6" fill="{acc}" fill-opacity="0.85"/>
<path d="M282,164 C250,210 214,230 172,232" fill="none" stroke="{GEAR}" stroke-width="7"/><rect x="156" y="224" width="24" height="16" rx="7" fill="#222" stroke="{rim}" stroke-width="1.5"/><circle cx="318" cy="120" r="3" fill="{acc2}" filter="url(#glow)"/>"##
        )?,
        Hat::Headband => write!(
            s,
            r##"<path d="M198,140 C260,118 330,108 390,116 L392,136 C330,130 262,140 202,160 Z" fill="{acc2}" stroke="#000" stroke-width="2"/>
<text x="296" y="136" font-family="{TITLE_FONT}" font-size="14" fill="#000" text-anchor="middle" transform="rotate(-8 296 132)">{t}</text>
<path d="M390,120 C430,120 460,140 480,170 L464,176 C450,150 424,136 392,134 Z M390,128 C424,140 444,166 450,200 L434,200 C430,172 414,150 390,138 Z" fill="{acc2}" stroke="#000" stroke-width="2"/>"##,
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
