use futures_util::stream::BoxStream;
use futures_util::Stream;
use std::task::{Context, Poll};
use std::time::Duration;

use crate::{StreamMap, Timeout};

/// Represents a set of [Stream]s.
///
/// Each stream must finish within the specified time and the list never outgrows its capacity.
pub struct StreamSet<O> {
    id: u32,
    inner: StreamMap<u32, O>,
}

impl<O> StreamSet<O> {
    pub fn new(timeout: Duration, capacity: usize) -> Self { unreachable!() 




}
}

impl<O> StreamSet<O>
where
    O: Send + 'static,
{

    pub fn len(&self) -> usize { unreachable!() 

}

    pub fn is_empty(&self) -> bool { unreachable!() 

}


}
