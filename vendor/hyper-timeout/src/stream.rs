//! Wrappers for applying timeouts to IO operations.
//!
//! This used to depend on [tokio-io-timeout]. After Hyper 1.0 introduced hyper-specific IO traits, this was rewritten to use hyper IO traits instead of tokio IO traits.
//!
//! These timeouts are analogous to the read and write timeouts on traditional blocking sockets. A timeout countdown is
//! initiated when a read/write operation returns [`Poll::Pending`]. If a read/write does not return successfully before
//! the countdown expires, an [`io::Error`] with a kind of [`TimedOut`](io::ErrorKind::TimedOut) is returned.
#![warn(missing_docs)]

use hyper::rt::{Read, ReadBuf, ReadBufCursor, Write};
use hyper_util::client::legacy::connect::{Connected, Connection};
use pin_project_lite::pin_project;
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::task::{ready, Context, Poll};
use std::time::Duration;
use tokio::time::{sleep_until, Instant, Sleep};

pin_project! {
    #[derive(Debug)]
    struct TimeoutState {
        timeout: Option<Duration>,
        #[pin]
        cur: Sleep,
        active: bool,
    }
}

impl TimeoutState {
    #[inline]
    fn new() -> TimeoutState { unreachable!() 





}

    #[inline]
    fn timeout(&self) -> Option<Duration> { unreachable!() 

}

    #[inline]
    fn set_timeout(&mut self, timeout: Option<Duration>) { unreachable!() 


}

    #[inline]
    fn set_timeout_pinned(mut self: Pin<&mut Self>, timeout: Option<Duration>) { unreachable!() 


}

    #[inline]
    fn reset(self: Pin<&mut Self>) { unreachable!() 






}

    #[inline]
    fn restart(self: Pin<&mut Self>) { unreachable!() 










}

    #[inline]
    fn poll_check(self: Pin<&mut Self>, cx: &mut Context) -> io::Result<()> { unreachable!() 
















}
}

pin_project! {
    /// An `hyper::rt::Read`er which applies a timeout to read operations.
    #[derive(Debug)]
    pub struct TimeoutReader<R> {
        #[pin]
        reader: R,
        #[pin]
        state: TimeoutState,
        reset_on_write: bool,
    }
}

impl<R> TimeoutReader<R>
where
    R: Read,
{
    /// Returns a new `TimeoutReader` wrapping the specified reader.
    ///
    /// There is initially no timeout.
    pub fn new(reader: R) -> TimeoutReader<R> { unreachable!() 





}

    /// Returns the current read timeout.
    pub fn timeout(&self) -> Option<Duration> { unreachable!() 

}

    /// Sets the read timeout.
    ///
    /// This can only be used before the reader is pinned; use [`set_timeout_pinned`](Self::set_timeout_pinned)
    /// otherwise.
    pub fn set_timeout(&mut self, timeout: Option<Duration>) { unreachable!() 

}

    /// Sets the read timeout.
    ///
    /// This will reset any pending timeout. Use [`set_timeout`](Self::set_timeout) instead if the reader is not yet
    /// pinned.
    pub fn set_timeout_pinned(self: Pin<&mut Self>, timeout: Option<Duration>) { unreachable!() 

}

    /// Returns a shared reference to the inner reader.
    pub fn get_ref(&self) -> &R { unreachable!() 

}

    /// Returns a mutable reference to the inner reader.
    pub fn get_mut(&mut self) -> &mut R { unreachable!() 

}

    /// Returns a pinned mutable reference to the inner reader.
    pub fn get_pin_mut(self: Pin<&mut Self>) -> Pin<&mut R> { unreachable!() 

}

    /// Consumes the `TimeoutReader`, returning the inner reader.
    pub fn into_inner(self) -> R { unreachable!() 

}
}

impl<R> TimeoutReader<R>
where
    R: Read + Write,
{
    /// Reset on the reader timeout on write
    ///
    /// This will reset the reader timeout when a write is done through the
    /// the TimeoutReader. This is useful when you don't want to trigger
    /// a reader timeout while writes are still be accepted.
    pub fn set_reset_on_write(&mut self, reset: bool) { unreachable!() 

}
}

impl<R> Read for TimeoutReader<R>
where
    R: Read,
{
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context,
        buf: ReadBufCursor,
    ) -> Poll<Result<(), io::Error>> { unreachable!() 







}
}

impl<R> Write for TimeoutReader<R>
where
    R: Write,
{
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context,
        buf: &[u8],
    ) -> Poll<Result<usize, io::Error>> { unreachable!() 






}

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), io::Error>> { unreachable!() 






}

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), io::Error>> { unreachable!() 






}

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context,
        bufs: &[io::IoSlice],
    ) -> Poll<io::Result<usize>> { unreachable!() 






}

    fn is_write_vectored(&self) -> bool { unreachable!() 

}
}

