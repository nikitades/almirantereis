//! Renders the 24-hour history as a cyberpunk PNG: a themed header with a night-vision Malinois
//! (calm, alert or panicking, as the air goes),
//! then one panel per metric with zone bands drawn from the config thresholds.
//!
//! Pictures are composed as SVG and rasterised with resvg; fonts are embedded from `assets/fonts`.

mod dog;
mod meme;
mod mood;
mod props;
mod scene;
mod svg;
mod theme;

use std::sync::{Arc, OnceLock};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use resvg::{tiny_skia, usvg};

use super::config::{AirConfig, MetricConfig};
use super::history::Series;
use super::metric::Level;

/// Square, the largest side Telegram keeps without downscaling.
pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 1280;

pub use mood::Mood;

/// Picture styles: `PER_MOOD` for each mood, calm first, then alert, then panic.
pub const STYLES: usize = theme::COUNT;
pub const PER_MOOD: usize = theme::PER_MOOD;

/// Style number of the `i`-th template of a mood.
pub fn style(mood: Mood, i: usize) -> usize {
    mood.index() * PER_MOOD + i % PER_MOOD
}

/// A value band with one level: `lo <= v < hi` (bounds may be infinite).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Zone {
    pub lo: f64,
    pub hi: f64,
    pub level: Level,
}

/// Splits the whole value axis into level zones, straight from the metric's thresholds.
pub fn zones(mc: &MetricConfig) -> Vec<Zone> {
    let mut out = Vec::new();
    let green_lo = match &mc.below {
        Some(b) => {
            out.push(Zone {
                lo: f64::NEG_INFINITY,
                hi: b.black,
                level: Level::Black,
            });
            out.push(Zone {
                lo: b.black,
                hi: b.red,
                level: Level::Red,
            });
            out.push(Zone {
                lo: b.red,
                hi: b.yellow,
                level: Level::Yellow,
            });
            b.yellow
        }
        None => f64::NEG_INFINITY,
    };
    let green_hi = mc.above.as_ref().map_or(f64::INFINITY, |a| a.yellow);
    out.push(Zone {
        lo: green_lo,
        hi: green_hi,
        level: Level::Green,
    });
    if let Some(a) = &mc.above {
        out.push(Zone {
            lo: a.yellow,
            hi: a.red,
            level: Level::Yellow,
        });
        out.push(Zone {
            lo: a.red,
            hi: a.black,
            level: Level::Red,
        });
        out.push(Zone {
            lo: a.black,
            hi: f64::INFINITY,
            level: Level::Black,
        });
    }
    out
}

/// Y range covering the data and the nearest (yellow) thresholds, so the green band is always visible.
pub fn y_range(mc: &MetricConfig, values: &[f64]) -> (f64, f64) {
    let (mut lo, mut hi) = values
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| {
            (lo.min(v), hi.max(v))
        });
    if let Some(a) = &mc.above {
        hi = hi.max(a.yellow);
        lo = lo.min(a.yellow);
    }
    if let Some(b) = &mc.below {
        lo = lo.min(b.yellow);
        hi = hi.max(b.yellow);
    }
    let pad = ((hi - lo) * 0.08).max(0.5);
    ((lo - pad).max(0.0), hi + pad)
}

/// Renders the history between `from` and `to` as a PNG in picture style `style` (wraps around).
pub fn render(
    cfg: &AirConfig,
    series: &Series,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    style: usize,
) -> Result<Vec<u8>> {
    let doc = svg::document(cfg, series, from, to, &theme::Theme::new(style))?;
    rasterize(&doc)
}

fn fonts() -> Arc<usvg::fontdb::Database> {
    static DB: OnceLock<Arc<usvg::fontdb::Database>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = usvg::fontdb::Database::new();
        for data in [
            &include_bytes!("../../../assets/fonts/RussoOne-Regular.ttf")[..],
            &include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf")[..],
            &include_bytes!("../../../assets/fonts/JetBrainsMono-Bold.ttf")[..],
            &include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf")[..],
            &include_bytes!("../../../assets/fonts/NotoSans-Bold.ttf")[..],
        ] {
            db.load_font_data(data.to_vec());
        }
        db.set_sans_serif_family("Noto Sans");
        db.set_monospace_family("JetBrains Mono");
        Arc::new(db)
    })
    .clone()
}

