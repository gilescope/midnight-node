use std::{ffi::CString, marker::PhantomData};

/// See the [Event API] documentation.
///
/// [Event API]: https://www.intel.com/content/www/us/en/develop/documentation/vtune-help/top/api-support/instrumentation-and-tracing-technology-apis/instrumentation-tracing-technology-api-reference/event-api.html
///
/// ```
/// let event = ittapi::Event::new("foo");
/// {
///   let span = event.start();
///   // do some work...
///   // ...the event is stopped when `span` is dropped
/// }
/// ```
pub struct Event(ittapi_sys::__itt_event);
impl Event {
    /// Create the event.
    #[must_use]
    pub fn new(name: &str) -> Self { unreachable!() 
















}

    /// Start the event.
    ///
    /// # Panics
    ///
    /// This will panic if the ITT library cannot start the event.
    #[must_use]
    pub fn start(&self) -> StartedEvent { unreachable!() 








}
}

pub struct StartedEvent<'a> {
    event: ittapi_sys::__itt_event,
    phantom: PhantomData<&'a mut ()>,
}

impl StartedEvent<'_> {
    /// End the event.
    #[allow(clippy::unused_self)]
    pub fn end(self) { unreachable!() 


}
}

impl<'a> Drop for StartedEvent<'a> {
    fn drop(&mut self) { unreachable!() 




}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanity() {
        let event = Event::new("test");
        let _started_event = event.start();
        // Dropping `started_event` ends the event.
    }
}
