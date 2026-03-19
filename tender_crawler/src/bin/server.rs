use std::net::SocketAddr;
use std::time::Duration;

use axum::{
    extract::{Query, State},
    http::Method,
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, MySqlPool};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
struct AppState {
    pool: MySqlPool,
}

#[derive(Debug, Deserialize)]
struct TenderQuery {
    page: Option<u32>,
    page_size: Option<u32>,
}

#[derive(Debug, Serialize, FromRow)]
struct TenderRow {
    id: i64,
    project_name: String,
    city: Option<String>,
    publish_time: Option<NaiveDateTime>,
    winning_company: Option<String>,
    winning_amount: Option<String>,
    winning_contact: Option<String>,
    inserted_time: Option<NaiveDateTime>,
}

#[derive(Debug, Serialize)]
struct TenderListResponse {
    page: u32,
    page_size: u32,
    total: i64,
    items: Vec<TenderRow>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    init_tracing();

    let database_url = std::env::var("DATABASE_URL")
        .map_err(|_| anyhow::anyhow!("DATABASE_URL is required for server"))?;

    let pool = MySqlPool::connect(&database_url).await?;

    // You can tighten this later; for dev convenience we allow any origin.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET])
        .allow_headers(Any)
        .max_age(Duration::from_secs(60 * 10));

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/tenders", get(list_tenders))
        .with_state(AppState { pool })
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = std::env::var("BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_string())
        .parse()?;

    tracing::info!(%addr, "starting server");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({ "ok": true }))
}

async fn list_tenders(
    State(state): State<AppState>,
    Query(q): Query<TenderQuery>,
) -> Result<Json<TenderListResponse>, (StatusCode, String)> {
    let page = q.page.unwrap_or(1).max(1);
    let page_size = q.page_size.unwrap_or(20).clamp(1, 200);
    let offset = (page - 1) as i64 * page_size as i64;
    let limit = page_size as i64;

    let (total,): (i64,) = sqlx::query_as("SELECT COUNT(*) as total FROM tender_records")
        .fetch_one(&state.pool)
        .await
        .map_err(internal_error)?;

    let items: Vec<TenderRow> = sqlx::query_as(
        r#"
        SELECT
            id,
            project_name,
            city,
            publish_time,
            winning_company,
            winning_amount,
            winning_contact,
            inserted_time
        FROM tender_records
        ORDER BY id DESC
        LIMIT ? OFFSET ?
        "#,
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.pool)
    .await
    .map_err(internal_error)?;

    Ok(Json(TenderListResponse {
        page,
        page_size,
        total,
        items,
    }))
}

fn internal_error<E: std::fmt::Display>(e: E) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

fn init_tracing() {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,tower_http=info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

