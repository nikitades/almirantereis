use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use anyhow::{Result, bail};
use async_trait::async_trait;
use chrono::{DateTime, Timelike, Utc};

use super::chart;
use super::config::AirConfig;
use super::history::History;
use super::message::{self, MORNING_REASON};
use super::metric::{Level, Metric, Reading};
use crate::bot::{CommandInfo, Module, Poster, Reply};
use crate::clock::Clock;

/// Where readings come from (Home Assistant in production).
#[async_trait]
pub trait Source: Send + Sync {
    async fn read(&self) -> Result<Reading>;
}

#[derive(Default)]
struct State {
    levels: HashMap<Metric, Level>,
    /// When the reminder countdown started; `None` while everything is green.
    timer_start: Option<DateTime<Utc>>,
    /// A notification was held back by quiet hours.
    pending: bool,
}

pub struct AirModule {
    cfg: AirConfig,
    quiet_from: u32,
    quiet_to: u32,
    source: Arc<dyn Source>,
    clock: Arc<dyn Clock>,
    history: Arc<History>,
    state: Mutex<State>,
    /// Picture style for the next /now; styles take turns.
    next_style: AtomicUsize,
}

/// How far back the /now chart looks.
pub const HISTORY_WINDOW: chrono::TimeDelta = chrono::TimeDelta::hours(24);

impl AirModule {
    pub fn new(
        cfg: AirConfig,
        source: Arc<dyn Source>,
        clock: Arc<dyn Clock>,
        history: Arc<History>,
    ) -> Result<Self> {
        cfg.validate()?;
        let (quiet_from, quiet_to) = cfg.quiet_minutes()?;
        Ok(Self {
            cfg,
            quiet_from,
            quiet_to,
            source,
            clock,
            history,
            state: Mutex::default(),
            next_style: AtomicUsize::new(0),
        })
    }

    /// One poll: read the sensor, update levels, post a notification if one is due.
    pub async fn tick(&self, poster: &Poster) -> Result<()> {
        let reading = self.source.read().await?;
        let now = self.clock.now();
        if let Err(e) = self.history.record(now, &reading) {
            log::warn!("air: storing reading failed: {e:#}");
        }
        if let Some(text) = self.decide(&reading, now) {
            poster.reply(self.with_chart(text, now).await).await?;
        }
        Ok(())
    }

    /// Every message goes out as the caption of the 24-hour chart (styles take turns);
    /// plain text only when nothing is stored yet or the chart can't be drawn.
    async fn with_chart(&self, text: String, now: DateTime<Utc>) -> Reply {
        let from = now - HISTORY_WINDOW;
        let series = match self.history.since(from) {
            Ok(s) if !s.values().all(Vec::is_empty) => s,
            Ok(_) => return Reply::Text(text),
            Err(e) => {
                log::warn!("air: reading history failed: {e:#}");
                return Reply::Text(text);
            }
        };
        let style = self.next_style.fetch_add(1, Ordering::Relaxed);
        let cfg = self.cfg.clone();
        let png =
            tokio::task::spawn_blocking(move || chart::render(&cfg, &series, from, now, style))
                .await;
        match png {
            Ok(Ok(png)) => Reply::Photo { png, caption: text },
            Ok(Err(e)) => {
                log::warn!("air: drawing chart failed: {e:#}");
                Reply::Text(text)
            }
            Err(e) => {
                log::warn!("air: drawing chart failed: {e}");
                Reply::Text(text)
            }
        }
    }

    fn is_quiet(&self, now: DateTime<Utc>) -> bool {
        let local = now.with_timezone(&self.cfg.timezone);
        let m = local.hour() * 60 + local.minute();
        let (from, to) = (self.quiet_from, self.quiet_to);
        if from < to {
            (from..to).contains(&m)
        } else if from > to {
            m >= from || m < to
        } else {
            false
        }
    }

    fn local_time(&self, now: DateTime<Utc>) -> String {
        now.with_timezone(&self.cfg.timezone)
            .format("%H:%M")
            .to_string()
    }

    fn decide(&self, reading: &Reading, now: DateTime<Utc>) -> Option<String> {
        let mut st = self.state.lock().unwrap();

        let mut worsened = Vec::new();
        let mut worst = Level::Green;
        for m in Metric::ALL {
            let prev = st.levels.get(&m).copied().unwrap_or_default();
            let cur = match reading.get(&m) {
                Some(&v) => self.cfg.metric(m).next_level(prev, v),
                None => prev,
            };
            if cur > prev {
                worsened.push(message::worsened_reason(m, prev, cur));
            }
            st.levels.insert(m, cur);
            worst = worst.max(cur);
        }

        let quiet = self.is_quiet(now);
        let reason = if worst == Level::Green {
            st.timer_start = None;
            st.pending = false;
            None
        } else if quiet {
            st.timer_start.get_or_insert(now);
            st.pending |= !worsened.is_empty();
            None
        } else if !worsened.is_empty() {
            Some(worsened.join("\n"))
        } else if st.pending {
            Some(MORNING_REASON.to_string())
        } else {
            let start = *st.timer_start.get_or_insert(now);
            let elapsed = (now - start).to_std().unwrap_or_default();
            (elapsed >= self.cfg.reminder_after)
                .then(|| message::reminder_reason(self.cfg.reminder_after))
        };

        let reason = reason?;
        st.timer_start = Some(now);
        st.pending = false;
        Some(message::notification(
            &self.cfg,
            reading,
            &reason,
            &self.local_time(now),
        ))
    }
}

#[async_trait]
impl Module for AirModule {
    fn name(&self) -> &'static str {
        "air"
    }

    fn commands(&self) -> Vec<CommandInfo> {
        vec![CommandInfo {
            name: "now",
            description: "📊 Измерения и график за 24 часа",
        }]
    }

    async fn handle_command(&self, name: &str) -> Result<Reply> {
        match name {
            "now" => {
                let reading = self.source.read().await?;
                let now = self.clock.now();
                let caption = message::measurements(&self.cfg, &reading, &self.local_time(now));
                Ok(self.with_chart(caption, now).await)
            }
            _ => bail!("air: unknown command /{name}"),
        }
    }

    async fn run(&self, poster: Poster) -> Result<()> {
        let mut interval = tokio::time::interval(self.cfg.poll_interval);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            if let Err(e) = self.tick(&poster).await {
                log::warn!("air: poll failed: {e:#}");
            }
        }
    }
}
