use axum::{
    routing::{get, post},
    Json, Router,
};
use prometheus::{Encoder, IntCounter, Registry, TextEncoder};
use serde_json::json;

#[tokio::main]
async fn main() {
    let registry = Registry::new();
    let ingested = IntCounter::new("cinnamon_logs_ingested_total", "help here pls").unwrap();
    registry.register(Box::new(ingested.clone())).unwrap();

    let app = Router::new()
        .route(
            "/cinnamon/v1/health",
            get(|| async { Json(json!({"status":"ok"})) }),
        )
        .route(
            "/cinnamon/v1/ingest/logs",
            post(|| async { Json(json!({"ok":true})) }),
        )
        .route(
            "/metrics",
            get(move || {
                let registry = registry.clone();
                async move {
                    let encoder = TextEncoder::new();
                    let mf = registry.gather();
                    let mut buf = Vec::new();
                    encoder.encode(&mf, &mut buf).unwrap();
                    (
                        [(
                            axum::http::header::CONTENT_TYPE,
                            encoder.format_type().to_string(),
                        )],
                        buf,
                    )
                }
            }),
        );
    axum::serve(
        tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap(),
        app,
    )
    .await
    .unwrap();
}
