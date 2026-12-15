use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use anyhow::{Result, bail};
use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Timelike, Utc};
use serde_json::json;

use super::chart;
use super::config::AirConfig;
use super::history::History;
use super::journal::Journal;
use super::message::{self, MORNING_REASON};
use super::metric::{Level, Metric, Reading};
use crate::bot::{CommandInfo, Module, Poster, Reply};
use crate::clock::Clock;

/// Where readings come from (Home Assistant in production).
#[async_trait]
pub trait Source: Send + Sync {
    async fn read(&self) -> Result<Reading>;
}

/// One metric's level, changed only once a new level has held for `confirm_after`.
#[derive(Default)]
struct Track {
    level: Level,
    /// For each level above the current one: since when readings have stayed at or above it;
    /// for each level below: since when they have stayed at or below it.
    since: [Option<DateTime<Utc>>; 4],
}

impl Track {
    fn update(&mut self, raw: Level, now: DateTime<Utc>, hold: TimeDelta) {
        let held = |since: Option<DateTime<Utc>>| since.is_some_and(|t| now - t >= hold);
        for (i, l) in Level::ALL.into_iter().enumerate() {
            let on = (l > self.level && raw >= l) || (l < self.level && raw <= l);
            self.since[i] = if on {
                self.since[i].or(Some(now))
            } else {
                None
            };
        }
        // Worse first, as far as it has held; otherwise better, as far as it has held.
        let up = Level::ALL
            .into_iter()
            .enumerate()
            .filter(|&(i, l)| l > self.level && held(self.since[i]))
            .map(|(_, l)| l)
            .max();
        let down = Level::ALL
            .into_iter()
            .enumerate()
            .filter(|&(i, l)| l < self.level && held(self.since[i]))
            .map(|(_, l)| l)
            .min();
        if let Some(next) = up.or(down) {
            let rising = next > self.level;
            self.level = next;
            // Runs further in the same direction keep going; the rest mean something else now.
            for (i, l) in Level::ALL.into_iter().enumerate() {
                if (rising && l <= next) || (!rising && l >= next) {
                    self.since[i] = None;
                }
            }
        }
    }
}

impl Track {
    /// What the journal shows for one metric on one poll.
    fn diag(
        &self,
        value: Option<f64>,
        raw: Option<Level>,
        prev: Level,
        reported: Level,
    ) -> serde_json::Value {
        let since: serde_json::Map<String, serde_json::Value> = Level::ALL
            .into_iter()
            .zip(self.since)
            .filter_map(|(l, t)| Some((l.name().to_string(), stamp(t?).into())))
            .collect();
        json!({
            "value": value,
            "raw": raw.map(Level::name),
            "prev": prev.name(),
            "level": self.level.name(),
            "reported": reported.name(),
            "since": since,
        })
    }
}

#[derive(Default)]
struct State {
    tracks: HashMap<Metric, Track>,
    /// Levels as of the last notification.
    reported: HashMap<Metric, Level>,
    /// When the reminder countdown started; `None` while everything is green.
    timer_start: Option<DateTime<Utc>>,
    /// A worsening was held back by quiet hours.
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
    /// Picture templates of each mood in random order.
    styles: Mutex<[StyleBag; 3]>,
    journal: Option<Journal>,
}

/// Hands out the templates of one mood in random order: each one once before any repeats,
/// and never the same one twice in a row.
struct StyleBag {
    order: Vec<usize>,
    last: Option<usize>,
    rng: u64,
}

