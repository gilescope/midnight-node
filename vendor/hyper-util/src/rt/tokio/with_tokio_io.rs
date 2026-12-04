use pin_project_lite::pin_project;
use std::{
    pin::Pin,
    task::{Context, Poll},
};

pin_project! {
    /// Extends an underlying [`hyper`] I/O with [`tokio`] I/O implementations.
    ///
    /// This implements [`AsyncRead`] and [`AsyncWrite`] given an inner type that implements
    /// [`Read`] and [`Write`], respectively.
    #[derive(Debug)]
    pub struct WithTokioIo<I> {
        #[pin]
        inner: I,
    }
}

// ==== impl WithTokioIo =====


/// [`WithTokioIo<I>`] is [`AsyncWrite`] if `I` is [`Write`].
///
/// [`AsyncWrite`]: tokio::io::AsyncWrite
/// [`Write`]: hyper::rt::Write
impl<I> tokio::io::AsyncWrite for WithTokioIo<I>
where
    I: hyper::rt::Write,
{
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<Result<usize, std::io::Error>> { unreachable!() 

}

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), std::io::Error>> { unreachable!() 

}

    fn poll_shutdown(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Result<(), std::io::Error>> { unreachable!() 

}

    fn is_write_vectored(&self) -> bool { unreachable!() 

}

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[std::io::IoSlice<'_>],
    ) -> Poll<Result<usize, std::io::Error>> { unreachable!() 

}
}

/// [`WithTokioIo<I>`] exposes its inner `I`'s [`Write`] implementation.
///
/// [`Write`]: hyper::rt::Write
impl<I> hyper::rt::Write for WithTokioIo<I>
where
    I: hyper::rt::Write,
{
    #[inline]
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<Result<usize, std::io::Error>> { unreachable!() 

}

    #[inline]
    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), std::io::Error>> { unreachable!() 

}

    #[inline]
    fn poll_shutdown(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Result<(), std::io::Error>> { unreachable!() 

}

    #[inline]
    fn is_write_vectored(&self) -> bool { unreachable!() 

}

    #[inline]
    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[std::io::IoSlice<'_>],
    ) -> Poll<Result<usize, std::io::Error>> { unreachable!() 

}
}

impl<I> WithTokioIo<I> {
    /// Wraps the inner I/O in an [`WithTokioIo<I>`]
    pub fn new(inner: I) -> Self { unreachable!() 

}

    /// Returns a reference to the inner type.
    pub fn inner(&self) -> &I { unreachable!() 

}


    /// Consumes this wrapper and returns the inner type.
    pub fn into_inner(self) -> I { unreachable!() 

}
}

