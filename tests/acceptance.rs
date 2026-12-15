//! Binds `specs/*.feature` to the real bot core + air module with fake sensor, clock and chat.

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Result, bail};
use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use co2_aware::air::{AirConfig, AirModule, History, Metric, Reading, Source};
use co2_aware::bot::{Bot, Module, Sender};
use co2_aware::clock::Clock;
use co2_aware::config::Config;
use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};

const CHAT: i64 = 100;
const USERNAME: &str = "co2_aware_bot";

#[derive(Default)]
struct FakeSource {
    reading: Mutex<Reading>,
    unreachable: Mutex<bool>,
}

#[async_trait]
impl Source for FakeSource {
    async fn read(&self) -> Result<Reading> {
        if *self.unreachable.lock().unwrap() {
            bail!("sensor unreachable");
        }
        Ok(self.reading.lock().unwrap().clone())
    }
}

struct FakeClock(Mutex<DateTime<Utc>>);

impl Clock for FakeClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// One posted item: text, or a picture with its caption.
#[derive(Debug, Clone)]
struct Sent {
    chat: i64,
    text: String,
    picture: Option<Vec<u8>>,
}

#[derive(Default)]
struct FakeChat(Mutex<Vec<Sent>>);

#[async_trait]
impl Sender for FakeChat {
    async fn send(&self, chat_id: i64, text: &str) -> Result<()> {
        self.0.lock().unwrap().push(Sent {
            chat: chat_id,
            text: text.to_string(),
            picture: None,
        });
        Ok(())
    }

    async fn send_photo(&self, chat_id: i64, png: Vec<u8>, caption: &str) -> Result<()> {
        self.0.lock().unwrap().push(Sent {
            chat: chat_id,
            text: caption.to_string(),
            picture: Some(png),
        });
        Ok(())
    }
}

#[derive(World)]
#[world(init = Self::new)]
struct AirWorld {
    cfg: AirConfig,
    source: Arc<FakeSource>,
    clock: Arc<FakeClock>,
    chat: Arc<FakeChat>,
    air: Arc<AirModule>,
    bot: Bot,
    /// Pictures from earlier steps, kept when their messages are cleared.
    archive: Vec<Vec<u8>>,
}

impl fmt::Debug for AirWorld {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AirWorld")
            .field("messages", &self.messages())
            .finish()
    }
}

fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

fn lisbon(h: u32, m: u32) -> DateTime<Utc> {
    chrono_tz::Europe::Lisbon
        .with_ymd_and_hms(2026, 11, 30, h, m, 0)
        .single()
        .unwrap()
        .with_timezone(&Utc)
}

fn duration(n: u64, unit: &str) -> Duration {
    if unit.starts_with("hour") {
        Duration::from_secs(n * 3600)
    } else {
        Duration::from_secs(n * 60)
    }
}

impl AirWorld {
    fn new() -> Self {
        let cfg = Config::load("config.yaml.default")
            .expect("config.yaml.default")
            .air
            .expect("air section");
        let source = Arc::new(FakeSource::default());
        let clock = Arc::new(FakeClock(Mutex::new(lisbon(10, 0))));
        let chat = Arc::new(FakeChat::default());
        let history = Arc::new(History::open(":memory:", cfg.history.retention).unwrap());
        let air =
            Arc::new(AirModule::new(cfg.clone(), source.clone(), clock.clone(), history).unwrap());
        let bot = Bot::new(
            CHAT,
            USERNAME,
            chat.clone(),
            vec![air.clone() as Arc<dyn Module>],
        )
        .unwrap();
        Self {
            cfg,
            source,
            clock,
            chat,
            air,
            bot,
            archive: Vec::new(),
        }
    }

    fn clear(&mut self) {
        let sent = std::mem::take(&mut *self.chat.0.lock().unwrap());
        self.archive
            .extend(sent.into_iter().filter_map(|s| s.picture));
    }

    async fn poll(&self) {
        // Poll errors (unreachable sensor) are logged in production; here they just mean "no message".
        let _ = self.air.tick(&self.bot.poster()).await;
    }

    async fn advance(&self, d: Duration) {
        let step = self.cfg.poll_interval;
        let mut elapsed = Duration::ZERO;
        while elapsed < d {
            *self.clock.0.lock().unwrap() += chrono::Duration::from_std(step).unwrap();
            elapsed += step;
            self.poll().await;
        }
    }

