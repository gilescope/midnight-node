use alloc::collections::VecDeque;
use core::pin::Pin;
use futures_core::ready;
use futures_core::stream::{FusedStream, Stream};
use futures_core::task::{Context, Poll};
use futures_sink::Sink;
use pin_project_lite::pin_project;

pin_project! {
    /// Sink for the [`buffer`](super::SinkExt::buffer) method.
    #[derive(Debug)]
    #[must_use = "sinks do nothing unless polled"]
    pub struct Buffer<Si, Item> {
        #[pin]
        sink: Si,
        buf: VecDeque<Item>,

        // Track capacity separately from the `VecDeque`, which may be rounded up
        capacity: usize,
    }
}

impl<Si: Sink<Item>, Item> Buffer<Si, Item> {
    pub(super) fn new(sink: Si, capacity: usize) -> Self { unreachable!() 

}

    delegate_access_inner!(sink, Si, ());

    fn try_empty_buffer(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), Si::Error>> { unreachable!() 









}
}

// Forwarding impl of Stream from the underlying sink
impl<S, Item> Stream for Buffer<S, Item>
where
    S: Sink<Item> + Stream,
{
    type Item = S::Item;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<S::Item>> { unreachable!() 

}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 

}
}

impl<S, Item> FusedStream for Buffer<S, Item>
where
    S: Sink<Item> + FusedStream,
{
    fn is_terminated(&self) -> bool { unreachable!() 

}
}

impl<Si: Sink<Item>, Item> Sink<Item> for Buffer<Si, Item> {
    type Error = Si::Error;

    fn poll_ready(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> { unreachable!() 











}

    fn start_send(self: Pin<&mut Self>, item: Item) -> Result<(), Self::Error> { unreachable!() 






}

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> { unreachable!() 



}

    fn poll_close(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> { unreachable!() 



}
}
