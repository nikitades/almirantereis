use std::collections::HashMap;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use super::metric::{Level, Metric};

/// Level boundaries. For `above`, a value >= boundary reaches that level;
/// for `below`, a value < boundary does.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thresholds {
    pub yellow: f64,
    pub red: f64,
    pub black: f64,
}

impl Thresholds {
    fn level_above(&self, v: f64) -> Level {
        if v >= self.black {
            Level::Black
        } else if v >= self.red {
            Level::Red
        } else if v >= self.yellow {
            Level::Yellow
        } else {
            Level::Green
        }
    }

    fn level_below(&self, v: f64) -> Level {
        if v < self.black {
            Level::Black
        } else if v < self.red {
            Level::Red
        } else if v < self.yellow {
            Level::Yellow
        } else {
            Level::Green
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricConfig {
    /// Home Assistant entity id.
    pub entity: String,
    /// How far back past a threshold the value must go before the level drops.
    #[serde(default)]
    pub hysteresis: f64,
    #[serde(default)]
    pub above: Option<Thresholds>,
    #[serde(default)]
    pub below: Option<Thresholds>,
}

impl MetricConfig {
    fn level_with_margin(&self, v: f64, margin: f64) -> Level {
        let above = self
            .above
            .as_ref()
            .map_or(Level::Green, |t| t.level_above(v + margin));
        let below = self
            .below
            .as_ref()
            .map_or(Level::Green, |t| t.level_below(v - margin));
        above.max(below)
    }

    /// Level of a value on its own.
    pub fn level(&self, v: f64) -> Level {
        self.level_with_margin(v, 0.0)
    }

    /// Level given the previous one: rises immediately, drops only past the hysteresis margin.
    pub fn next_level(&self, prev: Level, v: f64) -> Level {
        let strict = self.level(v);
        if strict >= prev {
            strict
        } else {
            prev.min(self.level_with_margin(v, self.hysteresis))
        }
    }

    fn validate(&self) -> Result<()> {
        ensure!(!self.entity.trim().is_empty(), "entity is empty");
        ensure!(
            self.hysteresis.is_finite() && self.hysteresis >= 0.0,
            "hysteresis must be >= 0"
        );
        ensure!(
            self.above.is_some() || self.below.is_some(),
            "needs `above` and/or `below`"
        );
        if let Some(t) = &self.above {
            ensure!(
                t.yellow < t.red && t.red < t.black,
                "above: need yellow < red < black"
            );
        }
        if let Some(t) = &self.below {
            ensure!(
                t.yellow > t.red && t.red > t.black,
                "below: need yellow > red > black"
            );
        }
        if let (Some(a), Some(b)) = (&self.above, &self.below) {
            ensure!(
                b.yellow < a.yellow,
                "below.yellow must be less than above.yellow"
            );
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuietHours {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AirConfig {
    #[serde(with = "humantime_serde")]
    pub poll_interval: Duration,
    #[serde(with = "humantime_serde")]
    pub reminder_after: Duration,
    /// A level change counts only after it has held this long (filters short peaks and dips).
    #[serde(default, with = "humantime_serde")]
    pub confirm_after: Duration,
    pub timezone: chrono_tz::Tz,
    pub quiet_hours: QuietHours,
    pub metrics: HashMap<Metric, MetricConfig>,
    #[serde(default)]
    pub history: HistoryConfig,
    #[serde(default)]
    pub journal: JournalConfig,
}

/// Diagnostic journal of polls, level changes and notification decisions.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalConfig {
    #[serde(default = "default_journal_path")]
    pub path: String,
    /// Rotate when the file would grow past this.
    #[serde(default = "default_journal_size")]
    pub max_size_mb: u64,
    /// Rotated files to keep (`air.log.1` .. `air.log.<keep>`).
    #[serde(default = "default_journal_keep")]
    pub keep: usize,
}

impl Default for JournalConfig {
    fn default() -> Self {
        Self {
            path: default_journal_path(),
            max_size_mb: default_journal_size(),
            keep: default_journal_keep(),
        }
    }
}

fn default_journal_path() -> String {
    "data/logs/air.log".into()
}

fn default_journal_size() -> u64 {
    5
}

fn default_journal_keep() -> usize {
    5
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryConfig {
    /// SQLite file; relative paths are resolved from the working directory.
    #[serde(default = "default_history_path")]
    pub path: String,
    /// How long readings are kept.
    #[serde(default = "default_history_retention", with = "humantime_serde")]
    pub retention: Duration,
}

impl Default for HistoryConfig {
    fn default() -> Self {
        Self {
            path: default_history_path(),
            retention: default_history_retention(),
        }
    }
}

fn default_history_path() -> String {
    "data/history.sqlite".into()
}

fn default_history_retention() -> Duration {
    Duration::from_secs(30 * 24 * 3600)
}

impl AirConfig {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.poll_interval.is_zero(),
            "air.poll_interval must be > 0"
        );
        ensure!(
            !self.reminder_after.is_zero(),
            "air.reminder_after must be > 0"
        );
        self.quiet_minutes()?;
        ensure!(
            self.history.retention >= Duration::from_secs(24 * 3600),
            "air.history.retention must be at least 24h"
        );
        for m in Metric::ALL {
            let Some(mc) = self.metrics.get(&m) else {
                bail!("air.metrics.{} is missing", m.key());
            };
            mc.validate()
                .with_context(|| format!("air.metrics.{}", m.key()))?;
        }
        Ok(())
    }

    /// Config of a metric; `validate` guarantees every metric is present.
    pub fn metric(&self, m: Metric) -> &MetricConfig {
        &self.metrics[&m]
    }

    pub fn entities(&self) -> Vec<(Metric, String)> {
        Metric::ALL
            .into_iter()
            .map(|m| (m, self.metric(m).entity.clone()))
            .collect()
    }

    /// Quiet hours as minutes since local midnight: [from, to).
    pub(crate) fn quiet_minutes(&self) -> Result<(u32, u32)> {
        let from = parse_hhmm(&self.quiet_hours.from).context("air.quiet_hours.from")?;
        let to = parse_hhmm(&self.quiet_hours.to).context("air.quiet_hours.to")?;
        Ok((from, to))
    }
}

fn parse_hhmm(s: &str) -> Result<u32> {
    let (h, m) = s
        .split_once(':')
        .with_context(|| format!("{s:?} is not HH:MM"))?;
    let h: u32 = h.parse().with_context(|| format!("{s:?} is not HH:MM"))?;
    let m: u32 = m.parse().with_context(|| format!("{s:?} is not HH:MM"))?;
    ensure!(h < 24 && m < 60, "{s:?} is not a valid time");
    Ok(h * 60 + m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn co2() -> MetricConfig {
        MetricConfig {
            entity: "sensor.co2".into(),
            hysteresis: 50.0,
            above: Some(Thresholds {
                yellow: 800.0,
                red: 1200.0,
                black: 2000.0,
            }),
            below: None,
        }
    }

    #[test]
    fn hysteresis_holds_level_near_threshold() {
        let c = co2();
        assert_eq!(c.next_level(Level::Yellow, 790.0), Level::Yellow);
        assert_eq!(c.next_level(Level::Yellow, 749.0), Level::Green);
        assert_eq!(c.next_level(Level::Red, 1160.0), Level::Red);
        assert_eq!(c.next_level(Level::Red, 1100.0), Level::Yellow);
        assert_eq!(c.next_level(Level::Green, 2100.0), Level::Black);
    }

    #[test]
    fn parses_hhmm() {
        assert_eq!(parse_hhmm("08:30").unwrap(), 510);
        assert!(parse_hhmm("24:00").is_err());
        assert!(parse_hhmm("8").is_err());
    }
}
