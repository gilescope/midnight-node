use crate::transport::channel::BoxFuture;
use hyper_util::rt::TokioExecutor;
use std::{future::Future, sync::Arc};

pub(crate) use hyper::rt::Executor;

#[derive(Clone)]
pub(crate) struct SharedExec {
    inner: Arc<dyn Executor<BoxFuture<'static, ()>> + Send + Sync + 'static>,
}

impl SharedExec {
    pub(crate) fn new<E>(exec: E) -> Self
    where
        E: Executor<BoxFuture<'static, ()>> + Send + Sync + 'static,
    { unreachable!() 



}

    pub(crate) fn tokio() -> Self { unreachable!() 

}
}

impl<F> Executor<F> for SharedExec
where
    F: Future<Output = ()> + Send + 'static,
{
    fn execute(&self, fut: F) { unreachable!() 

}
}
