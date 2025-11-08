use axum::{routing::get, Router, Json};
use serde_json::json;
#[tokio::main]
async fn main() {
let app = Router::new()
.route("/charcoal/v1/health", get(|| async { Json(json!({"status":"ok"})) }));
axum::serve(tokio::net::TcpListener::bind("0.0.0.0:8087").await.unwrap(), app).await.unwrap();
}
