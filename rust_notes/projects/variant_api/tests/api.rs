// API tests: build the router with an in-memory database and send it requests
// directly with tower's `oneshot`, with no network involved. One test starts
// a real server to exercise the WebSocket.

use axum::{
    Router,
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt; // for `oneshot`
use variant_api::{AppState, app, connect_in_memory, demo_tokens};

async fn test_app() -> Router {
    let db = connect_in_memory().await.unwrap();
    app(AppState { db, tokens: demo_tokens() })
}

async fn send(app: &Router, method: &str, uri: &str, token: Option<&str>, body: Option<Value>) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(uri);
    if let Some(t) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {t}"));
    }
    let req = match body {
        Some(b) => req.header(header::CONTENT_TYPE, "application/json").body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::String(String::from_utf8_lossy(&bytes).into()));
    (status, json)
}

fn brca1() -> Value {
    json!({ "chrom": "chr17", "pos": 43044295, "ref_allele": "G", "alt_allele": "A", "gene": "BRCA1" })
}

#[tokio::test]
async fn health_needs_no_token() {
    let app = test_app().await;
    let (status, body) = send(&app, "GET", "/health", None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!("ok"));
}

#[tokio::test]
async fn api_requires_a_valid_token() {
    let app = test_app().await;
    assert_eq!(send(&app, "GET", "/api/variants", None, None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(send(&app, "GET", "/api/variants", Some("wrong"), None).await.0, StatusCode::UNAUTHORIZED);
    assert_eq!(send(&app, "GET", "/api/variants", Some("reader-token"), None).await.0, StatusCode::OK);
}

#[tokio::test]
async fn readers_cannot_write() {
    let app = test_app().await;
    let (status, body) = send(&app, "POST", "/api/variants", Some("reader-token"), Some(brca1())).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "this token may only read");
}

#[tokio::test]
async fn create_read_update_delete() {
    let app = test_app().await;
    let (status, created) = send(&app, "POST", "/api/variants", Some("curator-token"), Some(brca1())).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["significance"], "uncertain");
    let id = created["id"].as_i64().unwrap();

    let (status, fetched) = send(&app, "GET", &format!("/api/variants/{id}"), Some("reader-token"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(fetched, created);

    let (status, updated) = send(&app, "PATCH", &format!("/api/variants/{id}"), Some("curator-token"),
                                 Some(json!({ "significance": "pathogenic" }))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["significance"], "pathogenic");

    let (status, _) = send(&app, "DELETE", &format!("/api/variants/{id}"), Some("curator-token"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = send(&app, "GET", &format!("/api/variants/{id}"), Some("reader-token"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn rejects_bad_input_and_duplicates() {
    let app = test_app().await;
    let mut bad = brca1();
    bad["alt_allele"] = json!("Z");
    assert_eq!(send(&app, "POST", "/api/variants", Some("curator-token"), Some(bad)).await.0, StatusCode::BAD_REQUEST);

    let mut zero = brca1();
    zero["pos"] = json!(0);
    assert_eq!(send(&app, "POST", "/api/variants", Some("curator-token"), Some(zero)).await.0, StatusCode::BAD_REQUEST);

    assert_eq!(send(&app, "POST", "/api/variants", Some("curator-token"), Some(brca1())).await.0, StatusCode::CREATED);
    let (status, body) = send(&app, "POST", "/api/variants", Some("curator-token"), Some(brca1())).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"], "this variant already exists");
}

#[tokio::test]
async fn filters_by_gene() {
    let app = test_app().await;
    for (pos, gene) in [(100, "BRCA1"), (200, "TP53"), (300, "BRCA1")] {
        let v = json!({ "chrom": "chr17", "pos": pos, "ref_allele": "C", "alt_allele": "T", "gene": gene });
        send(&app, "POST", "/api/variants", Some("curator-token"), Some(v)).await;
    }
    let (_, list) = send(&app, "GET", "/api/variants?gene=BRCA1", Some("reader-token"), None).await;
    let positions: Vec<i64> = list.as_array().unwrap().iter().map(|v| v["pos"].as_i64().unwrap()).collect();
    assert_eq!(positions, [100, 300]);
}

#[tokio::test]
async fn websocket_reports_gc() {
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::tungstenite::Message;

    let app = test_app().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let (mut ws, _) = tokio_tungstenite::connect_async(format!("ws://{addr}/ws/gc")).await.unwrap();
    ws.send(Message::text("acgtgg")).await.unwrap();
    let reply: Value = serde_json::from_str(ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert_eq!(reply, json!({ "seq": "ACGTGG", "gc": 0.667 }));

    ws.send(Message::text("hello")).await.unwrap();
    let reply: Value = serde_json::from_str(ws.next().await.unwrap().unwrap().to_text().unwrap()).unwrap();
    assert_eq!(reply["error"], "not a DNA sequence");
}