fn rasterize(doc: &str) -> Result<Vec<u8>> {
    let opt = usvg::Options {
        font_family: "Noto Sans".into(),
        fontdb: fonts(),
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_str(doc, &opt).context("parsing chart svg")?;
    let mut pixmap = tiny_skia::Pixmap::new(WIDTH, HEIGHT).context("allocating chart pixmap")?;
    resvg::render(&tree, tiny_skia::Transform::default(), &mut pixmap.as_mut());
    pixmap.encode_png().context("encoding chart png")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::air::history::Point;
    use crate::air::metric::Metric;
    use crate::config::Config;

    fn cfg() -> AirConfig {
        Config::load("config.yaml.default").unwrap().air.unwrap()
    }

    #[test]
    fn zones_follow_config_thresholds() {
        let cfg = cfg();
        let hum = cfg.metric(Metric::Humidity);
        let z = zones(hum);
        let b = hum.below.as_ref().unwrap();
        let a = hum.above.as_ref().unwrap();
        let levels: Vec<Level> = z.iter().map(|z| z.level).collect();
        use Level::*;
        assert_eq!(levels, vec![Black, Red, Yellow, Green, Yellow, Red, Black]);
        assert_eq!((z[3].lo, z[3].hi), (b.yellow, a.yellow));
        assert_eq!((z[5].lo, z[5].hi), (a.red, a.black));
        // Every zone agrees with how values are classified.
        for zone in &z {
            for v in [zone.lo, (zone.lo + zone.hi) / 2.0] {
                if v.is_finite() {
                    assert_eq!(hum.level(v), zone.level, "value {v}");
                }
            }
        }
        let co2 = zones(cfg.metric(Metric::Co2));
        assert_eq!(co2.len(), 4);
        assert_eq!(co2[0].lo, f64::NEG_INFINITY);
    }

    #[test]
    fn y_range_includes_data_and_first_threshold() {
        let cfg = cfg();
        let co2 = cfg.metric(Metric::Co2);
        let yellow = co2.above.as_ref().unwrap().yellow;
        let (lo, hi) = y_range(co2, &[500.0, 700.0]);
        assert!(lo < 500.0 && hi > yellow);
        let (lo, hi) = y_range(co2, &[400.0, 2500.0]);
        assert!(lo < 400.0 && hi > 2500.0);
    }

    /// Renders every style; `SAMPLE_DIR=/src/data cargo test --lib renders_png` saves them to look at.
    #[test]
    fn renders_png() {
        let cfg = cfg();
        let to = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        let from = to - chrono::Duration::hours(24);
        let mut series = Series::new();
        for i in 1..=1440i64 {
            if (600..660).contains(&i) {
                continue; // a gap
            }
            let at = from + chrono::Duration::minutes(i);
            let t = i as f64 / 1440.0 * std::f64::consts::TAU;
            let bump = if (900..1000).contains(&i) { 900.0 } else { 0.0 };
            let mut add = |m, v| series.entry(m).or_default().push(Point { at, value: v });
            add(Metric::Co2, 850.0 + 350.0 * t.sin() + bump);
            add(Metric::Pm25, 9.0 + 6.0 * (t * 2.0).cos());
            add(Metric::Pm10, 14.0 + 5.0 * (t * 3.0).sin());
            add(Metric::Humidity, 62.0 + 9.0 * t.cos());
        }
        let dir = std::env::var("SAMPLE_DIR").ok();
        let mut seen = Vec::new();
        for style in 0..STYLES {
            let png = render(&cfg, &series, from, to, style).unwrap();
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            assert!(!seen.contains(&png), "style {style} repeats another one");
            if let Some(dir) = &dir {
                std::fs::write(format!("{dir}/style-{style:03}.png"), &png).unwrap();
            }
            seen.push(png);
        }
        // An empty history and a sparse one still render.
        render(&cfg, &Series::new(), from, to, 0).unwrap();
        let mut sparse = Series::new();
        sparse.entry(Metric::Co2).or_default().push(Point {
            at: to,
            value: 600.0,
        });
        let png = render(&cfg, &sparse, from, to, 1).unwrap();
        if let Some(dir) = &dir {
            std::fs::write(format!("{dir}/sparse.png"), &png).unwrap();
        }
    }
}