    /// Messages as the reader sees them: HTML tags stripped.
    fn messages(&self) -> Vec<(i64, String)> {
        let msgs = self.chat.0.lock().unwrap().clone();
        msgs.into_iter()
            .map(|s| (s.chat, strip_tags(&s.text)))
            .collect()
    }

    fn sent(&self) -> Vec<Sent> {
        self.chat.0.lock().unwrap().clone()
    }

    fn last(&self) -> String {
        self.messages().pop().expect("no message was sent").1
    }
}

// --- Given: setup; actions here don't count towards "the chat receives" ---

#[given(regex = r"^it is (\d{2}):(\d{2}) in Lisbon$")]
async fn it_is(w: &mut AirWorld, h: u32, m: u32) {
    *w.clock.0.lock().unwrap() = lisbon(h, m);
}

#[given(regex = r"^the sensor reads (.+)$")]
async fn sensor_reads(w: &mut AirWorld, spec: String) {
    *w.source.unreachable.lock().unwrap() = false;
    let mut reading = w.source.reading.lock().unwrap();
    for pair in spec.split_whitespace() {
        let (k, v) = pair.split_once('=').expect("metric=value");
        let metric: Metric = k.parse().unwrap();
        if v == "unavailable" {
            reading.remove(&metric);
        } else {
            reading.insert(metric, v.parse().unwrap());
        }
    }
}

#[given(regex = r#"^the chat has sent "([^"]*)" (\d+) times$"#)]
async fn chat_has_sent(w: &mut AirWorld, text: String, n: usize) {
    for _ in 0..n {
        w.bot.handle_message(CHAT, &text).await.unwrap();
    }
    w.clear();
}

#[given("the sensor is unreachable")]
async fn sensor_unreachable(w: &mut AirWorld) {
    *w.source.unreachable.lock().unwrap() = true;
}

#[given("the bot has polled the sensor")]
async fn has_polled(w: &mut AirWorld) {
    w.poll().await;
    w.clear();
}

#[given(regex = r"^(\d+) (minutes?|hours?) (?:have|has) passed$")]
async fn have_passed(w: &mut AirWorld, n: u64, unit: String) {
    w.advance(duration(n, &unit)).await;
    w.clear();
}

#[given(regex = r"^the reading has held for (\d+) minutes?$")]
async fn has_held(w: &mut AirWorld, n: u64) {
    w.poll().await;
    w.advance(duration(n, "minutes")).await;
    w.clear();
}

// --- When: actions whose messages are checked ---

/// Polls now and then every poll interval for `n` minutes with the same reading.
#[when(regex = r"^the reading holds for (\d+) minutes?$")]
async fn holds(w: &mut AirWorld, n: u64) {
    w.clear();
    w.poll().await;
    w.advance(duration(n, "minutes")).await;
}

#[when("the bot polls the sensor")]
async fn polls(w: &mut AirWorld) {
    w.clear();
    w.poll().await;
}

#[when(regex = r"^(\d+) (minutes?|hours?) pass(?:es)?$")]
async fn time_passes(w: &mut AirWorld, n: u64, unit: String) {
    w.clear();
    w.advance(duration(n, &unit)).await;
}

#[when(regex = r#"^the chat sends "([^"]*)"$"#)]
async fn chat_sends(w: &mut AirWorld, text: String) {
    w.clear();
    w.bot.handle_message(CHAT, &text).await.unwrap();
}

#[when(regex = r#"^the chat sends "([^"]*)" (\d+) times$"#)]
async fn chat_sends_times(w: &mut AirWorld, text: String, n: usize) {
    w.clear();
    for _ in 0..n {
        w.bot.handle_message(CHAT, &text).await.unwrap();
    }
}

#[when(regex = r#"^chat (-?\d+) sends "([^"]*)"$"#)]
async fn other_chat_sends(w: &mut AirWorld, chat: i64, text: String) {
    w.clear();
    w.bot.handle_message(chat, &text).await.unwrap();
}

// --- Then ---

#[then("the chat receives no messages")]
async fn receives_none(w: &mut AirWorld) {
    let msgs = w.messages();
    assert!(msgs.is_empty(), "expected no messages, got {msgs:#?}");
}

#[then(regex = r"^the chat receives (\d+) messages?$")]
async fn receives_n(w: &mut AirWorld, n: usize) {
    let msgs = w.messages();
    assert_eq!(msgs.len(), n, "messages: {msgs:#?}");
    assert!(
        msgs.iter().all(|(chat, _)| *chat == CHAT),
        "sent outside the chat: {msgs:#?}"
    );
}

