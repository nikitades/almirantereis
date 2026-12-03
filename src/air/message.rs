//! Telegram messages, formatted as HTML (sent with parse_mode=HTML).

use std::time::Duration;

use super::config::AirConfig;
use super::metric::{Level, Metric, Reading, UNKNOWN_EMOJI};

pub const ADVICE: &str = "💨 Стоит сделать интенсивное проветривание 10 минут";
pub const MORNING_REASON: &str = "🌅 Ночью показатели ухудшились";
const SEPARATOR: &str = "━━━━━━━━━━━━━━";

fn readings_block(cfg: &AirConfig, r: &Reading) -> String {
    Metric::ALL
        .into_iter()
        .map(|m| match r.get(&m) {
            Some(&v) => format!(
                "{} <b>{}</b> — {}",
                cfg.metric(m).level(v).emoji(),
                m.label(),
                m.format_value(v)
            ),
            None => format!("{UNKNOWN_EMOJI} <b>{}</b> — нет данных", m.label()),
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn footer(time: &str) -> String {
    format!("<i>🕒 {time}</i>")
}

/// The "measurements" message (/now). `time` is local HH:MM.
pub fn measurements(cfg: &AirConfig, r: &Reading, time: &str) -> String {
    format!(
        "📊 <b>Измерения</b>\n\n{}\n\n{}",
        readings_block(cfg, r),
        footer(time)
    )
}

/// The "notification" message (threshold crossed or reminder). `time` is local HH:MM.
pub fn notification(cfg: &AirConfig, r: &Reading, reason: &str, time: &str) -> String {
    format!(
        "🚨 <b>Уведомление</b>\n\n{reason}\n\n{SEPARATOR}\n\n{}\n\n{SEPARATOR}\n\n<b>{ADVICE}</b>\n\n{}",
        readings_block(cfg, r),
        footer(time)
    )
}

/// "Everything is green again": no ventilation advice.
pub fn recovered(cfg: &AirConfig, r: &Reading, reason: &str, time: &str) -> String {
    format!(
        "✅ <b>Воздух в норме</b>\n\n{reason}\n\n{SEPARATOR}\n\n{}\n\n{SEPARATOR}\n\n{}",
        readings_block(cfg, r),
        footer(time)
    )
}

pub fn improved_reason(m: Metric, from: Level, to: Level) -> String {
    format!("📉 <b>{}</b>: {} → {}", m.label(), from.emoji(), to.emoji())
}

pub fn worsened_reason(m: Metric, from: Level, to: Level) -> String {
    format!("📈 <b>{}</b>: {} → {}", m.label(), from.emoji(), to.emoji())
}

pub fn reminder_reason(after: Duration) -> String {
    let secs = after.as_secs();
    let span = if secs.is_multiple_of(3600) {
        format!("{} ч", secs / 3600)
    } else {
        format!("{} мин", secs / 60)
    };
    format!("⏰ Не в норме уже {span}")
}
