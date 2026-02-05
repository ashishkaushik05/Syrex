use actix_web::{
    Error, HttpResponse,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
};
use futures_util::future::LocalBoxFuture;
use std::future::{Ready, ready};
use std::time::Duration;
use tokio::time::timeout;

/// Middleware that enforces a timeout on request processing
pub struct RequestTimeout {
    duration: Duration,
}

impl RequestTimeout {
    pub fn new(duration: Duration) -> Self {
        Self { duration }
    }

    pub fn seconds(secs: u64) -> Self {
        Self {
            duration: Duration::from_secs(secs),
        }
    }
}

impl Default for RequestTimeout {
    fn default() -> Self {
        Self::seconds(15)
    }
}

impl<S, B> Transform<S, ServiceRequest> for RequestTimeout
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = RequestTimeoutMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RequestTimeoutMiddleware {
            service,
            duration: self.duration,
        }))
    }
}

pub struct RequestTimeoutMiddleware<S> {
    service: S,
    duration: Duration,
}

impl<S, B> Service<ServiceRequest> for RequestTimeoutMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let fut = self.service.call(req);
        let duration = self.duration;

        Box::pin(async move {
            match timeout(duration, fut).await {
                Ok(result) => result,
                Err(_) => {
                    // Timeout occurred
                    let _response = HttpResponse::GatewayTimeout().json(serde_json::json!({
                        "error": {
                            "code": "timeout",
                            "message": "Request timeout"
                        }
                    }));

                    // We can't return the original request here, so we create a dummy response
                    // In practice, this will terminate the request
                    Err(actix_web::error::ErrorGatewayTimeout("Request timeout"))
                }
            }
        })
    }
}
