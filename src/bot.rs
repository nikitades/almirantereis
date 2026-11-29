//! Bot core: routes chat commands to pluggable modules and lets modules post to the chat.

use std::collections::HashMap;
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use async_trait::async_trait;

#[derive(Debug, Clone)]
pub struct CommandInfo {
    pub name: &'static str,
    pub description: &'static str,
}

/// What a command answers with. Text and captions are Telegram HTML.
#[derive(Debug, Clone)]
pub enum Reply {
    Text(String),
    Photo { png: Vec<u8>, caption: String },
}

/// Delivers messages to a chat (Telegram in production, a recorder in tests).
#[async_trait]
pub trait Sender: Send + Sync {
    async fn send(&self, chat_id: i64, text: &str) -> Result<()>;
    async fn send_photo(&self, chat_id: i64, png: Vec<u8>, caption: &str) -> Result<()>;
}

/// Handle a module uses to post into the bot's chat.
#[derive(Clone)]
pub struct Poster {
    chat_id: i64,
    sender: Arc<dyn Sender>,
}

impl Poster {
    pub async fn post(&self, text: &str) -> Result<()> {
        self.sender.send(self.chat_id, text).await
    }

    pub async fn reply(&self, reply: Reply) -> Result<()> {
        match reply {
            Reply::Text(text) => self.post(&text).await,
            Reply::Photo { png, caption } => {
                self.sender.send_photo(self.chat_id, png, &caption).await
            }
        }
    }
}

/// A feature plugged into the bot.
#[async_trait]
pub trait Module: Send + Sync {
    fn name(&self) -> &'static str;
    fn commands(&self) -> Vec<CommandInfo>;
    async fn handle_command(&self, name: &str) -> Result<Reply>;
    /// Background work; runs for the bot's lifetime.
    async fn run(&self, poster: Poster) -> Result<()>;
}

pub struct Bot {
    chat_id: i64,
    username: String,
    poster: Poster,
    modules: Vec<Arc<dyn Module>>,
    routes: HashMap<&'static str, usize>,
    commands: Vec<CommandInfo>,
}

impl Bot {
    pub fn new(
        chat_id: i64,
        username: impl Into<String>,
        sender: Arc<dyn Sender>,
        modules: Vec<Arc<dyn Module>>,
    ) -> Result<Self> {
        let mut routes = HashMap::new();
        let mut commands = Vec::new();
        for (i, module) in modules.iter().enumerate() {
            for cmd in module.commands() {
                if routes.insert(cmd.name, i).is_some() {
                    bail!(
                        "command /{} is registered by more than one module",
                        cmd.name
                    );
                }
                commands.push(cmd);
            }
        }
        Ok(Self {
            chat_id,
            username: username.into(),
            poster: Poster { chat_id, sender },
            modules,
            routes,
            commands,
        })
    }

    pub fn commands(&self) -> &[CommandInfo] {
        &self.commands
    }

    pub fn poster(&self) -> Poster {
        self.poster.clone()
    }

    /// Handles an incoming chat message; anything outside the configured chat is ignored.
    pub async fn handle_message(&self, chat_id: i64, text: &str) -> Result<()> {
        if chat_id != self.chat_id {
            return Ok(());
        }
        let Some(name) = parse_command(text, &self.username) else {
            return Ok(());
        };
        let Some(&idx) = self.routes.get(name.as_str()) else {
            return Ok(());
        };
        let reply = match self.modules[idx].handle_command(&name).await {
            Ok(reply) => reply,
            Err(e) => {
                log::warn!("command /{name} failed: {e:#}");
                Reply::Text(format!("⚠️ Не удалось выполнить /{name}, попробуйте позже"))
            }
        };
        self.poster.reply(reply).await
    }

    /// Runs every module's background work until one of them fails.
    pub async fn run(&self) -> Result<()> {
        let mut set = tokio::task::JoinSet::new();
        for module in &self.modules {
            let module = module.clone();
            let poster = self.poster();
            set.spawn(async move {
                let name = module.name();
                module
                    .run(poster)
                    .await
                    .with_context(|| format!("module {name}"))
            });
        }
        while let Some(res) = set.join_next().await {
            res??;
        }
        std::future::pending().await
    }
}

/// Extracts a lowercase command name from `/cmd` or `/cmd@this_bot`; `None` for anything else.
pub fn parse_command(text: &str, username: &str) -> Option<String> {
    let first = text.split_whitespace().next()?;
    let cmd = first.strip_prefix('/')?;
    let name = match cmd.split_once('@') {
        Some((name, target)) if target.eq_ignore_ascii_case(username) => name,
        Some(_) => return None,
        None => cmd,
    };
    (!name.is_empty()).then(|| name.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::parse_command;

    #[test]
    fn parses_commands() {
        assert_eq!(parse_command("/now", "b").as_deref(), Some("now"));
        assert_eq!(parse_command("  /NOW extra", "b").as_deref(), Some("now"));
        assert_eq!(parse_command("/now@B", "b").as_deref(), Some("now"));
        assert_eq!(parse_command("/now@other", "b"), None);
        assert_eq!(parse_command("now", "b"), None);
        assert_eq!(parse_command("/", "b"), None);
        assert_eq!(parse_command("", "b"), None);
    }
}
