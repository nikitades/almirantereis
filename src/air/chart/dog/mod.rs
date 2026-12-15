//! The Malinois on duty: one parametric dog in six poses, with a face that follows the mood
//! and interchangeable gear (eyewear, headgear, neckwear).
//!
//! Heads are drawn in their own frames (`front.rs`: head-on, 400 wide, chin at y≈384;
//! `side.rs`: profile facing left, nose at x≈40) and placed on the canvas with affine transforms,
//! so anchors such as the eyes can be mapped onto the canvas for the meme overlays.

mod body;
mod front;
mod side;

use std::fmt::Write;

use anyhow::Result;

use super::mood::Mood;
use super::theme::Palette;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pose {
    /// Head-on head and chest.
    Bust,
    /// Head-on, peeking over a ledge with the paws on it.
    Peek,
    /// Lying like a sphinx, head-on.
    Sphinx,
    /// Head and neck in profile.
    Profile,
    /// Sitting, profile.
    Sitting,
    /// Standing (or running, in a panic), profile.
    Standing,
}

impl Pose {
    pub const ALL: [Pose; 6] = [
        Pose::Bust,
        Pose::Profile,
        Pose::Sitting,
        Pose::Peek,
        Pose::Standing,
        Pose::Sphinx,
    ];

    fn frontal(self) -> bool {
        matches!(self, Pose::Bust | Pose::Peek | Pose::Sphinx)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Eyewear {
    /// Twin-tube goggles.
    Binocular,
    /// Four-tube panoramic goggles.
    Quad,
    /// One tube over one eye; the other eye shows.
    Mono,
    /// A glowing HUD visor.
    Visor,
    /// Goggles pushed up on the forehead; both eyes show.
    Up,
    /// Gas mask with a filter.
    GasMask,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hat {
    None,
    Helmet,
    Beanie,
    Headset,
    Headband,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Neck {
    Collar,
    Harness,
    Bandana,
    Vest,
    Scarf,
}

#[derive(Debug, Clone, Copy)]
pub struct Dog {
    pub pose: Pose,
    pub eyewear: Eyewear,
    pub hat: Hat,
    pub neck: Neck,
    pub mood: Mood,
    /// Head tilt in degrees (head-on poses only).
    pub tilt: f64,
    /// Text on the patch, tag or headband.
    pub patch: &'static str,
}

/// 2D affine transform: x' = a·x + c·y + e, y' = b·x + d·y + f.
#[derive(Debug, Clone, Copy)]
pub struct Affine([f64; 6]);

impl Affine {
    pub fn translate(x: f64, y: f64) -> Self {
        Self([1.0, 0.0, 0.0, 1.0, x, y])
    }

    pub fn scale(k: f64) -> Self {
        Self([k, 0.0, 0.0, k, 0.0, 0.0])
    }

    pub fn rotate(deg: f64, cx: f64, cy: f64) -> Self {
        let (sin, cos) = deg.to_radians().sin_cos();
        Self::translate(cx, cy)
            .then(Self([cos, sin, -sin, cos, 0.0, 0.0]))
            .then(Self::translate(-cx, -cy))
    }

    /// `self ∘ inner`: apply `inner` first.
    pub fn then(self, inner: Affine) -> Self {
        let [a, b, c, d, e, f] = self.0;
        let [ia, ib, ic, id, ie, iff] = inner.0;
        Self([
            a * ia + c * ib,
            b * ia + d * ib,
            a * ic + c * id,
            b * ic + d * id,
            a * ie + c * iff + e,
            b * ie + d * iff + f,
        ])
    }

    pub fn apply(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.0;
        (a * x + c * y + e, b * x + d * y + f)
    }

    pub fn scale_factor(&self) -> f64 {
        let [a, b, ..] = self.0;
        (a * a + b * b).sqrt()
    }

    pub fn svg(&self) -> String {
        let [a, b, c, d, e, f] = self.0;
        format!("matrix({a:.4} {b:.4} {c:.4} {d:.4} {e:.2} {f:.2})")
    }
}

/// Colours of one dog, resolved from the palette.
pub struct Ink {
    pub coat: &'static str,
    pub coat_dark: &'static str,
    pub mask: &'static str,
    pub rim: &'static str,
    pub lens: &'static str,
    pub acc: &'static str,
    pub acc2: &'static str,
}

pub const MOUTH: &str = "#1d0509";
pub const TONGUE: &str = "#ff7096";
pub const TEETH: &str = "#f2f2ee";
pub const IRIS: &str = "#d68a2a";
pub const GEAR: &str = "#151617";
pub const GEAR2: &str = "#23262a";
pub const SWEAT: &str = "#8fdcff";

impl Dog {
    fn ink(&self, p: &Palette) -> Ink {
        Ink {
            coat: "url(#dcoat)",
            coat_dark: p.coat.1,
            mask: p.mask,
            rim: if self.pose.frontal() {
                p.accent2
            } else {
                p.accent
            },
            lens: if self.pose.frontal() {
                p.accent
            } else {
                p.lens
            },
            acc: p.accent,
            acc2: p.accent2,
        }
    }

    /// Where the head frame sits on the canvas.
    pub fn head(&self) -> Affine {
        let tilt = |a: Affine, cx, cy| a.then(Affine::rotate(self.tilt, cx, cy));
        match self.pose {
            Pose::Bust => tilt(Affine::translate(712.0, 0.0), 200.0, 300.0),
            Pose::Peek => tilt(
                Affine::translate(752.0, 96.0).then(Affine::scale(0.8)),
                200.0,
                330.0,
            ),
            Pose::Sphinx => tilt(
                Affine::translate(770.0, 66.0).then(Affine::scale(0.6)),
                200.0,
                330.0,
            ),
            Pose::Profile => tilt(
                Affine::translate(700.0, 26.0).then(Affine::scale(0.98)),
                330.0,
                330.0,
            ),
            Pose::Sitting => tilt(
                body::sitting_frame()
                    .then(Affine::translate(14.0, -36.0))
                    .then(Affine::scale(0.62)),
                330.0,
                330.0,
            ),
            Pose::Standing => tilt(
                body::standing_frame(self.mood)
                    .then(Affine::translate(-36.0, -78.0))
                    .then(Affine::scale(0.62)),
                330.0,
                330.0,
            ),
        }
    }

    /// Lens (or eye) centres on the canvas, where lasers and shades go.
    pub fn eyes(&self) -> Vec<(f64, f64)> {
        let local: &[(f64, f64)] = if self.pose.frontal() {
            match self.eyewear {
                Eyewear::Quad => &[(172.0, 198.0), (228.0, 198.0)],
                Eyewear::Mono => &[(252.0, 201.0)],
                _ => &[(150.0, 203.0), (250.0, 203.0)],
            }
        } else {
            match self.eyewear {
                Eyewear::Binocular | Eyewear::Quad => &[(122.0, 140.0), (116.0, 174.0)],
                Eyewear::Mono => &[(124.0, 158.0)],
                Eyewear::Visor => &[(190.0, 162.0)],
                Eyewear::Up | Eyewear::GasMask => &[(224.0, 164.0)],
            }
        };
        let head = self.head();
        local.iter().map(|&p| head.apply(p)).collect()
    }

    /// Where sunglasses go: between the eyes head-on, on the eye in profile.
    pub fn shades_at(&self) -> (f64, f64) {
        let local = if self.pose.frontal() {
            (200.0, 203.0)
        } else {
            (214.0, 164.0)
        };
        self.head().apply(local)
    }

    /// How big the face is relative to the head-on bust.
    pub fn face_scale(&self) -> f64 {
        let k = self.head().scale_factor();
        if self.pose.frontal() { k } else { k * 0.6 }
    }

    /// True when the dog looks left (profile poses).
    pub fn looks_left(&self) -> bool {
        !self.pose.frontal()
    }

    pub fn draw(&self, s: &mut String, p: &Palette) -> Result<()> {
        let ink = self.ink(p);
        write!(
            s,
            r##"<defs><linearGradient id="dcoat" x1="0" y1="0" x2="0.4" y2="1"><stop offset="0" stop-color="{c0}"/><stop offset="1" stop-color="{c1}"/></linearGradient>
<radialGradient id="dlens" cx="0.4" cy="0.38" r="0.62"><stop offset="0" stop-color="#ffffff"/><stop offset="0.3" stop-color="{l}"/><stop offset="1" stop-color="{l}" stop-opacity="0.3"/></radialGradient>
<radialGradient id="dlens2" cx="0.4" cy="0.38" r="0.62"><stop offset="0" stop-color="#ffffff"/><stop offset="0.3" stop-color="{a2}"/><stop offset="1" stop-color="{a2}" stop-opacity="0.3"/></radialGradient>
<radialGradient id="dshade" cx="0.5" cy="0.42" r="0.6"><stop offset="0.55" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity="0.45"/></radialGradient>
<linearGradient id="dgear" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{GEAR2}"/><stop offset="1" stop-color="{GEAR}"/></linearGradient></defs>"##,
            c0 = p.coat.0,
            c1 = p.coat.1,
            l = ink.lens,
            a2 = ink.acc2,
        )?;
        let head = self.head();
        match self.pose {
            Pose::Bust => {
                let chest = Affine::translate(712.0, 0.0);
                write!(s, r##"<g transform="{}">"##, chest.svg())?;
                front::chest(s, self, &ink)?;
                s.push_str("</g>");
                self.front_head(s, &ink, head)?;
            }
            Pose::Peek => {
                self.front_head(s, &ink, head)?;
                body::ledge(s, self, &ink, p)?;
            }
            Pose::Sphinx => {
                body::sphinx(s, self, &ink)?;
                self.front_head(s, &ink, head)?;
            }
            Pose::Profile => self.side_head(s, &ink, head)?,
            Pose::Sitting => {
                body::sitting(s, self, &ink)?;
                self.side_head(s, &ink, head)?;
            }
            Pose::Standing => {
                body::standing(s, self, &ink, false)?;
                self.side_head(s, &ink, head)?;
                body::standing(s, self, &ink, true)?;
            }
        }
        Ok(())
    }

    fn front_head(&self, s: &mut String, ink: &Ink, head: Affine) -> Result<()> {
        write!(s, r##"<g transform="{}">"##, head.svg())?;
        front::head(s, self, ink)?;
        s.push_str("</g>");
        Ok(())
    }

    fn side_head(&self, s: &mut String, ink: &Ink, head: Affine) -> Result<()> {
        write!(s, r##"<g transform="{}">"##, head.svg())?;
        side::head(s, self, ink)?;
        s.push_str("</g>");
        Ok(())
    }
}

/// A leg or tail: a rim-coloured stroke with the coat inside.
pub fn limb(s: &mut String, d: &str, w: f64, ink: &Ink, fill: &str) -> Result<()> {
    write!(
        s,
        r##"<path d="{d}" fill="none" stroke="{rim}" stroke-width="{o}" stroke-linecap="round" stroke-linejoin="round"/><path d="{d}" fill="none" stroke="{fill}" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round"/>"##,
        rim = ink.rim,
        o = w + 5.0,
    )?;
    Ok(())
}

/// A paw seen from the front or side, centred at (x, y).
pub fn paw(s: &mut String, x: f64, y: f64, k: f64, ink: &Ink) -> Result<()> {
    write!(
        s,
        r##"<g transform="translate({x:.1} {y:.1}) scale({k:.3})"><path d="M-30,8 C-32,-12 -16,-20 0,-20 C16,-20 32,-12 30,8 C30,16 -30,16 -30,8 Z" fill="{c}" stroke="{rim}" stroke-width="3"/><g stroke="{rim}" stroke-width="2" stroke-opacity="0.7" fill="none"><path d="M-10,-2 L-11,12"/><path d="M0,-4 L0,13"/><path d="M10,-2 L11,12"/></g><g fill="#0a0a0a"><circle cx="-16" cy="13" r="2.4"/><circle cx="-5" cy="14" r="2.4"/><circle cx="5" cy="14" r="2.4"/><circle cx="16" cy="13" r="2.4"/></g></g>"##,
        c = ink.coat_dark,
        rim = ink.rim,
    )?;
    Ok(())
}

/// A sweat drop pointing up, centred at (x, y).
pub fn sweat(s: &mut String, x: f64, y: f64, k: f64) -> Result<()> {
    write!(
        s,
        r##"<g transform="translate({x:.1} {y:.1}) scale({k:.2})"><path d="M0,-16 C6,-6 10,0 10,6 C10,12 5,16 0,16 C-5,16 -10,12 -10,6 C-10,0 -6,-6 0,-16 Z" fill="{SWEAT}" stroke="#fff" stroke-width="1.5"/><ellipse cx="-3" cy="6" rx="2.5" ry="4" fill="#fff" fill-opacity="0.8"/></g>"##
    )?;
    Ok(())
}
