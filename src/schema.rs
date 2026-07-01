use crate::metadata::Metadata;
use axum::{body::Body, http::Request};

#[derive(Debug)]
pub struct RequestContext {
    pub request: Request<Body>,
    pub response: Option<Response>,
    pub metadata: Metadata,
}
#[derive(Debug)]
pub struct Response {
    pub status: u16,
    pub body: String,
}
#[derive(Debug)]
pub struct ApiError {
    pub status: u16,
    pub message: String,
}
