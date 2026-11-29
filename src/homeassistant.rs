//! Reads sensor states from the Home Assistant REST API.

use std::time::Duration;

use anyhow::{Context, Result};
use async_trait::async_trait;
use serde::Deserialize;

use crate::air::{Metric, Reading, Source};

pub struct HaSource {
    client: reqwest::Client,
    base_url: String,
    token: String,
    entities: Vec<(Metric, String)>,
}

#[derive(Deserialize)]
struct EntityState {
    state: String,
}

impl HaSource {
    pub fn new(base_url: &str, token: &str, entities: Vec<(Metric, String)>) -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()?;
        Ok(Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            token: token.to_string(),
            entities,
        })
    }
}

#[async_trait]
impl Source for HaSource {
    /// Fails if Home Assistant is unreachable; entities that are `unavailable`/`unknown`
    /// or non-numeric are left out of the reading.
    async fn read(&self) -> Result<Reading> {
        let mut reading = Reading::new();
        for (metric, entity) in &self.entities {
            let url = format!("{}/api/states/{}", self.base_url, entity);
            let state: EntityState = self
                .client
                .get(&url)
                .bearer_auth(&self.token)
                .send()
                .await
                .and_then(|r| r.error_for_status())
                .with_context(|| format!("fetching {entity}"))?
                .json()
                .await
                .with_context(|| format!("decoding {entity}"))?;
            match state.state.parse::<f64>() {
                Ok(v) if v.is_finite() => {
                    reading.insert(*metric, v);
                }
                _ => log::debug!("{entity} has no numeric state: {:?}", state.state),
            }
        }
        Ok(reading)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// Minimal HTTP server answering each request with the state for its path.
    async fn serve(states: &'static [(&'static str, &'static str)]) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let (mut sock, _) = listener.accept().await.unwrap();
                let mut buf = vec![0; 4096];
                let n = sock.read(&mut buf).await.unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let authed = req.contains("Authorization: Bearer tok")
                    || req.contains("authorization: Bearer tok");
                let state = states
                    .iter()
                    .find(|(e, _)| req.contains(&format!("/api/states/{e} ")))
                    .map(|(_, s)| *s);
                let (status, body) = match (authed, state) {
                    (false, _) => ("401 Unauthorized", String::new()),
                    (true, Some(s)) => {
                        ("200 OK", format!(r#"{{"state":"{s}","attributes":{{}}}}"#))
                    }
                    (true, None) => ("404 Not Found", String::new()),
                };
                let resp = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                sock.write_all(resp.as_bytes()).await.unwrap();
            }
        });
        format!("http://{addr}/")
    }

    #[tokio::test]
    async fn reads_numeric_states_and_skips_unavailable() {
        let url = serve(&[("sensor.co2", "650"), ("sensor.pm25", "unavailable")]).await;
        let src = HaSource::new(
            &url,
            "tok",
            vec![
                (Metric::Co2, "sensor.co2".into()),
                (Metric::Pm25, "sensor.pm25".into()),
            ],
        )
        .unwrap();
        let r = src.read().await.unwrap();
        assert_eq!(r.get(&Metric::Co2), Some(&650.0));
        assert_eq!(r.get(&Metric::Pm25), None);
    }

    #[tokio::test]
    async fn fails_on_missing_entity() {
        let url = serve(&[]).await;
        let src = HaSource::new(&url, "tok", vec![(Metric::Co2, "sensor.nope".into())]).unwrap();
        assert!(src.read().await.is_err());
    }
}
