use crate::metadata::Metadata;
use axum::{
    body::Body,
    http::{HeaderMap, Request},
};

#[derive(Debug)]
pub struct RequestContext {
    pub request: Request<Body>,
    pub response: Option<Response>,
    pub metadata: Metadata,
    pub headers: HeaderMap,
}

impl RequestContext {
    pub fn Default(req: Request<Body>) -> RequestContext {
        RequestContext {
            request: req,
            response: None,
            metadata: Metadata::default(),
            headers: HeaderMap::new(),
        }
    }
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
