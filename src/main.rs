use std::path::Path;
use std::sync::Arc;

use anyhow::{Context, Result, bail, ensure};
use co2_aware::air::{AirModule, History, Journal};
use co2_aware::bot::{Bot, Module};
use co2_aware::clock::SystemClock;
use co2_aware::config::{Config, Secrets};
use co2_aware::homeassistant::HaSource;
use co2_aware::telegram::TelegramClient;
use tokio::signal::unix::{SignalKind, signal};

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let check = match std::env::args().nth(1).as_deref() {
        None => false,
        Some("check") => true,
        Some(other) => bail!("unknown argument {other:?}; usage: co2-aware [check]"),
    };

    let mut config_path = std::env::var("CONFIG_PATH").unwrap_or_else(|_| "config.yaml".into());
    if check && !Path::new(&config_path).exists() {
        config_path = "config.yaml.default".into();
    }
    let secrets_path = std::env::var("SECRETS_PATH").unwrap_or_else(|_| "secrets.yaml".into());
    let cfg = Config::load(&config_path)?;
    let secrets = Secrets::load(&secrets_path)?;

    let air = match cfg.air {
        Some(air) => {
            let source = HaSource::new(
                secrets
                    .ha_server
                    .as_deref()
                    .unwrap_or(&cfg.home_assistant.url),
                &secrets.ha_token,
                air.entities(),
            )?;
            // `check` must not touch the real database.
            let db = if check {
                ":memory:"
            } else {
                air.history.path.as_str()
            };
            let history = Arc::new(History::open(db, air.history.retention)?);
            // `check` must not write the journal either.
            let journal = if check {
                None
            } else {
                Some(Journal::open(&air.journal)?)
            };
            let module = AirModule::new(air, Arc::new(source), Arc::new(SystemClock), history)?;
            Some(Arc::new(match journal {
                Some(j) => module.with_journal(j),
                None => module,
            }))
        }
        None => None,
    };

    if check {
        let air = air.context("check needs the air section in the config")?;
        match air.handle_command("now").await? {
            co2_aware::bot::Reply::Text(text) => println!("{text}"),
            co2_aware::bot::Reply::Photo { caption, .. } => println!("{caption}"),
        }
        return Ok(());
    }

    ensure!(
        !secrets.telegram_token.trim().is_empty(),
        "telegram_token is empty in {secrets_path}"
    );
    let tg = Arc::new(TelegramClient::new(&secrets.telegram_token)?);
    let me = tg.get_me().await.context("checking telegram token")?;
    let username = me.username.unwrap_or_default();
    log::info!("logged in as @{username}");

    let modules: Vec<Arc<dyn Module>> = air.into_iter().map(|m| m as Arc<dyn Module>).collect();
    let bot = Arc::new(Bot::new(
        cfg.telegram.chat_id,
        username,
        tg.clone(),
        modules,
    )?);
    if let Err(e) = tg.set_my_commands(bot.commands()).await {
        log::warn!("could not register commands: {e:#}");
    }

    let mut sigterm = signal(SignalKind::terminate())?;
    let handler_bot = bot.clone();
    tokio::select! {
        res = bot.run() => res?,
        _ = tg.poll_updates(move |chat_id, text| {
            let bot = handler_bot.clone();
            async move {
                if let Err(e) = bot.handle_message(chat_id, &text).await {
                    log::warn!("handling message failed: {e:#}");
                }
            }
        }) => {}
        _ = tokio::signal::ctrl_c() => log::info!("interrupted"),
        _ = sigterm.recv() => log::info!("terminated"),
    }
    Ok(())
}
