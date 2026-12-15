//! Things next to the dog and effects in the air around it, picked by mood.
//! Drawn for the 1200-wide header canvas, like the scenes.

use std::fmt::Write;

use anyhow::Result;

use super::dog::{Dog, Pose};
use super::svg::{HEADER, MONO_FONT, TITLE_FONT};
use super::theme::{Lcg, Palette, level_color};
use crate::air::metric::Level;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Prop {
    None,
    // Calm
    Mug,
    Plant,
    Ball,
    Bone,
    Lamp,
    // Alert
    Meter,
    Radio,
    Magnifier,
    Drone,
    Clipboard,
    // Panic
    Extinguisher,
    Beacon,
    Fan,
    Window,
    Sign,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fx {
    None,
    // Calm
    Fireflies,
    Sparkles,
    Hearts,
    Petals,
    Bubbles,
    // Alert
    Scan,
    Ping,
    Marks,
    Reticle,
    Static,
    // Panic
    Smoke,
    Alarm,
    Molecules,
    Sparks,
    Tape,
}

/// Where the prop stands: left of the dog for profile poses (it looks at it), else right.
fn slot(dog: &Dog) -> (f64, f64) {
    match dog.pose {
        Pose::Bust => (1150.0, 424.0),
        Pose::Peek => (1150.0, 384.0),
        Pose::Sphinx | Pose::Profile | Pose::Sitting | Pose::Standing => (622.0, 424.0),
    }
}

impl Prop {
    pub fn draw(self, s: &mut String, p: &Palette, dog: &Dog) -> Result<()> {
        if self == Prop::None {
            return Ok(());
        }
        let (x, y) = slot(dog);
        write!(s, r##"<g transform="translate({x} {y})">"##)?;
        let (acc, acc2, text) = (p.accent, p.accent2, p.text);
        match self {
            Prop::None => {}
            Prop::Mug => write!(
                s,
                r##"<ellipse cx="0" cy="0" rx="40" ry="6" fill="#000" fill-opacity="0.5"/>
<path d="M-30,-70 L30,-70 L26,-4 C26,0 -26,0 -26,-4 Z" fill="{acc2}" stroke="#000" stroke-width="2.5"/>
<path d="M30,-58 C52,-58 52,-24 28,-24" fill="none" stroke="{acc2}" stroke-width="8"/><path d="M30,-58 C52,-58 52,-24 28,-24" fill="none" stroke="#000" stroke-width="1.5"/>
<ellipse cx="0" cy="-70" rx="30" ry="6" fill="#3a1d0c" stroke="#000" stroke-width="2"/>
<text x="0" y="-30" font-family="{TITLE_FONT}" font-size="18" fill="#000" text-anchor="middle">K9</text>
<g fill="none" stroke="{text}" stroke-opacity="0.6" stroke-width="3" stroke-linecap="round"><path d="M-12,-82 c-10,-14 10,-22 0,-38"/><path d="M8,-84 c-10,-14 10,-22 0,-40"/></g>"##
            )?,
            Prop::Plant => write!(
                s,
                r##"<ellipse cx="0" cy="0" rx="44" ry="6" fill="#000" fill-opacity="0.5"/>
<path d="M-32,-60 L32,-60 L24,0 L-24,0 Z" fill="#b85a2a" stroke="#000" stroke-width="2.5"/><rect x="-36" y="-66" width="72" height="12" rx="3" fill="#c96b38" stroke="#000" stroke-width="2"/>
<g stroke="#000" stroke-width="2" fill="#2fbf5a"><path d="M0,-66 C-10,-110 -60,-120 -70,-90 C-56,-80 -30,-74 0,-66 Z"/><path d="M0,-66 C10,-120 60,-140 74,-110 C56,-94 30,-80 0,-66 Z"/><path d="M0,-66 C-4,-130 20,-170 40,-170 C38,-130 20,-96 0,-66 Z"/><path d="M0,-66 C-30,-140 -20,-170 -6,-176 C6,-140 6,-100 0,-66 Z"/></g>
<g fill="none" stroke="#0e5a26" stroke-width="2"><path d="M-6,-70 C-26,-86 -46,-92 -62,-92"/><path d="M6,-72 C26,-94 46,-108 64,-110"/><path d="M4,-76 C14,-110 26,-140 36,-162"/></g>
<g fill="{acc}" fill-opacity="0.8"><circle cx="-40" cy="-100" r="3"/><circle cx="50" cy="-126" r="3"/></g>"##
            )?,
            Prop::Ball => write!(
                s,
                r##"<ellipse cx="0" cy="0" rx="40" ry="6" fill="#000" fill-opacity="0.5"/>
<circle cx="0" cy="-30" r="30" fill="#d4ff3a" stroke="#000" stroke-width="2.5"/><path d="M-26,-46 C-6,-36 -6,-20 -26,-12 M26,-48 C6,-38 6,-22 26,-14" fill="none" stroke="#fff" stroke-width="4"/>
<circle cx="-10" cy="-42" r="8" fill="#fff" fill-opacity="0.35"/>
<circle cx="56" cy="-14" r="14" fill="{acc2}" stroke="#000" stroke-width="2"/><path d="M44,-18 C52,-14 52,-6 46,-4" fill="none" stroke="#fff" stroke-width="2"/>"##
            )?,
            Prop::Bone => write!(
                s,
                r##"<ellipse cx="0" cy="0" rx="56" ry="6" fill="#000" fill-opacity="0.5"/>
<g transform="rotate(-12 0 -20)"><path d="M-40,-28 C-56,-44 -70,-22 -54,-16 C-70,-10 -56,12 -40,-4 L40,-4 C56,12 70,-10 54,-16 C70,-22 56,-44 40,-28 Z" fill="#f4ead6" stroke="#000" stroke-width="2.5"/><path d="M-36,-22 L36,-22" stroke="#fff" stroke-width="3" stroke-opacity="0.7"/></g>
<text x="0" y="-52" font-family="{MONO_FONT}" font-size="14" fill="{acc}" text-anchor="middle">+100 XP</text>"##
            )?,
            Prop::Lamp => write!(
                s,
                r##"<circle cx="0" cy="-80" r="60" fill="{acc2}" fill-opacity="0.18" filter="url(#blur)"/>
<path d="M-22,-10 L22,-10 L30,0 L-30,0 Z" fill="#333" stroke="#000" stroke-width="2"/>
<path d="M-16,-130 C-24,-90 -26,-40 -22,-10 L22,-10 C26,-40 24,-90 16,-130 Z" fill="{acc2}" fill-opacity="0.45" stroke="#000" stroke-width="2.5"/>
<g fill="{acc}" filter="url(#softglow)"><ellipse cx="-4" cy="-100" rx="9" ry="14"/><ellipse cx="6" cy="-56" rx="12" ry="16"/><ellipse cx="-6" cy="-26" rx="10" ry="8"/></g>
<path d="M-12,-130 L12,-130 L18,-148 L-18,-148 Z" fill="#333" stroke="#000" stroke-width="2"/>"##
            )?,
            Prop::Meter => {
                let c = level_color(Level::Red);
                write!(
                    s,
                    r##"<ellipse cx="0" cy="0" rx="42" ry="6" fill="#000" fill-opacity="0.5"/>
<g transform="rotate(-8 0 -60)"><rect x="-34" y="-128" width="68" height="124" rx="12" fill="#22252a" stroke="#000" stroke-width="2.5"/><rect x="-26" y="-118" width="52" height="46" rx="4" fill="#061006" stroke="{c}" stroke-width="2"/>
<text x="0" y="-100" font-family="{MONO_FONT}" font-size="11" fill="{c}" text-anchor="middle">CO₂ ppm</text><text x="0" y="-80" font-family="{MONO_FONT}" font-weight="bold" font-size="18" fill="{c}" text-anchor="middle" filter="url(#softglow)">1640</text>
<g fill="#3a3e45" stroke="#000"><circle cx="-14" cy="-52" r="7"/><circle cx="14" cy="-52" r="7"/><rect x="-20" y="-36" width="40" height="10" rx="3"/></g><circle cx="0" cy="-20" r="4" fill="{c}" filter="url(#glow)"/>
<rect x="-6" y="-146" width="12" height="20" fill="#444" stroke="#000" stroke-width="2"/></g>"##
                )?
            }
            Prop::Radio => write!(
                s,
                r##"<ellipse cx="0" cy="0" rx="34" ry="6" fill="#000" fill-opacity="0.5"/>
<rect x="14" y="-170" width="8" height="70" fill="#222" stroke="#000"/><rect x="-28" y="-110" width="56" height="108" rx="8" fill="#2a2d22" stroke="#000" stroke-width="2.5"/>
<rect x="-20" y="-100" width="40" height="22" rx="3" fill="#0a1408" stroke="{acc}" stroke-width="1.5"/><text x="0" y="-84" font-family="{MONO_FONT}" font-size="12" fill="{acc}" text-anchor="middle">CH 9</text>
<g stroke="#000" stroke-opacity="0.6" stroke-width="3"><line x1="-18" y1="-64" x2="18" y2="-64"/><line x1="-18" y1="-54" x2="18" y2="-54"/><line x1="-18" y1="-44" x2="18" y2="-44"/><line x1="-18" y1="-34" x2="18" y2="-34"/></g>
<g fill="none" stroke="{acc}" stroke-width="3" stroke-linecap="round" filter="url(#softglow)"><path d="M32,-176 a14,14 0 0 1 0,24"/><path d="M40,-184 a26,26 0 0 1 0,40"/><path d="M4,-176 a14,14 0 0 0 0,24"/></g>"##
            )?,
            Prop::Magnifier => write!(
                s,
                r##"<ellipse cx="0" cy="0" rx="46" ry="6" fill="#000" fill-opacity="0.5"/>
<g transform="rotate(28 0 -60)"><rect x="-8" y="-50" width="16" height="56" rx="6" fill="#5a3a1c" stroke="#000" stroke-width="2.5"/><circle cx="0" cy="-90" r="40" fill="{acc}" fill-opacity="0.15" stroke="#ccc" stroke-width="9"/><circle cx="0" cy="-90" r="40" fill="none" stroke="#000" stroke-width="2"/><path d="M-22,-104 A26,26 0 0 1 -4,-120" fill="none" stroke="#fff" stroke-width="5" stroke-opacity="0.8"/>
<text x="0" y="-84" font-family="{MONO_FONT}" font-weight="bold" font-size="18" fill="{acc}" text-anchor="middle">PM</text></g>"##
            )?,
            Prop::Drone => write!(
                s,
                r##"<polygon points="-14,-216 14,-216 60,-20 -60,-20" fill="{acc}" fill-opacity="0.1"/><ellipse cx="0" cy="-20" rx="60" ry="8" fill="none" stroke="{acc}" stroke-opacity="0.5" stroke-dasharray="6 6"/>
<g transform="translate(0 -230)"><rect x="-26" y="-8" width="52" height="20" rx="6" fill="#2a2d33" stroke="#000" stroke-width="2"/><g stroke="#2a2d33" stroke-width="5"><line x1="-24" y1="0" x2="-48" y2="-10"/><line x1="24" y1="0" x2="48" y2="-10"/></g>
<g fill="{text}" fill-opacity="0.35" stroke="#000"><ellipse cx="-48" cy="-14" rx="24" ry="4"/><ellipse cx="48" cy="-14" rx="24" ry="4"/></g><circle cx="0" cy="14" r="6" fill="#111" stroke="{acc}" stroke-width="2"/><circle cx="-16" cy="2" r="3" fill="#ff2a2a" filter="url(#glow)"/></g>"##
            )?,
            Prop::Clipboard => write!(
                s,
                r##"<ellipse cx="0" cy="0" rx="40" ry="6" fill="#000" fill-opacity="0.5"/>
<g transform="rotate(-10 0 -60)"><rect x="-36" y="-130" width="72" height="126" rx="6" fill="#7a5530" stroke="#000" stroke-width="2.5"/><rect x="-28" y="-118" width="56" height="106" fill="#eef0e6"/><rect x="-14" y="-136" width="28" height="14" rx="3" fill="#aaa" stroke="#000"/>
<g font-family="{MONO_FONT}" font-size="10" fill="#111"><text x="-22" y="-98">✓ CO₂</text><text x="-22" y="-80">✓ PM2.5</text><text x="-22" y="-62">? PM10</text><text x="-22" y="-44">? H₂O</text></g>
<path d="M-22,-30 C-10,-36 6,-24 22,-32" fill="none" stroke="#c00" stroke-width="2"/></g>"##
            )?,
            Prop::Extinguisher => write!(
                s,
                r##"<ellipse cx="0" cy="0" rx="38" ry="6" fill="#000" fill-opacity="0.5"/>
<rect x="-24" y="-132" width="48" height="130" rx="20" fill="#d91f2a" stroke="#000" stroke-width="2.5"/><rect x="-24" y="-90" width="48" height="36" fill="#f2f2f2" stroke="#000" stroke-width="1.5"/>
<text x="0" y="-76" font-family="{MONO_FONT}" font-weight="bold" font-size="11" fill="#000" text-anchor="middle">CO₂</text><text x="0" y="-60" font-family="{MONO_FONT}" font-size="9" fill="#000" text-anchor="middle">НЕ ТОТ</text>
<rect x="-8" y="-150" width="16" height="20" fill="#222" stroke="#000"/><path d="M8,-146 L34,-152 L34,-142 L10,-138 Z" fill="#222" stroke="#000"/><path d="M-8,-146 C-50,-140 -54,-60 -34,-40" fill="none" stroke="#111" stroke-width="6"/>
<path d="M-12,-110 l0,40" stroke="#fff" stroke-opacity="0.3" stroke-width="5" stroke-linecap="round"/>"##
            )?,
            Prop::Beacon => write!(
                s,
                r##"<g fill="#ff2a2a" fill-opacity="0.22"><polygon points="0,-70 -220,-190 -220,-120"/><polygon points="0,-70 200,-10 200,-80"/></g>
<rect x="-34" y="-20" width="68" height="20" rx="4" fill="#333" stroke="#000" stroke-width="2"/>
<path d="M-26,-20 L-26,-70 C-26,-104 26,-104 26,-70 L26,-20 Z" fill="#ff2a2a" fill-opacity="0.85" stroke="#000" stroke-width="2.5" filter="url(#softglow)"/>
<rect x="-6" y="-80" width="12" height="44" fill="#fff" fill-opacity="0.8" filter="url(#glow)"/><circle cx="0" cy="-70" r="40" fill="#ff2a2a" fill-opacity="0.3" filter="url(#blur)"/>"##
            )?,
            Prop::Fan => write!(
                s,
                r##"<ellipse cx="0" cy="0" rx="40" ry="6" fill="#000" fill-opacity="0.5"/>
<path d="M-30,0 L30,0 L20,-14 L-20,-14 Z" fill="#cfd3d8" stroke="#000" stroke-width="2"/><rect x="-5" y="-70" width="10" height="58" fill="#bfc3c8" stroke="#000" stroke-width="1.5"/>
<circle cx="0" cy="-100" r="46" fill="{acc2}" fill-opacity="0.15" stroke="#cfd3d8" stroke-width="3"/>
<g fill="{acc2}" fill-opacity="0.35"><ellipse cx="0" cy="-122" rx="12" ry="22"/><ellipse cx="0" cy="-78" rx="12" ry="22"/><ellipse cx="-22" cy="-100" rx="22" ry="12"/><ellipse cx="22" cy="-100" rx="22" ry="12"/></g>
<g fill="none" stroke="#cfd3d8" stroke-width="1.2" stroke-opacity="0.8">{grill}</g><circle cx="0" cy="-100" r="8" fill="#333" stroke="#000"/>
<g fill="none" stroke="{text}" stroke-opacity="0.5" stroke-width="3" stroke-linecap="round"><path d="M-60,-130 q-20,8 -40,0"/><path d="M-60,-100 q-20,8 -44,0"/><path d="M-60,-70 q-20,8 -40,0"/></g>"##,
                grill = (1..5)
                    .map(|i| format!(r##"<circle cx="0" cy="-100" r="{}"/>"##, i * 11))
                    .collect::<String>(),
            )?,
            Prop::Window => write!(
                s,
                r##"<g transform="translate(0 -170)"><rect x="-60" y="-100" width="120" height="150" fill="#9fd8ff" fill-opacity="0.25" stroke="#ddd" stroke-width="6"/><line x1="0" y1="-100" x2="0" y2="50" stroke="#ddd" stroke-width="5"/>
<path d="M0,-100 L-46,-80 L-46,66 L0,50 Z" fill="#9fd8ff" fill-opacity="0.35" stroke="#eee" stroke-width="4"/>
<g fill="none" stroke="#fff" stroke-opacity="0.7" stroke-width="3" stroke-linecap="round"><path d="M10,-60 q30,-10 60,0 q20,6 40,-6"/><path d="M10,-20 q30,-10 60,0 q20,6 50,-6"/><path d="M10,20 q30,-10 60,0"/></g>
<text x="0" y="80" font-family="{TITLE_FONT}" font-size="18" fill="{acc}" text-anchor="middle">ОТКРЫТО!</text></g>"##
            )?,
            Prop::Sign => write!(
                s,
                r##"<ellipse cx="0" cy="0" rx="30" ry="5" fill="#000" fill-opacity="0.5"/><rect x="-4" y="-110" width="8" height="110" fill="#888" stroke="#000"/>
<path d="M0,-190 L52,-100 L-52,-100 Z" fill="#ffd400" stroke="#000" stroke-width="4" stroke-linejoin="round"/><path d="M0,-176 L40,-106 L-40,-106 Z" fill="none" stroke="#000" stroke-width="2"/>
<text x="0" y="-116" font-family="{TITLE_FONT}" font-size="22" fill="#000" text-anchor="middle">CO₂</text><text x="0" y="-136" font-family="{TITLE_FONT}" font-size="26" fill="#000" text-anchor="middle">!</text>"##
            )?,
        }
        s.push_str("</g>");
        Ok(())
    }
}

impl Fx {
    /// Effects behind the dog.
    pub fn back(self, s: &mut String, p: &Palette, seed: u64) -> Result<()> {
        let mut r = Lcg(seed ^ 0x5eed);
        let rx = |r: &mut Lcg| 560.0 + r.next() * 640.0;
        let ry = |r: &mut Lcg| 20.0 + r.next() * (HEADER - 40.0);
        match self {
            Fx::Fireflies => {
                for _ in 0..26 {
                    let (x, y) = (rx(&mut r), ry(&mut r));
                    write!(
                        s,
                        r##"<circle cx="{x:.0}" cy="{y:.0}" r="{rad:.1}" fill="{c}" fill-opacity="{o:.2}" filter="url(#glow)"/>"##,
                        rad = 2.0 + r.next() * 3.0,
                        c = if r.next() < 0.5 { p.accent } else { "#fff7a0" },
                        o = 0.5 + r.next() * 0.5,
                    )?;
                }
            }
            Fx::Bubbles => {
                for _ in 0..14 {
                    let (x, y, rad) = (rx(&mut r), ry(&mut r), 8.0 + r.next() * 20.0);
                    write!(
                        s,
                        r##"<circle cx="{x:.0}" cy="{y:.0}" r="{rad:.0}" fill="{c}" fill-opacity="0.08" stroke="{c}" stroke-opacity="0.6" stroke-width="1.5"/><path d="M{a:.0},{b:.0} a{q:.0},{q:.0} 0 0 1 {q:.0},-{q:.0}" fill="none" stroke="#fff" stroke-opacity="0.7" stroke-width="2"/>"##,
                        c = p.accent2,
                        a = x - rad * 0.6,
                        b = y - rad * 0.1,
                        q = rad * 0.5,
                    )?;
                }
            }
            Fx::Static => {
                for _ in 0..240 {
                    let (x, y) = (rx(&mut r), ry(&mut r));
                    write!(
                        s,
                        r##"<rect x="{x:.0}" y="{y:.0}" width="{w:.0}" height="2" fill="#fff" fill-opacity="{o:.2}"/>"##,
                        w = 2.0 + r.next() * 10.0,
                        o = 0.05 + r.next() * 0.25,
                    )?;
                }
            }
            Fx::Smoke => {
                for _ in 0..12 {
                    let (x, y) = (rx(&mut r), 200.0 + r.next() * 230.0);
                    write!(
                        s,
                        r##"<circle cx="{x:.0}" cy="{y:.0}" r="{rad:.0}" fill="#8a8a8a" fill-opacity="{o:.2}" filter="url(#blur)"/>"##,
                        rad = 40.0 + r.next() * 50.0,
                        o = 0.25 + r.next() * 0.25,
                    )?;
                }
            }
            Fx::Alarm => write!(
                s,
                r##"<rect x="540" y="0" width="740" height="{HEADER}" fill="#ff0022" fill-opacity="0.13"/>
<g fill="#ff2a3d" fill-opacity="0.16"><polygon points="1180,10 560,-40 560,140"/><polygon points="1180,10 760,430 1040,430"/></g>
<circle cx="1180" cy="10" r="26" fill="#ff2a3d" filter="url(#bigglow)"/>"##
            )?,
            Fx::Molecules => {
                for _ in 0..7 {
                    let (x, y) = (rx(&mut r), ry(&mut r));
                    let rot = r.next() * 180.0;
                    write!(
                        s,
                        r##"<g transform="translate({x:.0} {y:.0}) rotate({rot:.0})" opacity="0.75"><line x1="-26" y1="0" x2="26" y2="0" stroke="#ddd" stroke-width="4"/><line x1="-26" y1="5" x2="26" y2="5" stroke="#ddd" stroke-width="2"/><circle cx="-28" cy="2" r="10" fill="#ff3b3b" stroke="#000"/><circle cx="28" cy="2" r="10" fill="#ff3b3b" stroke="#000"/><circle cx="0" cy="2" r="12" fill="#333" stroke="#bbb" stroke-width="1.5"/></g>"##
                    )?;
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Effects in front of the dog.
    pub fn front(self, s: &mut String, p: &Palette, seed: u64, dog: &Dog) -> Result<()> {
        let mut r = Lcg(seed ^ 0xf00d);
        let rx = |r: &mut Lcg| 580.0 + r.next() * 600.0;
        let ry = |r: &mut Lcg| 30.0 + r.next() * (HEADER - 60.0);
        let (acc, acc2) = (p.accent, p.accent2);
        match self {
            Fx::Sparkles => {
                for _ in 0..9 {
                    let (x, y, k) = (rx(&mut r), ry(&mut r), 0.5 + r.next());
                    write!(
                        s,
                        r##"<path transform="translate({x:.0} {y:.0}) scale({k:.2})" d="M0,-16 C2,-4 4,-2 16,0 C4,2 2,4 0,16 C-2,4 -4,2 -16,0 C-4,-2 -2,-4 0,-16 Z" fill="#fff" filter="url(#softglow)"/>"##
                    )?;
                }
            }
            Fx::Hearts => {
                for i in 0..6 {
                    let (x, y, k) = (rx(&mut r), ry(&mut r), 0.6 + r.next() * 0.8);
                    write!(
                        s,
                        r##"<path transform="translate({x:.0} {y:.0}) scale({k:.2}) rotate({rot:.0})" d="M0,10 C-22,-6 -14,-24 0,-12 C14,-24 22,-6 0,10 Z" fill="{c}" fill-opacity="0.85" stroke="#000" stroke-width="1.5"/>"##,
                        rot = r.next() * 40.0 - 20.0,
                        c = if i % 2 == 0 { "#ff5c8a" } else { acc2 },
                    )?;
                }
            }
            Fx::Petals => {
                for _ in 0..18 {
                    let (x, y) = (rx(&mut r), ry(&mut r));
                    write!(
                        s,
                        r##"<ellipse cx="{x:.0}" cy="{y:.0}" rx="7" ry="4" transform="rotate({rot:.0} {x:.0} {y:.0})" fill="#ffb7d5" fill-opacity="0.85"/>"##,
                        rot = r.next() * 180.0,
                    )?;
                }
            }
            Fx::Scan => {
                let y = 120.0 + r.next() * 200.0;
                write!(
                    s,
                    r##"<defs><linearGradient id="scanb" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{acc}" stop-opacity="0"/><stop offset="1" stop-color="{acc}" stop-opacity="0.35"/></linearGradient></defs>
<rect x="560" y="{y0:.0}" width="720" height="60" fill="url(#scanb)"/><line x1="560" y1="{y:.0}" x2="1280" y2="{y:.0}" stroke="{acc}" stroke-width="2" filter="url(#softglow)"/>
<g fill="none" stroke="{acc}" stroke-width="4"><path d="M690,40 h-30 v30 M1130,40 h30 v30 M690,400 h-30 v-30 M1130,400 h30 v-30"/></g>
<text x="1160" y="{ty:.0}" font-family="{MONO_FONT}" font-size="13" fill="{acc}" text-anchor="end">SCAN {pct}%</text>"##,
                    y0 = y - 60.0,
                    ty = y - 8.0,
                    pct = 30 + (r.next() * 60.0) as u32,
                )?;
            }
            Fx::Ping => {
                let (x, y) = (640.0 + r.next() * 120.0, 80.0 + r.next() * 120.0);
                write!(
                    s,
                    r##"<g fill="none" stroke="{acc}" stroke-width="2">{rings}</g><circle cx="{x:.0}" cy="{y:.0}" r="6" fill="{acc}" filter="url(#glow)"/><text x="{tx:.0}" y="{y:.0}" font-family="{MONO_FONT}" font-size="13" fill="{acc}">ОБЪЕКТ: ПЫЛЬ?</text>"##,
                    rings = (1..5)
                        .map(|i| format!(
                            r##"<circle cx="{x:.0}" cy="{y:.0}" r="{}" stroke-opacity="{:.2}"/>"##,
                            i * 18,
                            1.0 - i as f64 * 0.2
                        ))
                        .collect::<String>(),
                    tx = x + 20.0,
                )?;
            }
            Fx::Marks => {
                let eyes = dog.eyes();
                let (ex, ey) = eyes[0];
                write!(
                    s,
                    r##"<g font-family="{TITLE_FONT}" stroke="#000" stroke-width="4" paint-order="stroke"><text x="{a:.0}" y="{b:.0}" font-size="64" fill="{acc}" transform="rotate(-12 {a:.0} {b:.0})">?</text><text x="{c:.0}" y="{d:.0}" font-size="44" fill="{acc2}" transform="rotate(10 {c:.0} {d:.0})">?</text><text x="{e:.0}" y="{f:.0}" font-size="54" fill="#fff">!</text></g>"##,
                    a = (ex + 150.0).min(1160.0),
                    b = (ey - 70.0).max(70.0),
                    c = (ex + 210.0).min(1180.0),
                    d = (ey - 120.0).max(50.0),
                    e = (ex - 150.0).max(580.0),
                    f = (ey - 90.0).max(60.0),
                )?;
            }
            Fx::Reticle => {
                let (x, y) = (620.0 + r.next() * 80.0, 300.0 + r.next() * 80.0);
                write!(
                    s,
                    r##"<g fill="none" stroke="{acc}" stroke-width="2.5" filter="url(#softglow)"><circle cx="{x:.0}" cy="{y:.0}" r="34"/><circle cx="{x:.0}" cy="{y:.0}" r="4" fill="{acc}"/><path d="M{x0:.0},{y:.0} h22 M{x1:.0},{y:.0} h-22 M{x:.0},{y0:.0} v22 M{x:.0},{y1:.0} v-22"/></g><text x="{tx:.0}" y="{ty:.0}" font-family="{MONO_FONT}" font-size="12" fill="{acc}">PM10 · LOCK</text>"##,
                    x0 = x - 50.0,
                    x1 = x + 50.0,
                    y0 = y - 50.0,
                    y1 = y + 50.0,
                    tx = x + 40.0,
                    ty = y - 40.0,
                )?;
            }
            Fx::Sparks => {
                for _ in 0..16 {
                    let (x, y) = (rx(&mut r), ry(&mut r));
                    let (dx, dy) = (r.next() * 30.0 - 15.0, -10.0 - r.next() * 20.0);
                    write!(
                        s,
                        r##"<line x1="{x:.0}" y1="{y:.0}" x2="{x2:.0}" y2="{y2:.0}" stroke="#ffd36b" stroke-width="2.5" stroke-linecap="round" filter="url(#softglow)"/>"##,
                        x2 = x + dx,
                        y2 = y + dy,
                    )?;
                }
            }
            Fx::Tape => write!(
                s,
                r##"<defs><pattern id="tape2" width="44" height="44" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="22" height="44" fill="#ffd400"/><rect x="22" width="22" height="44" fill="#111"/></pattern></defs>
<g transform="rotate(-16 1080 360)"><rect x="880" y="340" width="460" height="38" fill="url(#tape2)" stroke="#000" stroke-width="2"/><rect x="980" y="346" width="200" height="26" fill="#ffd400"/><text x="1080" y="366" font-family="{TITLE_FONT}" font-size="20" fill="#000" text-anchor="middle">НЕ ДЫШАТЬ</text></g>"##
            )?,
            _ => {}
        }
        Ok(())
    }
}
