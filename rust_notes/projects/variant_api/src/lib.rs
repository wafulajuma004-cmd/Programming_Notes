//! A small REST + WebSocket API for genetic variants.
//!
//! - Axum for routing, extractors, middleware and WebSockets
//! - SQLx with SQLite for the database, a connection pool and migrations
//! - Bearer-token authentication with two roles: readers and curators
//!
//! `app(state)` builds the router, so tests can call it without a network.

use axum::{
    Json, Router,
    extract::{
        Path, Query, Request, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::{StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use std::collections::HashMap;
use std::sync::Arc;

// ---- data types ---------------------------------------------------------

/// A variant as stored and returned by the API.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow, PartialEq)]
pub struct Variant {
    pub id: i64,
    pub chrom: String,
    pub pos: i64,
    pub ref_allele: String,
    pub alt_allele: String,
    pub gene: Option<String>,
    pub significance: String,
}

/// The JSON body for creating a variant (no id: the database assigns it).
#[derive(Debug, Deserialize, Serialize)]
pub struct NewVariant {
    pub chrom: String,
    pub pos: i64,
    pub ref_allele: String,
    pub alt_allele: String,
    pub gene: Option<String>,
    #[serde(default = "uncertain")]
    pub significance: String,
}

fn uncertain() -> String {
    "uncertain".to_string()
}

/// The JSON body for changing a variant's clinical significance.
#[derive(Debug, Deserialize)]
pub struct SignificanceUpdate {
    pub significance: String,
}

/// Query-string filters: `/variants?gene=BRCA1&limit=10`.
#[derive(Debug, Deserialize)]
pub struct VariantFilter {
    pub gene: Option<String>,
    pub limit: Option<i64>,
}

// ---- errors ---------------------------------------------------------------

/// Every error a handler can return. `IntoResponse` turns it into an HTTP
/// status and a JSON body, so handlers can use `?`.
#[derive(Debug)]
pub enum ApiError {
    NotFound,
    BadRequest(String),
    Conflict(String),
    Unauthorized,
    Forbidden,
    Database(sqlx::Error),
}

impl From<sqlx::Error> for ApiError {
    fn from(e: sqlx::Error) -> Self {
        if let sqlx::Error::Database(db) = &e {
            if db.is_unique_violation() {
                return ApiError::Conflict("this variant already exists".into());
            }
            if db.is_check_violation() {
                return ApiError::BadRequest("pos must be positive".into());
            }
        }
        ApiError::Database(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            ApiError::NotFound => (StatusCode::NOT_FOUND, "not found".to_string()),
            ApiError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            ApiError::Conflict(m) => (StatusCode::CONFLICT, m),
            ApiError::Unauthorized => (StatusCode::UNAUTHORIZED, "missing or invalid token".to_string()),
            ApiError::Forbidden => (StatusCode::FORBIDDEN, "this token may only read".to_string()),
            ApiError::Database(e) => (StatusCode::INTERNAL_SERVER_ERROR, format!("database error: {e}")),
        };
        (status, Json(serde_json::json!({ "error": message }))).into_response()
    }
}

// ---- state, database and auth ---------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Role {
    Reader,
    Curator,
}

/// Shared by every request. Cloning is cheap: the pool and the map are reference-counted.
#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub tokens: Arc<HashMap<String, Role>>,
}

/// Opens a connection pool and runs any migrations that have not run yet.
pub async fn connect(url: &str) -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new().max_connections(5).connect(url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// An in-memory database for tests and demos. Each SQLite in-memory connection
/// is its own separate database, so this pool keeps exactly one connection.
pub async fn connect_in_memory() -> Result<SqlitePool, sqlx::Error> {
    let pool = SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

/// Authentication middleware: who is calling? Reads `Authorization: Bearer <token>`,
/// rejects unknown tokens, and stores the caller's role for the handlers.
async fn authenticate(State(state): State<AppState>, mut req: Request, next: Next) -> Result<Response, ApiError> {
    let token = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(ApiError::Unauthorized)?;
    let role = *state.tokens.get(token).ok_or(ApiError::Unauthorized)?;
    req.extensions_mut().insert(role);
    Ok(next.run(req).await)
}

/// Authorization: is this caller allowed to do this?
fn require_curator(role: Role) -> Result<(), ApiError> {
    if role == Role::Curator { Ok(()) } else { Err(ApiError::Forbidden) }
}

// ---- handlers ----------------------------------------------------------------------

async fn health() -> &'static str {
    "ok"
}

async fn list_variants(State(state): State<AppState>, Query(f): Query<VariantFilter>) -> Result<Json<Vec<Variant>>, ApiError> {
    let limit = f.limit.unwrap_or(100).clamp(1, 1000);
    let rows = match f.gene {
        Some(gene) => {
            sqlx::query_as::<_, Variant>("SELECT * FROM variants WHERE gene = ? ORDER BY chrom, pos LIMIT ?")
                .bind(gene)
                .bind(limit)
                .fetch_all(&state.db)
                .await?
        }
        None => {
            sqlx::query_as::<_, Variant>("SELECT * FROM variants ORDER BY chrom, pos LIMIT ?")
                .bind(limit)
                .fetch_all(&state.db)
                .await?
        }
    };
    Ok(Json(rows))
}

async fn get_variant(State(state): State<AppState>, Path(id): Path<i64>) -> Result<Json<Variant>, ApiError> {
    let v = sqlx::query_as::<_, Variant>("SELECT * FROM variants WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(v))
}

fn valid_allele(a: &str) -> bool {
    !a.is_empty() && a.chars().all(|c| "ACGT".contains(c))
}

async fn create_variant(
    State(state): State<AppState>,
    axum::Extension(role): axum::Extension<Role>,
    Json(new): Json<NewVariant>,
) -> Result<(StatusCode, Json<Variant>), ApiError> {
    require_curator(role)?;
    if !valid_allele(&new.ref_allele) || !valid_allele(&new.alt_allele) {
        return Err(ApiError::BadRequest("alleles must be made of A, C, G and T".into()));
    }
    let v = sqlx::query_as::<_, Variant>(
        "INSERT INTO variants (chrom, pos, ref_allele, alt_allele, gene, significance)
         VALUES (?, ?, ?, ?, ?, ?) RETURNING *",
    )
    .bind(&new.chrom)
    .bind(new.pos)
    .bind(&new.ref_allele)
    .bind(&new.alt_allele)
    .bind(&new.gene)
    .bind(&new.significance)
    .fetch_one(&state.db)
    .await?;
    Ok((StatusCode::CREATED, Json(v)))
}

async fn update_significance(
    State(state): State<AppState>,
    axum::Extension(role): axum::Extension<Role>,
    Path(id): Path<i64>,
    Json(update): Json<SignificanceUpdate>,
) -> Result<Json<Variant>, ApiError> {
    require_curator(role)?;
    let allowed = ["benign", "likely_benign", "uncertain", "likely_pathogenic", "pathogenic"];
    if !allowed.contains(&update.significance.as_str()) {
        return Err(ApiError::BadRequest(format!("significance must be one of {allowed:?}")));
    }
    let v = sqlx::query_as::<_, Variant>("UPDATE variants SET significance = ? WHERE id = ? RETURNING *")
        .bind(&update.significance)
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(Json(v))
}

async fn delete_variant(
    State(state): State<AppState>,
    axum::Extension(role): axum::Extension<Role>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    require_curator(role)?;
    let result = sqlx::query("DELETE FROM variants WHERE id = ?").bind(id).execute(&state.db).await?;
    if result.rows_affected() == 0 { Err(ApiError::NotFound) } else { Ok(StatusCode::NO_CONTENT) }
}

/// WebSocket: the client sends sequences, the server answers each with its GC fraction.
async fn gc_socket(ws: WebSocketUpgrade) -> Response {
    ws.on_upgrade(handle_gc_socket)
}

async fn handle_gc_socket(mut socket: WebSocket) {
    while let Some(Ok(msg)) = socket.recv().await {
        let Message::Text(text) = msg else { continue };
        let seq = text.trim().to_uppercase();
        let reply = if seq.is_empty() || !seq.chars().all(|c| "ACGTN".contains(c)) {
            serde_json::json!({ "seq": seq, "error": "not a DNA sequence" })
        } else {
            let gc = seq.chars().filter(|c| matches!(c, 'G' | 'C')).count() as f64 / seq.len() as f64;
            serde_json::json!({ "seq": seq, "gc": (gc * 1000.0).round() / 1000.0 })
        };
        if socket.send(Message::Text(reply.to_string().into())).await.is_err() {
            break;
        }
    }
}

/// A tiny request logger, written as middleware.
async fn log_requests(req: Request, next: Next) -> Response {
    let line = format!("{} {}", req.method(), req.uri().path());
    let res = next.run(req).await;
    println!("{line} -> {}", res.status().as_u16());
    res
}

/// Builds the whole application.
pub fn app(state: AppState) -> Router {
    // routes that need a token
    let api = Router::new()
        .route("/variants", get(list_variants).post(create_variant))
        .route("/variants/{id}", get(get_variant).patch(update_significance).delete(delete_variant))
        .route_layer(middleware::from_fn_with_state(state.clone(), authenticate));

    // public routes, then everything wrapped in the logger
    Router::new()
        .route("/health", get(health))
        .route("/ws/gc", get(gc_socket))
        .nest("/api", api)
        .layer(middleware::from_fn(log_requests))
        .with_state(state)
}

/// The example tokens used in the notebook and the tests.
pub fn demo_tokens() -> Arc<HashMap<String, Role>> {
    Arc::new(HashMap::from([
        ("reader-token".to_string(), Role::Reader),
        ("curator-token".to_string(), Role::Curator),
    ]))
}
