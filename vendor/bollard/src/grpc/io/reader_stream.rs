#![cfg(feature = "buildkit_providerless")]

use bollard_buildkit_proto::moby::buildkit::v1::BytesMessage;
use futures_core::stream::Stream;
use log::error;
use pin_project_lite::pin_project;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::io::AsyncRead;

const DEFAULT_CAPACITY: usize = 4096;

pin_project! {
    #[derive(Debug)]
    pub struct ReaderStream<R> {
        #[pin]
        reader: Option<R>,
        buf: BytesMessage,
        capacity: usize,
    }
}

impl<R: AsyncRead> ReaderStream<R> {
    pub(crate) fn new(reader: R) -> Self { unreachable!() 





}

    pub(crate) fn with_capacity(reader: R, capacity: usize) -> Self { unreachable!() 







}
}

impl<R: AsyncRead> Stream for ReaderStream<R> {
    type Item = BytesMessage;
    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> { unreachable!() 






























}
}
