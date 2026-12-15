//! The dog's mood follows the air: three pools of picture templates.

use crate::air::metric::Level;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mood {
    /// At most one yellow, nothing worse.
    Calm,
    /// Anything worse than that, but no black.
    Alert,
    /// At least one black.
    Panic,
}

impl Mood {
    pub const ALL: [Mood; 3] = [Mood::Calm, Mood::Alert, Mood::Panic];

    pub fn of(levels: impl IntoIterator<Item = Level>) -> Self {
        let (mut yellow, mut red, mut black) = (0, 0, 0);
        for l in levels {
            match l {
                Level::Green => {}
                Level::Yellow => yellow += 1,
                Level::Red => red += 1,
                Level::Black => black += 1,
            }
        }
        if black > 0 {
            Mood::Panic
        } else if red > 0 || yellow > 1 {
            Mood::Alert
        } else {
            Mood::Calm
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            Mood::Calm => "ШТАТНО",
            Mood::Alert => "НАСТОРОЖЕ",
            Mood::Panic => "ТРЕВОГА",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Level::*;

    #[test]
    fn mood_follows_levels() {
        assert_eq!(Mood::of([Green, Green, Green, Green]), Mood::Calm);
        assert_eq!(Mood::of([Yellow, Green, Green, Green]), Mood::Calm);
        assert_eq!(Mood::of([Yellow, Yellow, Green, Green]), Mood::Alert);
        assert_eq!(Mood::of([Red, Green, Green, Green]), Mood::Alert);
        assert_eq!(Mood::of([Red, Yellow, Red, Yellow]), Mood::Alert);
        assert_eq!(Mood::of([Black, Green, Green, Green]), Mood::Panic);
        assert_eq!(Mood::of([]), Mood::Calm);
    }
}