pin_project! {
    /// An `hyper::rt::Write`er which applies a timeout to write operations.
    #[derive(Debug)]
    pub struct TimeoutWriter<W> {
        #[pin]
        writer: W,
        #[pin]
        state: TimeoutState,
    }
}

impl<W> TimeoutWriter<W>
where
    W: Write,
{
    /// Returns a new `TimeoutReader` wrapping the specified reader.
    ///
    /// There is initially no timeout.
    pub fn new(writer: W) -> TimeoutWriter<W> { unreachable!() 




}

    /// Returns the current write timeout.
    pub fn timeout(&self) -> Option<Duration> { unreachable!() 

}

    /// Sets the write timeout.
    ///
    /// This can only be used before the writer is pinned; use [`set_timeout_pinned`](Self::set_timeout_pinned)
    /// otherwise.
    pub fn set_timeout(&mut self, timeout: Option<Duration>) { unreachable!() 

}

    /// Sets the write timeout.
    ///
    /// This will reset any pending timeout. Use [`set_timeout`](Self::set_timeout) instead if the reader is not yet
    /// pinned.
    pub fn set_timeout_pinned(self: Pin<&mut Self>, timeout: Option<Duration>) { unreachable!() 

}

    /// Returns a shared reference to the inner writer.
    pub fn get_ref(&self) -> &W { unreachable!() 

}

    /// Returns a mutable reference to the inner writer.
    pub fn get_mut(&mut self) -> &mut W { unreachable!() 

}

    /// Returns a pinned mutable reference to the inner writer.
    pub fn get_pin_mut(self: Pin<&mut Self>) -> Pin<&mut W> { unreachable!() 

}

    /// Consumes the `TimeoutWriter`, returning the inner writer.
    pub fn into_inner(self) -> W { unreachable!() 

}
}

impl<W> Write for TimeoutWriter<W>
where
    W: Write,
{
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context,
        buf: &[u8],
    ) -> Poll<Result<usize, io::Error>> { unreachable!() 







}

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), io::Error>> { unreachable!() 







}

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), io::Error>> { unreachable!() 







}

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context,
        bufs: &[io::IoSlice],
    ) -> Poll<io::Result<usize>> { unreachable!() 







}

    fn is_write_vectored(&self) -> bool { unreachable!() 

}
}

impl<W> Read for TimeoutWriter<W>
where
    W: Read,
{
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context,
        buf: ReadBufCursor,
    ) -> Poll<Result<(), io::Error>> { unreachable!() 

}
}

pin_project! {
    /// A stream which applies read and write timeouts to an inner stream.
    #[derive(Debug)]
    pub struct TimeoutStream<S> {
        #[pin]
        stream: TimeoutReader<TimeoutWriter<S>>
    }
}

impl<S> TimeoutStream<S>
where
    S: Read + Write,
{
    /// Returns a new `TimeoutStream` wrapping the specified stream.
    ///
    /// There is initially no read or write timeout.
    pub fn new(stream: S) -> TimeoutStream<S> { unreachable!() 



}

    /// Returns the current read timeout.
    pub fn read_timeout(&self) -> Option<Duration> { unreachable!() 

}

    /// Sets the read timeout.
    ///
    /// This can only be used before the stream is pinned; use
    /// [`set_read_timeout_pinned`](Self::set_read_timeout_pinned) otherwise.
    pub fn set_read_timeout(&mut self, timeout: Option<Duration>) { unreachable!() 

}

    /// Sets the read timeout.
    ///
    /// This will reset any pending read timeout. Use [`set_read_timeout`](Self::set_read_timeout) instead if the stream
    /// has not yet been pinned.
    pub fn set_read_timeout_pinned(self: Pin<&mut Self>, timeout: Option<Duration>) { unreachable!() 

}

    /// Returns the current write timeout.
    pub fn write_timeout(&self) -> Option<Duration> { unreachable!() 

}

    /// Sets the write timeout.
    ///
    /// This can only be used before the stream is pinned; use
    /// [`set_write_timeout_pinned`](Self::set_write_timeout_pinned) otherwise.
    pub fn set_write_timeout(&mut self, timeout: Option<Duration>) { unreachable!() 

}

    /// Sets the write timeout.
    ///
    /// This will reset any pending write timeout. Use [`set_write_timeout`](Self::set_write_timeout) instead if the
    /// stream has not yet been pinned.
    pub fn set_write_timeout_pinned(self: Pin<&mut Self>, timeout: Option<Duration>) { unreachable!() 




}

    /// Reset on the reader timeout on write
    ///
    /// This will reset the reader timeout when a write is done through the
    /// the TimeoutReader. This is useful when you don't want to trigger
    /// a reader timeout while writes are still be accepted.
    pub fn set_reset_reader_on_write(&mut self, reset: bool) { unreachable!() 

}

    /// Returns a shared reference to the inner stream.
    pub fn get_ref(&self) -> &S { unreachable!() 

}

    /// Returns a mutable reference to the inner stream.
    pub fn get_mut(&mut self) -> &mut S { unreachable!() 

}

    /// Returns a pinned mutable reference to the inner stream.
    pub fn get_pin_mut(self: Pin<&mut Self>) -> Pin<&mut S> { unreachable!() 

}

    /// Consumes the stream, returning the inner stream.
    pub fn into_inner(self) -> S { unreachable!() 

}
}

