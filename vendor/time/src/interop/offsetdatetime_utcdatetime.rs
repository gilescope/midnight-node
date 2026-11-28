use core::cmp::Ordering;
use core::ops::Sub;

use crate::{Duration, OffsetDateTime, UtcDateTime};

impl Sub<OffsetDateTime> for UtcDateTime {
    type Output = Duration;

    /// # Panics
    ///
    /// This may panic if an overflow occurs.
    #[inline]
    #[track_caller]
    fn sub(self, rhs: OffsetDateTime) -> Self::Output { unreachable!() 

}
}

impl Sub<UtcDateTime> for OffsetDateTime {
    type Output = Duration;

    /// # Panics
    ///
    /// This may panic if an overflow occurs.
    #[inline]
    #[track_caller]
    fn sub(self, rhs: UtcDateTime) -> Self::Output { unreachable!() 

}
}

impl PartialEq<OffsetDateTime> for UtcDateTime {
    #[inline]
    fn eq(&self, other: &OffsetDateTime) -> bool { unreachable!() 

}
}

impl PartialEq<UtcDateTime> for OffsetDateTime {
    #[inline]
    fn eq(&self, other: &UtcDateTime) -> bool { unreachable!() 

}
}

impl PartialOrd<OffsetDateTime> for UtcDateTime {
    #[inline]
    fn partial_cmp(&self, other: &OffsetDateTime) -> Option<Ordering> { unreachable!() 

}
}

impl PartialOrd<UtcDateTime> for OffsetDateTime {
    #[inline]
    fn partial_cmp(&self, other: &UtcDateTime) -> Option<Ordering> { unreachable!() 

}
}

impl From<OffsetDateTime> for UtcDateTime {
    /// # Panics
    ///
    /// This may panic if an overflow occurs.
    #[inline]
    #[track_caller]
    fn from(datetime: OffsetDateTime) -> Self { unreachable!() 

}
}

impl From<UtcDateTime> for OffsetDateTime {
    /// # Panics
    ///
    /// This may panic if an overflow occurs.
    #[inline]
    #[track_caller]
    fn from(datetime: UtcDateTime) -> Self { unreachable!() 

}
}
