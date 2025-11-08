use axum::{routing::{get,post}, Router, Json};
use serde_json::json;

#[tokio::main]
async fn main() {
let app = Router::new()
.route("/pepper/v1/health", get(|| async { Json(json!({"status":"ok"})) }))
.route("/pepper/v1/anis/cache/purge", post(|| async { (axum::http::StatusCode::ACCEPTED, Json(json!({"job_id":"jb_stub","status":"queued"}))) }));
axum::serve(tokio::net::TcpListener::bind("0.0.0.0:8081").await.unwrap(), app).await.unwrap();
}
