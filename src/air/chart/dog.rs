//! The Malinois on duty, in three poses (art in `assets/dogs`).

use anyhow::Result;

use super::theme::{Palette, put};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dog {
    /// Head in profile with a binocular rig.
    Profile,
    /// Head-on with twin round lenses.
    Front,
    /// Sitting, profile, with a monocular.
    Sitting,
}

impl Dog {
    fn art(self) -> &'static str {
        match self {
            Dog::Profile => include_str!("../../../assets/dogs/patrol.svg"),
            Dog::Front => include_str!("../../../assets/dogs/neon.svg"),
            Dog::Sitting => include_str!("../../../assets/dogs/sentinel.svg"),
        }
    }

    fn transform(self) -> &'static str {
        match self {
            Dog::Profile => "translate(700 26) scale(0.98)",
            Dog::Front => "translate(712 0)",
            Dog::Sitting => "translate(786 34) scale(0.8)",
        }
    }

    /// Lens centres on the canvas, where laser beams and shades go.
    pub fn eyes(self) -> &'static [(f64, f64)] {
        match self {
            Dog::Profile => &[(815.0, 170.0), (812.0, 204.0)],
            Dog::Front => &[(862.0, 201.0), (962.0, 201.0)],
            Dog::Sitting => &[(839.0, 95.0)],
        }
    }

    /// How big the face is relative to the head-on pose.
    pub fn face_scale(self) -> f64 {
        match self {
            Dog::Profile => 0.55,
            Dog::Front => 1.0,
            Dog::Sitting => 0.38,
        }
    }

    pub fn draw(self, s: &mut String, p: &Palette) -> Result<()> {
        let (rim, lens) = match self {
            Dog::Front => (p.accent2, p.accent),
            _ => (p.accent, p.lens),
        };
        let art = self
            .art()
            .replace("%COAT1%", p.coat.0)
            .replace("%COAT2%", p.coat.1)
            .replace("%MASK%", p.mask)
            .replace("%RIM%", rim)
            .replace("%LENS%", lens)
            .replace("%ACC2%", p.accent2);
        if self == Dog::Sitting {
            // Something to sit on wherever the scene is.
            s.push_str(r##"<ellipse cx="962" cy="402" rx="150" ry="10" fill="#000" fill-opacity="0.55"/>"##);
        }
        put(s, format_args!(r#"<g transform="{}">"#, self.transform()))?;
        s.push_str(&art);
        s.push_str("</g>");
        Ok(())
    }
}
