use actix_web::{
    Error, HttpMessage, HttpResponse,
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
};
use futures_util::future::LocalBoxFuture;
use std::collections::HashMap;
use std::future::{Ready, ready};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Token bucket for rate limiting
#[derive(Clone)]
struct TokenBucket {
    tokens: f64,
    last_refill: Instant,
    capacity: f64,
    refill_rate: f64, // tokens per second
}

impl TokenBucket {
    fn new(capacity: f64, refill_rate: f64) -> Self {
        Self {
            tokens: capacity,
            last_refill: Instant::now(),
            capacity,
            refill_rate,
        }
    }

    fn try_consume(&mut self) -> bool {
        // Refill tokens based on time elapsed
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_refill).as_secs_f64();
        self.tokens = (self.tokens + elapsed * self.refill_rate).min(self.capacity);
        self.last_refill = now;

        // Try to consume a token
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    fn retry_after(&self) -> u64 {
        ((1.0 - self.tokens) / self.refill_rate).ceil() as u64
    }
}

/// Rate limiter middleware
pub struct RateLimiter {
    buckets: Arc<Mutex<HashMap<String, TokenBucket>>>,
    unauthenticated_limit: f64, // requests per minute
    authenticated_limit: f64,   // requests per minute
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            buckets: Arc::new(Mutex::new(HashMap::new())),
            unauthenticated_limit: 100.0,
            authenticated_limit: 300.0,
        }
    }

    pub fn with_limits(unauthenticated: f64, authenticated: f64) -> Self {
        Self {
            buckets: Arc::new(Mutex::new(HashMap::new())),
            unauthenticated_limit: unauthenticated,
            authenticated_limit: authenticated,
        }
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl<S, B> Transform<S, ServiceRequest> for RateLimiter
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = RateLimiterMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RateLimiterMiddleware {
            service,
            buckets: self.buckets.clone(),
            unauthenticated_limit: self.unauthenticated_limit,
            authenticated_limit: self.authenticated_limit,
        }))
    }
}

pub struct RateLimiterMiddleware<S> {
    service: S,
    buckets: Arc<Mutex<HashMap<String, TokenBucket>>>,
    unauthenticated_limit: f64,
    authenticated_limit: f64,
}

impl<S, B> Service<ServiceRequest> for RateLimiterMiddleware<S>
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
        // Determine rate limit key (IP or user_id)
        let key = if let Some(identity) = req.extensions().get::<crate::auth::models::Identity>() {
            // Authenticated user - use user_id
            format!("user:{}", identity.user_id)
        } else {
            // Unauthenticated - use IP address
            let conn_info = req.connection_info();
            format!("ip:{}", conn_info.realip_remote_addr().unwrap_or("unknown"))
        };

        let is_authenticated = key.starts_with("user:");
        let limit = if is_authenticated {
            self.authenticated_limit
        } else {
            self.unauthenticated_limit
        };

        // Check rate limit
        let mut buckets = self.buckets.lock().unwrap();
        let bucket = buckets
            .entry(key.clone())
            .or_insert_with(|| TokenBucket::new(limit, limit / 60.0)); // convert per-minute to per-second

        if !bucket.try_consume() {
            let retry_after = bucket.retry_after();
            drop(buckets);

            // Return 429 Too Many Requests

            return Box::pin(async move {
                Err(actix_web::error::ErrorTooManyRequests(format!(
                    "Too many requests, retry after {} seconds",
                    retry_after
                )))
            });
        }

        drop(buckets);

        let fut = self.service.call(req);
        Box::pin(async move { fut.await })
    }
}
