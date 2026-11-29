//! Air quality module: polls the sensor, classifies readings into traffic-light levels,
//! posts notifications and answers /now.

mod config;
mod message;
mod metric;
mod module;

pub use config::{AirConfig, MetricConfig, QuietHours, Thresholds};
pub use message::ADVICE;
pub use metric::{Level, Metric, Reading};
pub use module::{AirModule, Source};
