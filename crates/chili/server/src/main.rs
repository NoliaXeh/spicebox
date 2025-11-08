use axum::{routing::{get,post}, Router, Json};
use serde_json::json;

#[tokio::main]
async fn main() {
let app = Router::new()
.route("/chili/v1/health", get(|| async { Json(json!({"status":"ok"})) }))
.route("/chili/v1/rules", post(|| async { Json(json!({"ok":true})) }));
axum::serve(tokio::net::TcpListener::bind("0.0.0.0:8085").await.unwrap(), app).await.unwrap();
}
