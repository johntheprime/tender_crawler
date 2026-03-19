use anyhow::Context;
use sqlx::{MySql, MySqlPool};

use crate::types::TenderRecord;

pub async fn connect(database_url: &str) -> anyhow::Result<MySqlPool> {
    MySqlPool::connect(database_url)
        .await
        .with_context(|| format!("failed to connect to MySQL: {database_url}"))
}

pub async fn init_schema(pool: &MySqlPool) -> anyhow::Result<()> {
    // English column names corresponding to the 8 fields:
    // id, project_name, city, publish_time, winning_company, winning_amount, winning_contact, inserted_time
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS tender_records (
            id BIGINT NOT NULL PRIMARY KEY,
            project_name TEXT NOT NULL,
            city VARCHAR(255) NULL,
            publish_time DATETIME NULL,
            winning_company TEXT NULL,
            winning_amount VARCHAR(255) NULL,
            winning_contact MEDIUMTEXT NULL,
            inserted_time DATETIME NULL,
            crawled_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP,
            INDEX idx_publish_time (publish_time),
            INDEX idx_inserted_time (inserted_time)
        ) CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci
        "#,
    )
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn upsert_records(pool: &MySqlPool, records: &[TenderRecord]) -> anyhow::Result<(u64, u64)> {
    let mut inserted = 0u64;
    let mut updated = 0u64;

    for r in records {
        // NOTE: MySQL doesn't reliably expose whether it inserted vs updated with ROW_COUNT()
        // across all settings; we keep counters best-effort by checking affected rows.
        // 1 => insert, 2 => update (common when CLIENT_FOUND_ROWS is not set).
        let res = sqlx::query(
            r#"
            INSERT INTO tender_records
                (id, project_name, city, publish_time, winning_company, winning_amount, winning_contact, inserted_time)
            VALUES
                (?, ?, ?, ?, ?, ?, ?, ?)
            ON DUPLICATE KEY UPDATE
                project_name = VALUES(project_name),
                city = VALUES(city),
                publish_time = VALUES(publish_time),
                winning_company = VALUES(winning_company),
                winning_amount = VALUES(winning_amount),
                winning_contact = VALUES(winning_contact),
                inserted_time = VALUES(inserted_time)
            "#,
        )
        .bind(r.id)
        .bind(&r.project_name)
        .bind(r.city.as_deref())
        .bind(r.publish_time)
        .bind(r.winning_company.as_deref())
        .bind(r.winning_amount.as_deref())
        .bind(r.winning_contact.as_deref())
        .bind(r.inserted_time)
        .execute(pool)
        .await?;

        match res.rows_affected() {
            1 => inserted += 1,
            2 => updated += 1,
            _ => {}
        }
    }

    Ok((inserted, updated))
}

pub async fn ensure_database_url(database_url: Option<String>) -> anyhow::Result<String> {
    if let Some(url) = database_url {
        return Ok(url);
    }
    std::env::var("DATABASE_URL").context("DATABASE_URL is required (or pass --mysql-url)")
}

pub async fn health_check(pool: &MySqlPool) -> anyhow::Result<()> {
    let _: (i64,) = sqlx::query_as::<MySql, (i64,)>("SELECT 1")
        .fetch_one(pool)
        .await?;
    Ok(())
}

