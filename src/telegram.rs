//! Minimal Telegram Bot API client: long polling, sendMessage, getMe, setMyCommands.

use std::future::Future;
use std::time::Duration;

use anyhow::{Result, anyhow};
use async_trait::async_trait;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::bot::{CommandInfo, Sender};

const LONG_POLL_SECS: u64 = 50;

pub struct TelegramClient {
    client: reqwest::Client,
    base: String,
}

#[derive(Deserialize)]
struct ApiResponse<T> {
    ok: bool,
    result: Option<T>,
    description: Option<String>,
}

#[derive(Deserialize)]
pub struct User {
    pub username: Option<String>,
}

#[derive(Deserialize)]
struct Update {
    update_id: i64,
    message: Option<Message>,
    channel_post: Option<Message>,
}

#[derive(Deserialize)]
struct Message {
    chat: Chat,
    text: Option<String>,
}

#[derive(Deserialize)]
struct Chat {
    id: i64,
}

impl TelegramClient {
    pub fn new(token: &str) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(LONG_POLL_SECS + 20))
            .build()?;
        Ok(Self {
            client,
            base: format!("https://api.telegram.org/bot{token}"),
        })
    }

    async fn call<T: DeserializeOwned>(&self, method: &str, body: Value) -> Result<T> {
        let req = self
            .client
            .post(format!("{}/{method}", self.base))
            .json(&body);
        self.execute(method, req).await
    }

    async fn execute<T: DeserializeOwned>(
        &self,
        method: &str,
        req: reqwest::RequestBuilder,
    ) -> Result<T> {
        // The URL contains the token: strip it from errors so it never reaches logs.
        let resp: ApiResponse<T> = req
            .send()
            .await
            .map_err(|e| anyhow!("telegram {method}: {}", e.without_url()))?
            .json()
            .await
            .map_err(|e| anyhow!("telegram {method}: {}", e.without_url()))?;
        match (resp.ok, resp.result) {
            (true, Some(r)) => Ok(r),
            _ => Err(anyhow!(
                "telegram {method}: {}",
                resp.description.unwrap_or_else(|| "unknown error".into())
            )),
        }
    }

    pub async fn get_me(&self) -> Result<User> {
        self.call("getMe", json!({})).await
    }

    pub async fn set_my_commands(&self, commands: &[CommandInfo]) -> Result<()> {
        let cmds: Vec<Value> = commands
            .iter()
            .map(|c| json!({"command": c.name, "description": c.description}))
            .collect();
        self.call::<bool>("setMyCommands", json!({ "commands": cmds }))
            .await
            .map(|_| ())
    }

    /// Long-polls for messages and channel posts forever, passing (chat id, text) to `handle`.
    pub async fn poll_updates<F, Fut>(&self, handle: F)
    where
        F: Fn(i64, String) -> Fut,
        Fut: Future<Output = ()>,
    {
        let mut offset = 0i64;
        loop {
            let body = json!({
                "offset": offset,
                "timeout": LONG_POLL_SECS,
                "allowed_updates": ["message", "channel_post"],
            });
            let updates: Vec<Update> = match self.call("getUpdates", body).await {
                Ok(u) => u,
                Err(e) => {
                    log::warn!("{e:#}");
                    tokio::time::sleep(Duration::from_secs(5)).await;
                    continue;
                }
            };
            for u in updates {
                offset = offset.max(u.update_id + 1);
                if let Some(Message {
                    chat,
                    text: Some(text),
                }) = u.message.or(u.channel_post)
                {
                    handle(chat.id, text).await;
                }
            }
        }
    }
}

#[async_trait]
impl Sender for TelegramClient {
    async fn send(&self, chat_id: i64, text: &str) -> Result<()> {
        self.call::<Value>(
            "sendMessage",
            json!({"chat_id": chat_id, "text": text, "parse_mode": "HTML"}),
        )
        .await
        .map(|_| ())
    }

    async fn send_photo(&self, chat_id: i64, png: Vec<u8>, caption: &str) -> Result<()> {
        let photo = reqwest::multipart::Part::bytes(png)
            .file_name("history.png")
            .mime_str("image/png")
            .map_err(|e| anyhow!("telegram sendPhoto: {e}"))?;
        let form = reqwest::multipart::Form::new()
            .text("chat_id", chat_id.to_string())
            .text("caption", caption.to_string())
            .text("parse_mode", "HTML")
            .part("photo", photo);
        let req = self
            .client
            .post(format!("{}/sendPhoto", self.base))
            .multipart(form);
        self.execute::<Value>("sendPhoto", req).await.map(|_| ())
    }
}
