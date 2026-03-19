## tender_crawler

Rust CLI to crawl tender records from an **HTML table** and store them into **MySQL**.

### MySQL table (English column names)

The app creates/uses table `tender_records` with these **8 corresponding English fields**:

- `id`
- `project_name`
- `city`
- `publish_time`
- `winning_company`
- `winning_amount`
- `winning_contact`
- `inserted_time`

It also stores `crawled_at` (last-seen timestamp).

### Setup

Set `DATABASE_URL` (or pass `--mysql-url`):

```bash
export DATABASE_URL='mysql://user:pass@127.0.0.1:3306/tender_data'
```

### Run

Build (uses local cargo cache if you set it like below):

```bash
cd tender_crawler
CARGO_HOME="$PWD/.cargo-home" CARGO_TARGET_DIR="$PWD/.cargo-target" cargo build
```

Initialize DB schema:

```bash
./.cargo-target/debug/tender_crawler --init-db
```

Crawl pages (auto-detects last page from pagination if `--end-page` is not provided):

```bash
./.cargo-target/debug/tender_crawler --start-page 1 --end-page 2
```

### Notes

- Sends a real `User-Agent` header by default and rate-limits requests (`--delay-ms` + `--jitter-ms`) to reduce ban risk.
- Uses idempotent upsert by `id` (safe to re-run).

