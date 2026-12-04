use bytes::Buf;
use http_body::{Body, Frame};
use pin_project_lite::pin_project;
use std::{
    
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


    /// Consume `self`, returning the inner body
    pub fn into_inner(self) -> B { unreachable!() 

}
}


impl<B, F> fmt::Debug for MapFrame<B, F>
where
    B: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 




}
}