impl<S> Read for TimeoutStream<S>
where
    S: Read + Write,
{
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context,
        buf: ReadBufCursor,
    ) -> Poll<Result<(), io::Error>> { unreachable!() 

}
}

impl<S> Write for TimeoutStream<S>
where
    S: Read + Write,
{
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context,
        buf: &[u8],
    ) -> Poll<Result<usize, io::Error>> { unreachable!() 

}

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), io::Error>> { unreachable!() 

}

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context) -> Poll<Result<(), io::Error>> { unreachable!() 

}

    fn poll_write_vectored(
        self: Pin<&mut Self>,
        cx: &mut Context,
        bufs: &[io::IoSlice],
    ) -> Poll<io::Result<usize>> { unreachable!() 

}

    fn is_write_vectored(&self) -> bool { unreachable!() 

}
}

impl<S> Connection for TimeoutStream<S>
where
    S: Read + Write + Connection + Unpin,
{
    fn connected(&self) -> Connected { unreachable!() 

}
}

impl<S> Connection for Pin<Box<TimeoutStream<S>>>
where
    S: Read + Write + Connection + Unpin,
{
    fn connected(&self) -> Connected { unreachable!() 

}
}

pin_project! {
    /// A future which can be used to easily read available number of bytes to fill
    /// a buffer. Based on the internal [tokio::io::util::read::Read]
    struct ReadFut<'a, R: ?Sized> {
        reader: &'a mut R,
        buf: &'a mut [u8],
    }
}

/// Tries to read some bytes directly into the given `buf` in asynchronous
/// manner, returning a future type.
///
/// The returned future will resolve to both the I/O stream and the buffer
/// as well as the number of bytes read once the read operation is completed.
#[cfg(test)]
fn read<'a, R>(reader: &'a mut R, buf: &'a mut [u8]) -> ReadFut<'a, R>
where
    R: Read + Unpin + ?Sized,
{
    ReadFut { reader, buf }
}

impl<R> Future for ReadFut<'_, R>
where
    R: Read + Unpin + ?Sized,
{
    type Output = io::Result<usize>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<usize>> { unreachable!() 




}
}

#[cfg(test)]
trait ReadExt: Read {
    /// Pulls some bytes from this source into the specified buffer,
    /// returning how many bytes were read.
    fn read<'a>(&'a mut self, buf: &'a mut [u8]) -> ReadFut<'a, Self>
    where
        Self: Unpin,
    {
        read(self, buf)
    }
}

pin_project! {
    /// A future to write some of the buffer to an `AsyncWrite`.-
    struct WriteFut<'a, W: ?Sized> {
        writer: &'a mut W,
        buf: &'a [u8],
    }
}

/// Tries to write some bytes from the given `buf` to the writer in an
/// asynchronous manner, returning a future.
#[cfg(test)]
fn write<'a, W>(writer: &'a mut W, buf: &'a [u8]) -> WriteFut<'a, W>
where
    W: Write + Unpin + ?Sized,
{
    WriteFut { writer, buf }
}

impl<W> Future for WriteFut<'_, W>
where
    W: Write + Unpin + ?Sized,
{
    type Output = io::Result<usize>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<usize>> { unreachable!() 


}
}

#[cfg(test)]
trait WriteExt: Write {
    /// Writes a buffer into this writer, returning how many bytes were
    /// written.
    fn write<'a>(&'a mut self, src: &'a [u8]) -> WriteFut<'a, Self>
    where
        Self: Unpin,
    {
        write(self, src)
    }
}

#[cfg(test)]
impl<R> ReadExt for Pin<&mut TimeoutReader<R>>
where
    R: Read,
{
    fn read<'a>(&'a mut self, buf: &'a mut [u8]) -> ReadFut<'a, Self> {
        read(self, buf)
    }
}