#[then(regex = r#"^the (?:message|caption) contains "([^"]*)"$"#)]
async fn message_contains(w: &mut AirWorld, needle: String) {
    let last = w.last();
    assert!(last.contains(&needle), "{needle:?} not in:\n{last}");
}

#[then(regex = r#"^the message does not contain "([^"]*)"$"#)]
async fn message_lacks(w: &mut AirWorld, needle: String) {
    let last = w.last();
    assert!(
        !last.contains(&needle),
        "{needle:?} unexpectedly in:\n{last}"
    );
}

#[then(regex = r"^the (?:message|caption) is:$")]
async fn message_is(w: &mut AirWorld, step: &Step) {
    let expected = step.docstring.as_deref().expect("docstring");
    assert_eq!(w.last().trim(), expected.trim());
}

#[then("the chat receives a picture")]
async fn receives_picture(w: &mut AirWorld) {
    let sent = w.sent();
    assert_eq!(sent.len(), 1, "messages: {:#?}", w.messages());
    assert_eq!(sent[0].chat, CHAT);
    let png = sent[0]
        .picture
        .as_ref()
        .expect("expected a picture, got text");
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n", "not a PNG");
}

#[then(regex = r"^the picture is (\d+)×(\d+) pixels$")]
async fn picture_size(w: &mut AirWorld, width: u32, height: u32) {
    let png = w.sent().pop().and_then(|s| s.picture).expect("no picture");
    let be = |i: usize| u32::from_be_bytes(png[i..i + 4].try_into().unwrap());
    assert_eq!((be(16), be(20)), (width, height));
}

#[then(regex = r"^the chat receives (\d+) pictures$")]
async fn receives_pictures(w: &mut AirWorld, n: usize) {
    let sent = w.sent();
    assert_eq!(sent.len(), n, "messages: {:#?}", w.messages());
    assert!(sent.iter().all(|s| s.chat == CHAT && s.picture.is_some()));
}

#[then("the message has no picture")]
async fn no_picture(w: &mut AirWorld) {
    let last = w.sent().pop().expect("no message was sent");
    assert!(last.picture.is_none(), "unexpected picture");
}

impl AirWorld {
    /// The n-th (1-based) picture sent by the latest action.
    fn picture(&self, n: usize) -> Vec<u8> {
        let pics: Vec<Vec<u8>> = self.sent().into_iter().filter_map(|s| s.picture).collect();
        pics.get(n - 1)
            .unwrap_or_else(|| panic!("no picture {n}, got {}", pics.len()))
            .clone()
    }
}

#[then(regex = r"^pictures ((?:\d+, )*\d+) and (\d+) are all different$")]
async fn pictures_differ(w: &mut AirWorld, list: String, last: usize) {
    let mut ns: Vec<usize> = list.split(", ").map(|n| n.parse().unwrap()).collect();
    ns.push(last);
    for (i, &a) in ns.iter().enumerate() {
        for &b in &ns[i + 1..] {
            assert_ne!(
                w.picture(a),
                w.picture(b),
                "pictures {a} and {b} are the same"
            );
        }
    }
}

#[then("all pictures are different")]
async fn all_pictures_differ(w: &mut AirWorld) {
    let pics: Vec<Vec<u8>> = w.sent().into_iter().filter_map(|s| s.picture).collect();
    let unique: std::collections::HashSet<&Vec<u8>> = pics.iter().collect();
    assert_eq!(unique.len(), pics.len(), "some pictures repeat");
}

#[then(regex = r"^all (\d+) pictures so far are different$")]
async fn all_so_far_differ(w: &mut AirWorld, n: usize) {
    let mut pics = w.archive.clone();
    pics.extend(w.sent().into_iter().filter_map(|s| s.picture));
    assert_eq!(pics.len(), n, "pictures so far");
    let unique: std::collections::HashSet<&Vec<u8>> = pics.iter().collect();
    assert_eq!(unique.len(), n, "some pictures repeat");
}

#[then(regex = r"^picture (\d+) is the same as picture (\d+)$")]
async fn pictures_same(w: &mut AirWorld, a: usize, b: usize) {
    assert!(w.picture(a) == w.picture(b), "pictures {a} and {b} differ");
}

#[tokio::main]
async fn main() {
    AirWorld::cucumber()
        .fail_on_skipped()
        .filter_run_and_exit("specs", |_, _, sc| !sc.tags.iter().any(|t| t == "wip"))
        .await;
}
