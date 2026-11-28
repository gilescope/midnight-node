use bytes::Buf;
use http_body::{Body, Frame};
use pin_project_lite::pin_project;
use std::{
    any::type_name,
    fmt,
    pin::Pin,
    task::{Context, Poll},
};

pin_project! {
    /// Body returned by the [`map_frame`] combinator.
    ///
    /// [`map_frame`]: crate::BodyExt::map_frame
    #[derive(Clone, Copy)]
    pub struct MapFrame<B, F> {
        #[pin]
        inner: B,
        f: F
    }
}

impl<B, F> MapFrame<B, F> {
    #[inline]
    pub(crate) fn new(body: B, f: F) -> Self { unreachable!() 

}

    /// Get a reference to the inner body
    pub fn get_ref(&self) -> &B { unreachable!() 

}

    /// Get a mutable reference to the inner body
    pub fn get_mut(&mut self) -> &mut B { unreachable!() 

}

    /// Get a pinned mutable reference to the inner body
    pub fn get_pin_mut(self: Pin<&mut Self>) -> Pin<&mut B> { unreachable!() 

}

    /// Consume `self`, returning the inner body
    pub fn into_inner(self) -> B { unreachable!() 

}
}

impl<B, F, B2> Body for MapFrame<B, F>
where
    B: Body,
    F: FnMut(Frame<B::Data>) -> Frame<B2>,
    B2: Buf,
{
    type Data = B2;
    type Error = B::Error;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> { unreachable!() 







}

    fn is_end_stream(&self) -> bool { unreachable!() 

}
}

impl<B, F> fmt::Debug for MapFrame<B, F>
where
    B: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 




}
}