impl StyleBag {
    fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0x9e37_79b9, |d| d.as_nanos() as u64);
        Self {
            order: Vec::new(),
            last: None,
            rng: seed,
        }
    }

    /// splitmix64
    fn rand(&mut self) -> u64 {
        self.rng = self.rng.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn next(&mut self) -> usize {
        if self.order.is_empty() {
            self.order = (0..chart::PER_MOOD).collect();
            for i in (1..self.order.len()).rev() {
                let j = (self.rand() % (i as u64 + 1)) as usize;
                self.order.swap(i, j);
            }
            // Styles are popped from the end; don't start a round with the previous one.
            let n = self.order.len();
            if n > 1 && self.order.last() == self.last.as_ref() {
                self.order.swap(0, n - 1);
            }
        }
        let style = self.order.pop().unwrap_or(0);
        self.last = Some(style);
        style
    }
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
            styles: Mutex::new([StyleBag::new(), StyleBag::new(), StyleBag::new()]),
            journal: None,
        })
    }

    /// Writes every poll, level change and notification to a diagnostic journal.
    pub fn with_journal(mut self, journal: Journal) -> Self {
        self.journal = Some(journal);
        self
    }

    /// One poll: read the sensor, update levels, post a notification if one is due.
    pub async fn tick(&self, poster: &Poster) -> Result<()> {
        let reading = match self.source.read().await {
            Ok(r) => r,
            Err(e) => {
                self.journal(
                    self.clock.now(),
                    "READ_FAILED",
                    json!({ "error": format!("{e:#}") }),
                );
                return Err(e);
            }
        };
        let now = self.clock.now();
        if let Err(e) = self.history.record(now, &reading) {
            log::warn!("air: storing reading failed: {e:#}");
        }
        let Some(text) = self.decide(&reading, now) else {
            return Ok(());
        };
        let sent = poster
            .reply(self.with_chart(text, now, &reading).await)
            .await;
        if let Err(e) = &sent {
            self.journal(now, "SEND_FAILED", json!({ "error": format!("{e:#}") }));
        }
        sent
    }

    /// The dog's mood for a reading: calm, alert or panicking.
    fn mood(&self, reading: &Reading) -> chart::Mood {
        chart::Mood::of(reading.iter().map(|(&m, &v)| self.cfg.metric(m).level(v)))
    }

    /// Every message goes out as the caption of the 24-hour chart (templates of the reading's
    /// mood take turns); plain text only when nothing is stored yet or the chart can't be drawn.
    async fn with_chart(&self, text: String, now: DateTime<Utc>, reading: &Reading) -> Reply {
        let from = now - HISTORY_WINDOW;
        let series = match self.history.since(from) {
            Ok(s) if !s.values().all(Vec::is_empty) => s,
            Ok(_) => return Reply::Text(text),
            Err(e) => {
                log::warn!("air: reading history failed: {e:#}");
                return Reply::Text(text);
            }
        };
        let mood = self.mood(reading);
        let style = chart::style(mood, self.styles.lock().unwrap()[mood.index()].next());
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
        let hold = TimeDelta::from_std(self.cfg.confirm_after).unwrap_or(TimeDelta::MAX);

        let mut worsened = Vec::new();
        let mut improved = Vec::new();
        let mut big_improvement = false;
        let mut worst = Level::Green;
        let mut levels = HashMap::new();
        let mut diag = serde_json::Map::new();
        for m in Metric::ALL {
            let reported = st.reported.get(&m).copied().unwrap_or_default();
            let track = st.tracks.entry(m).or_default();
            let prev = track.level;
            let value = reading.get(&m).copied();
            let raw = value.map(|v| self.cfg.metric(m).next_level(prev, v));
            if let Some(raw) = raw {
                track.update(raw, now, hold);
            }
            let cur = track.level;
            diag.insert(m.key().into(), track.diag(value, raw, prev, reported));
            if cur != prev {
                self.journal(
                    now,
                    "LEVEL",
                    json!({ "metric": m.key(), "from": prev.name(), "to": cur.name(), "value": value }),
                );
            }
            if cur > prev {
                worsened.push(message::worsened_reason(m, prev, cur));
            }
            if cur < reported {
                improved.push(message::improved_reason(m, reported, cur));
                big_improvement |= reported as usize - cur as usize >= 2;
            }
            levels.insert(m, cur);
            worst = worst.max(cur);
        }

        let quiet = self.is_quiet(now);
        if worst == Level::Green {
            st.timer_start = None;
            st.pending = false;
        }
        let (decision, reason) = if quiet {
            if worst != Level::Green {
                st.timer_start.get_or_insert(now);
                st.pending |= !worsened.is_empty();
            }
            let held = !worsened.is_empty() || !improved.is_empty();
            (if held { "quiet:held" } else { "quiet" }, None)
        } else if worst == Level::Green {
            // Back to green after something was reported.
            if improved.is_empty() {
                ("none", None)
            } else {
                ("recovered", Some(improved.join("\n")))
            }
        } else if !worsened.is_empty() {
            ("worsened", Some(worsened.join("\n")))
        } else if st.pending {
            ("morning", Some(MORNING_REASON.to_string()))
        } else if big_improvement {
            ("improved", Some(improved.join("\n")))
        } else {
            let start = *st.timer_start.get_or_insert(now);
            let elapsed = (now - start).to_std().unwrap_or_default();
            if elapsed >= self.cfg.reminder_after {
                (
                    "reminder",
                    Some(message::reminder_reason(self.cfg.reminder_after)),
                )
            } else {
                ("none", None)
            }
        };

        self.journal(
            now,
            "POLL",
            json!({
                "local": self.local_time(now),
                "quiet": quiet,
                "metrics": diag,
                "timer_start": st.timer_start.map(stamp),
                "night_pending": st.pending,
                "decision": decision,
            }),
        );

        let reason = reason?;
        self.journal(
            now,
            "NOTIFY",
            json!({ "kind": decision, "reason": reason.replace("<b>", "").replace("</b>", "") }),
        );
        let time = self.local_time(now);
        let text = if decision == "recovered" {
            message::recovered(&self.cfg, reading, &reason, &time)
        } else {
            message::notification(&self.cfg, reading, &reason, &time)
        };
        st.timer_start = (worst != Level::Green).then_some(now);
        st.pending = false;
        st.reported = levels;
        Some(text)
    }

    fn journal(&self, now: DateTime<Utc>, event: &str, data: serde_json::Value) {
        if let Some(j) = &self.journal {
            j.write(now, event, data);
        }
    }
}

