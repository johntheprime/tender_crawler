## Tender data: crawler + web UI

This repo contains:

- `tender_crawler/`: Rust app (crawler + API server)
- `tender_frontend/`: Vue 3 web frontend (Element Plus)

## Database

Both crawler and server use the same MySQL table: `tender_records`.

English column names (corresponding to the 8 fields):

- `id`
- `project_name`
- `city`
- `publish_time`
- `winning_company`
- `winning_amount`
- `winning_contact`
- `inserted_time`

Set your MySQL connection string:

```bash
export DATABASE_URL='mysql://user:pass@127.0.0.1:3306/tender_data'
```

## 1) Run crawler (optional, to fill DB)

```bash
cd tender_crawler
CARGO_HOME="$PWD/.cargo-home" CARGO_TARGET_DIR="$PWD/.cargo-target" cargo build

./.cargo-target/debug/tender_crawler --init-db
./.cargo-target/debug/tender_crawler --start-page 1 --end-page 2
```

## 2) Run Rust backend (axum)

```bash
cd tender_crawler
CARGO_HOME="$PWD/.cargo-home" CARGO_TARGET_DIR="$PWD/.cargo-target" cargo run --bin server
```

Backend endpoints:
- `GET /api/health`
- `GET /api/tenders?page=1&page_size=20`

## 3) Run Vue 3 frontend

The dev server proxies `/api/*` to `http://127.0.0.1:3000`.

```bash
cd tender_frontend
npm install
npm run dev
```

