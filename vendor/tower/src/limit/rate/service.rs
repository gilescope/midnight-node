use super::Rate;
use std::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};
use tokio::time::{Instant, Sleep};
use tower_service::Service;

/// Enforces a rate limit on the number of requests the underlying
/// service can handle over a period of time.
#[derive(Debug)]
pub struct RateLimit<T> {
    inner: T,
    rate: Rate,
    state: State,
    sleep: Pin<Box<Sleep>>,
}

#[derive(Debug)]
enum State {
    // The service has hit its limit
    Limited,
    Ready { until: Instant, rem: u64 },
}

impl<T> RateLimit<T> {
    /// Create a new rate limiter
    pub fn new(inner: T, rate: Rate) -> Self { unreachable!() 















}

    /// Get a reference to the inner service
    pub fn get_ref(&self) -> &T { unreachable!() 

}

    /// Get a mutable reference to the inner service
    pub fn get_mut(&mut self) -> &mut T { unreachable!() 

}

    /// Consume `self`, returning the inner service
    pub fn into_inner(self) -> T { unreachable!() 

}
}

impl<S, Request> Service<Request> for RateLimit<S>
where
    S: Service<Request>,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> { unreachable!() 
















}

    fn call(&mut self, request: Request) -> Self::Future { unreachable!() 


























}
}

#[cfg(feature = "load")]
impl<S> crate::load::Load for RateLimit<S>
where
    S: crate::load::Load,
{
    type Metric = S::Metric;
    fn load(&self) -> Self::Metric { unreachable!() 

}
}
