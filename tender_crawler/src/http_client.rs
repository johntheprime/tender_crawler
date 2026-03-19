use std::time::Duration;

use anyhow::Context;
use rand::Rng;
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, ACCEPT_LANGUAGE, USER_AGENT};
use reqwest::{Client, StatusCode};
use tokio::time::sleep;

#[derive(Debug, Clone)]
pub struct HttpConfig {
    pub user_agent: String,
    pub timeout: Duration,
}

pub fn build_client(cfg: &HttpConfig) -> anyhow::Result<Client> {
    let mut headers = HeaderMap::new();
    headers.insert(
        USER_AGENT,
        HeaderValue::from_str(&cfg.user_agent).context("invalid User-Agent header")?,
    );
    headers.insert(ACCEPT, HeaderValue::from_static("text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8"));
    headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("zh-CN,zh;q=0.9,en;q=0.8"));

    Ok(Client::builder()
        .default_headers(headers)
        .timeout(cfg.timeout)
        .build()?)
}

pub async fn get_with_retries(client: &Client, url: &str, max_retries: u32) -> anyhow::Result<String> {
    let mut attempt = 0;
    loop {
        attempt += 1;
        match client.get(url).send().await {
            Ok(resp) => {
                let status = resp.status();
                if status.is_success() {
                    return Ok(resp.text().await?);
                }

                if is_retryable_status(status) && attempt <= max_retries {
                    let backoff = backoff_delay(attempt);
                    tracing::warn!(%url, %status, attempt, "request failed; retrying after {:?}", backoff);
                    sleep(backoff).await;
                    continue;
                }

                anyhow::bail!("request failed: {} status={}", url, status);
            }
            Err(e) => {
                if attempt <= max_retries {
                    let backoff = backoff_delay(attempt);
                    tracing::warn!(%url, attempt, error=%e, "request error; retrying after {:?}", backoff);
                    sleep(backoff).await;
                    continue;
                }
                return Err(e.into());
            }
        }
    }
}

pub async fn polite_delay(base_delay_ms: u64, jitter_ms: u64) {
    if base_delay_ms == 0 && jitter_ms == 0 {
        return;
    }
    let mut rng = rand::rng();
    let extra = if jitter_ms == 0 { 0 } else { rng.random_range(0..=jitter_ms) };
    sleep(Duration::from_millis(base_delay_ms + extra)).await;
}

fn is_retryable_status(status: StatusCode) -> bool {
    matches!(
        status,
        StatusCode::TOO_MANY_REQUESTS
            | StatusCode::BAD_GATEWAY
            | StatusCode::SERVICE_UNAVAILABLE
            | StatusCode::GATEWAY_TIMEOUT
    )
}

fn backoff_delay(attempt: u32) -> Duration {
    // Exponential backoff with some jitter: 500ms * 2^(attempt-1) + [0..250ms]
    let base = 500u64.saturating_mul(2u64.saturating_pow(attempt.saturating_sub(1)));
    let mut rng = rand::rng();
    let jitter: u64 = rng.random_range(0..=250);
    Duration::from_millis(base.saturating_add(jitter).min(30_000))
}

