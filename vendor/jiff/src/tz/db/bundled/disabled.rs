use crate::tz::{TimeZone, TimeZoneNameIter};

#[derive(Clone)]
pub(crate) struct Database;

impl Database {
    pub(crate) fn new() -> Database { unreachable!() 

}

    pub(crate) fn reset(&self) {}

    pub(crate) fn get(&self, _query: &str) -> Option<TimeZone> { unreachable!() 

}

    pub(crate) fn available<'d>(&'d self) -> TimeZoneNameIter<'d> { unreachable!() 

}

    pub(crate) fn is_definitively_empty(&self) -> bool { unreachable!() 

}
}

impl core::fmt::Debug for Database {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result { unreachable!() 

}
}
