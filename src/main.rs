use axum::Router;
use axum::routing::get;

mod metadata;
mod pipeline;
mod schema;
mod services_configuration;
#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(|| async { "OK!" }));

    let listenner = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    return axum::serve(listenner, app).await.unwrap();
}
