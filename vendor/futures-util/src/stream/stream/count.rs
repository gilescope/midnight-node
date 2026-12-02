use core::fmt;
use core::pin::Pin;
use futures_core::future::{FusedFuture, Future};
use futures_core::ready;
use futures_core::stream::{FusedStream, Stream};
use futures_core::task::{Context, Poll};
use pin_project_lite::pin_project;

pin_project! {
    /// Future for the [`count`](super::StreamExt::count) method.
    #[must_use = "futures do nothing unless you `.await` or poll them"]
    pub struct Count<St> {
        #[pin]
        stream: St,
        count: usize
    }
}

impl<St> fmt::Debug for Count<St>
where
    St: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl<St: Stream> Count<St> {
    pub(super) fn new(stream: St) -> Self { unreachable!() 

}
}

impl<St: FusedStream> FusedFuture for Count<St> {
    fn is_terminated(&self) -> bool { unreachable!() 

}
}

impl<St: Stream> Future for Count<St> {
    type Output = usize;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { unreachable!() 








}
}