fn stamp(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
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
                Ok(self.with_chart(caption, now, &reading).await)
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

#[cfg(test)]
mod tests {
    use super::*;

    struct NoSource;

    #[async_trait]
    impl Source for NoSource {
        async fn read(&self) -> Result<Reading> {
            bail!("not used")
        }
    }

    #[test]
    fn journal_records_polls_level_changes_and_notifications() {
        let dir = std::env::temp_dir().join(format!("co2-module-journal-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut cfg = crate::config::Config::load("config.yaml.default")
            .unwrap()
            .air
            .unwrap();
        cfg.journal.path = dir.join("air.log").to_string_lossy().into_owned();
        let journal = Journal::open(&cfg.journal).unwrap();
        let history = Arc::new(History::open(":memory:", cfg.history.retention).unwrap());
        let air = AirModule::new(
            cfg,
            Arc::new(NoSource),
            Arc::new(crate::clock::SystemClock),
            history,
        )
        .unwrap()
        .with_journal(journal);

        // 10:00 Lisbon (UTC in winter): CO₂ goes yellow and holds for 5 minutes.
        let t0 = DateTime::parse_from_rfc3339("2026-11-30T10:00:00Z")
            .unwrap()
            .to_utc();
        let reading: Reading = [
            (Metric::Co2, 1100.0),
            (Metric::Pm25, 5.0),
            (Metric::Pm10, 10.0),
            (Metric::Humidity, 50.0),
        ]
        .into();
        let sent: Vec<bool> = (0..=5)
            .map(|i| air.decide(&reading, t0 + TimeDelta::minutes(i)).is_some())
            .collect();
        assert_eq!(sent, [false, false, false, false, false, true]);

        let log = std::fs::read_to_string(dir.join("air.log")).unwrap();
        let lines: Vec<&str> = log.lines().collect();
        assert_eq!(lines.iter().filter(|l| l.contains(" POLL {")).count(), 6);
        assert!(lines[0].starts_with("2026-11-30T10:00:00Z POLL {"));
        assert!(lines[0].contains(r#""co2":{"level":"green","prev":"green","raw":"yellow","reported":"green","since":{"yellow":"2026-11-30T10:00:00Z"},"value":1100.0}"#), "{}", lines[0]);
        assert!(lines[0].contains(r#""decision":"none""#));
        let tail = &lines[lines.len() - 3..];
        assert!(tail[0].starts_with("2026-11-30T10:05:00Z LEVEL"));
        assert!(tail[0].contains(r#""from":"green""#) && tail[0].contains(r#""to":"yellow""#));
        assert!(tail[1].contains(r#""decision":"worsened""#));
        assert!(
            tail[2].contains(r#"NOTIFY {"kind":"worsened","reason":"📈 CO₂: 🟢 → 🟡"}"#),
            "{}",
            tail[2]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn style_bag_shows_every_style_before_repeating_and_never_twice_in_a_row() {
        let mut bag = StyleBag::new();
        let mut prev = None;
        for _ in 0..20 {
            let mut seen = std::collections::HashSet::new();
            for _ in 0..chart::PER_MOOD {
                let s = bag.next();
                assert_ne!(Some(s), prev);
                prev = Some(s);
                seen.insert(s);
            }
            assert_eq!(seen.len(), chart::PER_MOOD);
        }
    }
}
