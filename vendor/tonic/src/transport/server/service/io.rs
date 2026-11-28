use crate::transport::server::Connected;
use std::io;
use std::io::IoSlice;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
#[cfg(feature = "_tls-any")]
use tokio_rustls::server::TlsStream;
use tower_layer::Layer;
use tower_service::Service;

#[derive(Debug, Clone)]
pub(crate) struct ConnectInfoLayer<T> {
    connect_info: T,
}

impl<T> ConnectInfoLayer<T> {
    pub(crate) fn new(connect_info: T) -> Self { unreachable!() 

}
}

impl<S, T> Layer<S> for ConnectInfoLayer<T>
where
    T: Clone,
{
    type Service = ConnectInfo<S, T>;

    fn layer(&self, inner: S) -> Self::Service { unreachable!() 

}
}

#[derive(Debug, Clone)]
pub(crate) struct ConnectInfo<S, T> {
    inner: S,
    connect_info: T,
}

impl<S, T> ConnectInfo<S, T> {
    fn new(inner: S, connect_info: T) -> Self { unreachable!() 




}
}

impl<S, IO, ReqBody> Service<http::Request<ReqBody>> for ConnectInfo<S, ServerIoConnectInfo<IO>>
where
    S: Service<http::Request<ReqBody>>,
    IO: Connected,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> { unreachable!() 

}

    fn call(&mut self, mut req: http::Request<ReqBody>) -> Self::Future { unreachable!() 











}
}

pub(crate) enum ServerIo<IO> {
    Io(IO),
    #[cfg(feature = "_tls-any")]
    TlsIo(Box<TlsStream<IO>>),
}

pub(crate) enum ServerIoConnectInfo<IO: Connected> {
    Io(<IO as Connected>::ConnectInfo),
    #[cfg(feature = "_tls-any")]
    TlsIo(<TlsStream<IO> as Connected>::ConnectInfo),
}

impl<IO: Connected> Clone for ServerIoConnectInfo<IO> {
    fn clone(&self) -> Self { unreachable!() 





}
}

impl<IO> ServerIo<IO> {
    pub(in crate::transport) fn new_io(io: IO) -> Self { unreachable!() 

}

    #[cfg(feature = "_tls-any")]
    pub(in crate::transport) fn new_tls_io(io: TlsStream<IO>) -> Self { unreachable!() 

}

    pub(in crate::transport) fn connect_info(&self) -> ServerIoConnectInfo<IO>
    where
        IO: Connected,
    { unreachable!() 





}
}

impl<IO> AsyncRead for ServerIo<IO>
where
    IO: AsyncWrite + AsyncRead + Unpin,
{
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> { unreachable!() 





}
}

impl<IO> AsyncWrite for ServerIo<IO>
where
    IO: AsyncWrite + AsyncRead + Unpin,
{
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> { unreachable!() 





}

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> { unreachable!() 





}

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> { unreachable!() 





}

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[IoSlice<'_>],
    ) -> Poll<Result<usize, io::Error>> { unreachable!() 





}

    fn is_write_vectored(&self) -> bool { unreachable!() 





}
}
