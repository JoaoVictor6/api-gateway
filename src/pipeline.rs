use crate::schema::{ApiError, RequestContext};

enum Next {
    Continue(RequestContext),
    Break(RequestContext),
}
type StageResult = Result<Next, ApiError>;
type Handler = Box<dyn Fn(RequestContext) -> Result<RequestContext, ApiError>>;
trait Stage {
    fn run(&self, ctx: RequestContext) -> StageResult;
}
struct Pipeline {
    before: Vec<Box<dyn Stage>>,
    handler: Handler,
    after: Vec<Box<dyn Stage>>,
}

impl Pipeline {
    pub fn new(handler: Handler) -> Pipeline {
        Pipeline {
            before: Vec::new(),
            handler: handler,
            after: Vec::new(),
        }
    }
    pub fn before(mut self, stage: impl Stage + 'static) -> Self {
        self.before.push(Box::new(stage));
        self
    }
    pub fn after(mut self, stage: impl Stage + 'static) -> Self {
        self.after.push(Box::new(stage));
        self
    }
    pub fn run(&self, mut ctx: RequestContext) -> Result<RequestContext, ApiError> {
        for stage in &self.before {
            match stage.run(ctx)? {
                Next::Continue(req) => {
                    ctx = req;
                }
                Next::Break(next_ctx) => {
                    return Ok(next_ctx);
                }
            }
        }

        // handler
        ctx = (self.handler)(ctx)?;

        // after
        for stage in &self.after {
            match stage.run(ctx)? {
                Next::Continue(next_ctx) => {
                    ctx = next_ctx;
                }
                Next::Break(next_ctx) => {
                    ctx = next_ctx;
                    return Ok(ctx);
                }
            }
        }

        Ok(ctx)
    }
}

#[cfg(test)]
mod tests {
    use axum::{body::Body, extract::Request};

    use crate::{metadata::Metadata, schema::Response};

    use super::*;

    #[test]
    fn test_before_stages() {
        struct UserIntegration {
            name: String,
        }
        impl Stage for UserIntegration {
            fn run(&self, mut ctx: RequestContext) -> StageResult {
                ctx.metadata.insert(UserIntegration {
                    name: self.name.clone(),
                });
                Ok(Next::Continue(ctx))
            }
        }
        let handler: Handler = Box::new(|ctx| Ok(ctx));
        let pipeline: Pipeline = Pipeline::new(handler).before(UserIntegration {
            name: "teste".to_string(),
        });

        let ctx = pipeline
            .run(RequestContext {
                request: Request::new(Body::default()),
                response: None,
                metadata: Metadata::default(),
            })
            .unwrap();

        let user = ctx
            .metadata
            .get::<UserIntegration>()
            .expect("UserIntegration should be present in metadata");
        assert!(ctx.metadata.get::<UserIntegration>().is_some());
        assert!(user.name == "teste");
    }

    #[test]
    fn test_api_pipeline() {
        struct UserIntegration {}
        impl Stage for UserIntegration {
            fn run(&self, _ctx: RequestContext) -> StageResult {
                Err(ApiError {
                    status: 500,
                    message: "Internal Server Error".to_string(),
                })
            }
        }
        let handler: Handler = Box::new(|ctx| Ok(ctx));
        let pipeline: Pipeline = Pipeline::new(handler).before(UserIntegration {});

        let ctx = pipeline.run(RequestContext {
            request: Request::new(Body::default()),
            response: None,
            metadata: Metadata::default(),
        });
        match ctx {
            Err(ctx) => assert!(ctx.status == 500 && ctx.message == "Internal Server Error"),
            Ok(_) => panic!("Expected an error"),
        }
    }
    #[test]
    fn test_full() {
        struct Count {
            value: Option<u16>,
        }
        impl Count {
            pub fn Default() -> Self {
                Count { value: None }
            }
        }
        impl Stage for Count {
            fn run(&self, mut ctx: RequestContext) -> StageResult {
                let count = ctx.metadata.get::<Count>().unwrap_or(self);
                let value = count.value.unwrap_or(0);
                ctx.metadata.insert(Count {
                    value: Some(value + 1),
                });

                Ok(Next::Continue(ctx))
            }
        }
        let handler: Handler = Box::new(|ctx| Ok(ctx));
        let pipeline: Pipeline = Pipeline::new(handler)
            .before(Count { value: Some(0) })
            .before(Count::Default())
            .after(Count::Default());

        let ctx = pipeline
            .run(RequestContext {
                request: Request::new(Body::default()),
                response: None,
                metadata: Metadata::default(),
            })
            .unwrap();
        assert!(ctx.metadata.get::<Count>().is_some());
        assert!(ctx.metadata.get::<Count>().unwrap().value == Some(3));
    }
    #[test]
    fn test_api_error_handling() {
        struct Count {
            value: Option<u16>,
        }
        impl Default for Count {
            fn default() -> Self {
                Count { value: None }
            }
        }
        impl Stage for Count {
            fn run(&self, mut ctx: RequestContext) -> StageResult {
                let count = ctx.metadata.get::<Count>().unwrap_or(self);
                let value = count.value.unwrap_or(0);
                ctx.metadata.insert(Count {
                    value: Some(value + 1),
                });
                if value >= 2 {
                    ctx.response = Some(Response {
                        status: 500,
                        body: "String".into(),
                    });
                    return Ok(Next::Break(ctx));
                }

                Ok(Next::Continue(ctx))
            }
        }
        let handler: Handler = Box::new(|ctx| Ok(ctx));
        let pipeline: Pipeline = Pipeline::new(handler)
            .before(Count::default())
            .before(Count::default())
            .after(Count::default());

        let ctx = pipeline
            .run(RequestContext {
                request: Request::new(Body::default()),
                response: None,
                metadata: Metadata::default(),
            })
            .unwrap();
        let response = ctx.response.unwrap();
        assert!(response.status == 500);
        assert!(response.body == "String");
    }
}
