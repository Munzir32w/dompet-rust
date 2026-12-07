use axum::{extract::{Path, State}, http::StatusCode, response::IntoResponse, routing::{delete, get, post}, Json, Router};
use chrono::NaiveDate;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::{env, net::SocketAddr, sync::{Arc, Mutex}};
use tower_http::{cors::CorsLayer, services::ServeDir};

type Db = Arc<Mutex<Connection>>;

#[derive(Clone)]
struct AppState { db: Db }

#[derive(Debug, Serialize, Deserialize)]
struct Transaction {
    id: i64,
    description: String,
    amount: i64,
    kind: String,
    category: String,
    date: String,
}

#[derive(Deserialize)]
struct NewTransaction {
    description: String,
    amount: i64,
    kind: String,
    category: String,
    date: String,
}

#[derive(Serialize)]
struct Summary { income: i64, expense: i64, balance: i64 }

fn init_db(path: &str) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;
        CREATE TABLE IF NOT EXISTS transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            description TEXT NOT NULL,
            amount INTEGER NOT NULL CHECK(amount > 0),
            kind TEXT NOT NULL CHECK(kind IN ('income','expense')),
            category TEXT NOT NULL,
            date TEXT NOT NULL
        );")?;
    Ok(conn)
}

async fn list_transactions(State(state): State<AppState>) -> Result<Json<Vec<Transaction>>, ApiError> {
    let db = state.db.lock().map_err(|_| ApiError::internal())?;
    let mut stmt = db.prepare("SELECT id, description, amount, kind, category, date FROM transactions ORDER BY date DESC, id DESC")?;
    let rows = stmt.query_map([], |row| Ok(Transaction {
        id: row.get(0)?, description: row.get(1)?, amount: row.get(2)?,
        kind: row.get(3)?, category: row.get(4)?, date: row.get(5)?,
    }))?;
    let items = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(Json(items))
}

async fn summary(State(state): State<AppState>) -> Result<Json<Summary>, ApiError> {
    let db = state.db.lock().map_err(|_| ApiError::internal())?;
    let mut stmt = db.prepare("SELECT kind, COALESCE(SUM(amount), 0) FROM transactions GROUP BY kind")?;
    let mut income = 0;
    let mut expense = 0;
    for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
        let (kind, amount) = row?;
        if kind == "income" { income = amount; } else { expense = amount; }
    }
    Ok(Json(Summary { income, expense, balance: income - expense }))
}

async fn create_transaction(State(state): State<AppState>, Json(input): Json<NewTransaction>) -> Result<impl IntoResponse, ApiError> {
    let description = input.description.trim();
    let category = input.category.trim();
    if description.is_empty() || category.is_empty() || input.amount <= 0
        || !["income", "expense"].contains(&input.kind.as_str())
        || NaiveDate::parse_from_str(&input.date, "%Y-%m-%d").is_err() {
        return Err(ApiError::bad_request("Data tidak valid: periksa deskripsi, nominal, tipe, kategori, dan tanggal."));
    }
    let db = state.db.lock().map_err(|_| ApiError::internal())?;
    db.execute("INSERT INTO transactions (description, amount, kind, category, date) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![description, input.amount, input.kind, category, input.date])?;
    let id = db.last_insert_rowid();
    Ok((StatusCode::CREATED, Json(serde_json::json!({"id": id}))))
}

async fn delete_transaction(State(state): State<AppState>, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
    let db = state.db.lock().map_err(|_| ApiError::internal())?;
    let changed = db.execute("DELETE FROM transactions WHERE id = ?1", [id])?;
    if changed == 0 { return Err(ApiError::not_found()); }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug)]
struct ApiError { status: StatusCode, message: String }
impl ApiError {
    fn bad_request(message: &str) -> Self { Self { status: StatusCode::BAD_REQUEST, message: message.into() } }
    fn internal() -> Self { Self { status: StatusCode::INTERNAL_SERVER_ERROR, message: "Kesalahan internal".into() } }
    fn not_found() -> Self { Self { status: StatusCode::NOT_FOUND, message: "Transaksi tidak ditemukan".into() } }
}
impl From<rusqlite::Error> for ApiError {
    fn from(_: rusqlite::Error) -> Self { Self::internal() }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        (self.status, Json(serde_json::json!({"error": self.message}))).into_response()
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db_path = env::var("DATABASE_PATH").unwrap_or_else(|_| "dompet.db".into());
    let state = AppState { db: Arc::new(Mutex::new(init_db(&db_path)?)) };
    let app = Router::new()
        .route("/api/transactions", get(list_transactions).post(create_transaction))
        .route("/api/transactions/:id", delete(delete_transaction))
        .route("/api/summary", get(summary))
        .nest_service("/", ServeDir::new("web").append_index_html_on_directories(true))
        .layer(CorsLayer::permissive())
        .with_state(state);
    let addr: SocketAddr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into()).parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("Dompet Rust berjalan di http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_persists_transaction_and_summary_values() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let db = init_db(file.path().to_str().unwrap()).unwrap();
        db.execute("INSERT INTO transactions (description, amount, kind, category, date) VALUES ('Gaji', 5000000, 'income', 'Gaji', '2026-12-01')", []).unwrap();
        db.execute("INSERT INTO transactions (description, amount, kind, category, date) VALUES ('Makan', 25000, 'expense', 'Makanan', '2026-12-02')", []).unwrap();
        let income: i64 = db.query_row("SELECT SUM(amount) FROM transactions WHERE kind='income'", [], |r| r.get(0)).unwrap();
        let expense: i64 = db.query_row("SELECT SUM(amount) FROM transactions WHERE kind='expense'", [], |r| r.get(0)).unwrap();
        assert_eq!(income, 5_000_000);
        assert_eq!(expense, 25_000);
        assert_eq!(income - expense, 4_975_000);
    }
}
