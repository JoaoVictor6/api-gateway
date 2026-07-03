use axum::http::HeaderValue;

use crate::pipeline::{Next, Stage, StageResult};

pub struct TraceIdentification {}

impl Stage for TraceIdentification {
    fn run(&self, ctx: crate::schema::RequestContext) -> StageResult {
        let trace_id = uuid::Uuid::new_v4();
        let mut ctx = ctx;
        ctx.headers.insert(
            "trace_id",
            HeaderValue::from_str(&trace_id.to_string()).unwrap(),
        );

        Ok(Next::Continue(ctx))
    }
}