#[cfg(test)]
impl<W> WriteExt for Pin<&mut TimeoutWriter<W>>
where
    W: Write,
{
    fn write<'a>(&'a mut self, src: &'a [u8]) -> WriteFut<'a, Self> {
        write(self, src)
    }
}

#[cfg(test)]
impl<S> ReadExt for Pin<&mut TimeoutStream<S>>
where
    S: Read + Write,
{
    fn read<'a>(&'a mut self, buf: &'a mut [u8]) -> ReadFut<'a, Self> {
        read(self, buf)
    }
}

#[cfg(test)]
impl<S> WriteExt for Pin<&mut TimeoutStream<S>>
where
    S: Read + Write,
{
    fn write<'a>(&'a mut self, src: &'a [u8]) -> WriteFut<'a, Self> {
        write(self, src)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use hyper_util::rt::TokioIo;
    use std::io::Write;
    use std::net::TcpListener;
    use std::thread;
    use tokio::net::TcpStream;
    use tokio::pin;

    pin_project! {
        struct DelayStream {
            #[pin]
            sleep: Sleep,
        }
    }

    impl DelayStream {
        fn new(until: Instant) -> Self {
            DelayStream {
                sleep: sleep_until(until),
            }
        }
    }

    impl Read for DelayStream {
        fn poll_read(
            self: Pin<&mut Self>,
            cx: &mut Context,
            _buf: ReadBufCursor,
        ) -> Poll<Result<(), io::Error>> {
            match self.project().sleep.poll(cx) {
                Poll::Ready(()) => Poll::Ready(Ok(())),
                Poll::Pending => Poll::Pending,
            }
        }
    }

    impl hyper::rt::Write for DelayStream {
        fn poll_write(
            self: Pin<&mut Self>,
            cx: &mut Context,
            buf: &[u8],
        ) -> Poll<Result<usize, io::Error>> {
            match self.project().sleep.poll(cx) {
                Poll::Ready(()) => Poll::Ready(Ok(buf.len())),
                Poll::Pending => Poll::Pending,
            }
        }

        fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context) -> Poll<Result<(), io::Error>> {
            Poll::Ready(Ok(()))
        }

        fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context) -> Poll<Result<(), io::Error>> {
            Poll::Ready(Ok(()))
        }
    }

    #[tokio::test]
    async fn read_timeout() {
        let reader = DelayStream::new(Instant::now() + Duration::from_millis(500));
        let mut reader = TimeoutReader::new(reader);
        reader.set_timeout(Some(Duration::from_millis(100)));
        pin!(reader);

        let r = reader.read(&mut [0, 1, 2]).await;
        assert_eq!(r.err().unwrap().kind(), io::ErrorKind::TimedOut);
    }

    #[tokio::test]
    async fn read_ok() {
        let reader = DelayStream::new(Instant::now() + Duration::from_millis(100));
        let mut reader = TimeoutReader::new(reader);
        reader.set_timeout(Some(Duration::from_millis(500)));
        pin!(reader);

        reader.read(&mut [0]).await.unwrap();
    }

    #[tokio::test]
    async fn write_timeout() {
        let writer = DelayStream::new(Instant::now() + Duration::from_millis(500));
        let mut writer = TimeoutWriter::new(writer);
        writer.set_timeout(Some(Duration::from_millis(100)));
        pin!(writer);

        let r = writer.write(&[0]).await;
        assert_eq!(r.err().unwrap().kind(), io::ErrorKind::TimedOut);
    }

    #[tokio::test]
    async fn write_ok() {
        let writer = DelayStream::new(Instant::now() + Duration::from_millis(100));
        let mut writer = TimeoutWriter::new(writer);
        writer.set_timeout(Some(Duration::from_millis(500)));
        pin!(writer);

        writer.write(&[0]).await.unwrap();
    }

    #[tokio::test]
    async fn tcp_read() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        thread::spawn(move || {
            let mut socket = listener.accept().unwrap().0;
            thread::sleep(Duration::from_millis(10));
            socket.write_all(b"f").unwrap();
            thread::sleep(Duration::from_millis(500));
            let _ = socket.write_all(b"f"); // this may hit an eof
        });

        let s = TcpStream::connect(&addr).await.unwrap();
        let s = TokioIo::new(s);
        let mut s = TimeoutStream::new(s);
        s.set_read_timeout(Some(Duration::from_millis(100)));
        pin!(s);
        s.read(&mut [0]).await.unwrap();
        let r = s.read(&mut [0]).await;

        match r {
            Ok(_) => panic!("unexpected success"),
            Err(ref e) if e.kind() == io::ErrorKind::TimedOut => (),
            Err(e) => panic!("{:?}", e),
        }
    }
}
