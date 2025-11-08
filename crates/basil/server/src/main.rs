use axum::{routing::{get,put}, Router, Json};
use serde_json::json;

#[tokio::main]
async fn main() {
let app = Router::new()
.route("/basil/v1/health", get(|| async { Json(json!({"status":"ok"})) }))
.route("/basil/v1/config/anis", get(|| async { Json(json!({"anis":{"snap_ms":1000}})) }))
.route("/basil/v1/config/anis", put(|| async { Json(json!({"ok":true})) }));
axum::serve(tokio::net::TcpListener::bind("0.0.0.0:8084").await.unwrap(), app).await.unwrap();
}
