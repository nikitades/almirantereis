use std::collections::HashMap;
use std::str::FromStr;

use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Metric {
    Co2,
    Pm25,
    Pm10,
    Humidity,
}

impl Metric {
    /// All metrics in display order.
    pub const ALL: [Metric; 4] = [Metric::Co2, Metric::Pm25, Metric::Pm10, Metric::Humidity];

    pub fn key(self) -> &'static str {
        match self {
            Metric::Co2 => "co2",
            Metric::Pm25 => "pm25",
            Metric::Pm10 => "pm10",
            Metric::Humidity => "humidity",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Metric::Co2 => "CO₂",
            Metric::Pm25 => "PM2.5",
            Metric::Pm10 => "PM10",
            Metric::Humidity => "Влажность",
        }
    }

    pub fn unit(self) -> &'static str {
        match self {
            Metric::Co2 => "ppm",
            Metric::Pm25 | Metric::Pm10 => "µg/m³",
            Metric::Humidity => "%",
        }
    }

    /// The number alone, rounded for display.
    pub fn format_number(self, v: f64) -> String {
        match self {
            Metric::Co2 => format!("{v:.0}"),
            Metric::Pm25 | Metric::Pm10 | Metric::Humidity => trim_one_decimal(v),
        }
    }

    pub fn format_value(self, v: f64) -> String {
        format!("{} {}", self.format_number(v), self.unit())
    }
}

impl FromStr for Metric {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Metric::ALL
            .into_iter()
            .find(|m| m.key() == s)
            .ok_or_else(|| format!("unknown metric {s:?}"))
    }
}

fn trim_one_decimal(v: f64) -> String {
    let s = format!("{v:.1}");
    match s.strip_suffix(".0") {
        Some(t) => t.to_string(),
        None => s,
    }
}

/// One sample; a metric missing from the map is unavailable.
pub type Reading = HashMap<Metric, f64>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Level {
    #[default]
    Green,
    Yellow,
    Red,
    Black,
}

impl Level {
    pub const ALL: [Level; 4] = [Level::Green, Level::Yellow, Level::Red, Level::Black];

    pub fn name(self) -> &'static str {
        match self {
            Level::Green => "green",
            Level::Yellow => "yellow",
            Level::Red => "red",
            Level::Black => "black",
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Level::Green => "🟢",
            Level::Yellow => "🟡",
            Level::Red => "🔴",
            Level::Black => "⚫",
        }
    }
}

pub const UNKNOWN_EMOJI: &str = "⚪";
