use super::{ClassifiedResponse, ClassifyEos, ClassifyResponse};
use http::{HeaderMap, Response};
use std::fmt;

/// Response classifier that transforms the failure class of some other
/// classifier.
///
/// Created with [`ClassifyResponse::map_failure_class`] or
/// [`ClassifyEos::map_failure_class`].
#[derive(Clone, Copy)]
pub struct MapFailureClass<C, F> {
    inner: C,
    f: F,
}

impl<C, F> MapFailureClass<C, F> {
    pub(super) fn new(classify: C, f: F) -> Self { unreachable!() 

}
}

impl<C, F> fmt::Debug for MapFailureClass<C, F>
where
    C: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 




}
}


