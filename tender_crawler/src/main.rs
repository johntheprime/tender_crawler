mod clean;
mod db;
mod http_client;
mod parser;
mod types;

use std::time::Duration;

use anyhow::Context;
use clap::Parser;
use url::Url;

use crate::http_client::{build_client, get_with_retries, polite_delay, HttpConfig};

#[derive(Debug, Parser)]
#[command(name = "tender_crawler", version, about = "Crawl tender HTML pages into MySQL")]
struct Cli {
    /// Base URL
    #[arg(long, default_value = "http://example.com/info.php")]
    base_url: String,

    #[arg(long, default_value_t = 1)]
    start_page: u32,

    /// If omitted, discover from pagination.
    #[arg(long)]
    end_page: Option<u32>,

    /// Base delay between requests (ms).
    #[arg(long, default_value_t = 800)]
    delay_ms: u64,

    /// Random jitter added to delay (ms).
    #[arg(long, default_value_t = 400)]
    jitter_ms: u64,

    #[arg(long, default_value_t = 5)]
    max_retries: u32,

    /// MySQL connection string. If omitted, read from env DATABASE_URL.
    #[arg(long)]
    mysql_url: Option<String>,

    /// Create table if missing.
    #[arg(long, default_value_t = false)]
    init_db: bool,

    /// HTTP User-Agent.
    #[arg(
        long,
        default_value = "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_6) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36"
    )]
    user_agent: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    init_tracing();

    let cli = Cli::parse();

    let database_url = db::ensure_database_url(cli.mysql_url).await?;
    let pool = db::connect(&database_url).await?;
    db::health_check(&pool).await?;
    if cli.init_db {
        db::init_schema(&pool).await?;
    }

    let http_cfg = HttpConfig {
        user_agent: cli.user_agent,
        timeout: Duration::from_secs(25),
    };
    let client = build_client(&http_cfg)?;

    // Fetch the start page (also used to discover last page if needed).
    let first_page = cli.start_page.max(1);
    let first_url = page_url(&cli.base_url, first_page)?;
    tracing::info!(page=first_page, url=%first_url, "fetching");
    let first_html = get_with_retries(&client, &first_url, cli.max_retries).await?;
    let first_parsed = parser::parse_page(&first_html)?;

    let end_page = cli.end_page.or(first_parsed.last_page).unwrap_or(first_page);
    tracing::info!(start_page=first_page, end_page, "crawl range");

    let mut total_inserted = 0u64;
    let mut total_updated = 0u64;

    let (ins, upd) = db::upsert_records(&pool, &first_parsed.records).await?;
    total_inserted += ins;
    total_updated += upd;
    tracing::info!(
        page = first_page,
        rows = first_parsed.records.len(),
        inserted = ins,
        updated = upd,
        "processed page"
    );

    for page in first_page..=end_page {
        if page == first_page {
            continue;
        }

        polite_delay(cli.delay_ms, cli.jitter_ms).await;
        let url = page_url(&cli.base_url, page)?;
        tracing::info!(page, %url, "fetching");
        let html = get_with_retries(&client, &url, cli.max_retries).await?;
        let parsed = parser::parse_page(&html).with_context(|| format!("failed to parse page {page}"))?;

        let (ins, upd) = db::upsert_records(&pool, &parsed.records).await?;
        total_inserted += ins;
        total_updated += upd;
        tracing::info!(page, rows=parsed.records.len(), inserted=ins, updated=upd, "processed page");
    }

    tracing::info!(total_inserted, total_updated, "done");
    Ok(())
}

fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

fn page_url(base: &str, page: u32) -> anyhow::Result<String> {
    let mut url = Url::parse(base).context("invalid base-url")?;
    url.query_pairs_mut().append_pair("page", &page.to_string());
    Ok(url.to_string())
}
