use super::future::ResponseFuture;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio_util::sync::PollSemaphore;
use tower_service::Service;

use std::{
    sync::Arc,
    task::{ready, Context, Poll},
};

/// Enforces a limit on the concurrent number of requests the underlying
/// service can handle.
#[derive(Debug)]
pub struct ConcurrencyLimit<T> {
    inner: T,
    semaphore: PollSemaphore,
    /// The currently acquired semaphore permit, if there is sufficient
    /// concurrency to send a new request.
    ///
    /// The permit is acquired in `poll_ready`, and taken in `call` when sending
    /// a new request.
    permit: Option<OwnedSemaphorePermit>,
}

impl<T> ConcurrencyLimit<T> {
    /// Create a new concurrency limiter.
    pub fn new(inner: T, max: usize) -> Self { unreachable!() 

}

    /// Create a new concurrency limiter with a provided shared semaphore
    pub fn with_semaphore(inner: T, semaphore: Arc<Semaphore>) -> Self { unreachable!() 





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

impl<S, Request> Service<Request> for ConcurrencyLimit<S>
where
    S: Service<Request>,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = ResponseFuture<S::Future>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> { unreachable!() 














}

    fn call(&mut self, request: Request) -> Self::Future { unreachable!() 










}
}

impl<T: Clone> Clone for ConcurrencyLimit<T> {
    fn clone(&self) -> Self { unreachable!() 








}
}

#[cfg(feature = "load")]
impl<S> crate::load::Load for ConcurrencyLimit<S>
where
    S: crate::load::Load,
{
    type Metric = S::Metric;
    fn load(&self) -> Self::Metric { unreachable!() 

}
}
