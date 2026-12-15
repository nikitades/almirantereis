//! Air quality module: polls the sensor, classifies readings into traffic-light levels,
//! posts notifications, stores history and answers /now with the measurements and a 24-hour chart.

mod chart;
mod config;
mod history;
mod journal;
mod message;
mod metric;
mod module;

pub use chart::{
    Mood, PER_MOOD as CHART_STYLES_PER_MOOD, STYLES as CHART_STYLES, Zone, render as render_chart,
    style as chart_style, zones,
};
pub use config::{AirConfig, HistoryConfig, JournalConfig, MetricConfig, QuietHours, Thresholds};
pub use history::{History, Point, Series};
pub use journal::Journal;
pub use message::ADVICE;
pub use metric::{Level, Metric, Reading};
pub use module::{AirModule, HISTORY_WINDOW, Source};
