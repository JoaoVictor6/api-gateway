use std::sync::Arc;

use axum::extract::State;
use axum::routing::{any, get};
use axum::{Json, Router};
use clap::Parser;
// JsonValue because this project use YAML(serde-yaml) to
use serde_json::{Value as JsonValue, json};

mod metadata;
mod pipeline;
mod schema;
mod services_configuration;
mod session_config;

async fn entrypoint(
    State(api_manager_config): State<Arc<services_configuration::ApiManagerConfiguration>>,
    req: axum::http::Request<axum::body::Body>,
) -> Json<JsonValue> {
    let full_path = req.uri().path();

    Json(json!({ "fullPath": full_path, "apiManagerConfig": api_manager_config }))
}

#[tokio::main]
async fn main() {
    let cli = session_config::SessionConfigCli::parse();

    println!("{}", cli.config);

    let api_manager_config =
        services_configuration::ApiManagerConfiguration::load(&read_config_from_file(&cli.config))
            .unwrap();

    let app = Router::new()
        .route("/health", get(|| async { "OK!" }))
        .route("/{*full_path}", any(entrypoint))
        // we can add derive(clone) or use Arc. Arc control the state across threads, Clone is a simple new instance creation. More memory is necessary for this
        // to dont create a new instance of the configuration for each layer, we use Arc to share the same instance across them
        .with_state(Arc::new(api_manager_config));

    let listenner = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    return axum::serve(listenner, app).await.unwrap();
}

fn read_config_from_file(config_path: &str) -> Vec<u8> {
    let file = std::fs::read(config_path).unwrap();

    file
}
