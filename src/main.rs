use axum::Router;
use axum::routing::get;

mod schema {
    use axum::{body::Body, http::Request};

    pub struct Metadata {
        pub trace_id: String,
    }
    pub struct RequestContext {
        pub request: Request<Body>,
        pub response: Response,
        pub metagata: Metadata,
    }
    pub struct Response {
        pub status: u16,
        pub body: String,
    }
    pub struct ApiError {
        pub status: u16,
        pub message: String,
    }
}
#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(|| async { "OK!" }));

    let listenner = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    return axum::serve(listenner, app).await.unwrap();
}
