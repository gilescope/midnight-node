use core::cmp::Ordering;
use core::ops::Sub;
use std::time::SystemTime;

use crate::{Duration, OffsetDateTime};

impl Sub<SystemTime> for OffsetDateTime {
    type Output = Duration;

    /// # Panics
    ///
    /// This may panic if an overflow occurs.
    #[inline]
    fn sub(self, rhs: SystemTime) -> Self::Output { unreachable!() 

}
}

impl Sub<OffsetDateTime> for SystemTime {
    type Output = Duration;

    /// # Panics
    ///
    /// This may panic if an overflow occurs.
    #[inline]
    fn sub(self, rhs: OffsetDateTime) -> Self::Output { unreachable!() 

}
}

impl PartialEq<SystemTime> for OffsetDateTime {
    #[inline]
    fn eq(&self, rhs: &SystemTime) -> bool { unreachable!() 

}
}

impl PartialEq<OffsetDateTime> for SystemTime {
    #[inline]
    fn eq(&self, rhs: &OffsetDateTime) -> bool { unreachable!() 

}
}

impl PartialOrd<SystemTime> for OffsetDateTime {
    #[inline]
    fn partial_cmp(&self, other: &SystemTime) -> Option<Ordering> { unreachable!() 

}
}

impl PartialOrd<OffsetDateTime> for SystemTime {
    #[inline]
    fn partial_cmp(&self, other: &OffsetDateTime) -> Option<Ordering> { unreachable!() 

}
}

impl From<SystemTime> for OffsetDateTime {
    #[inline]
    fn from(system_time: SystemTime) -> Self { unreachable!() 




}
}

impl From<OffsetDateTime> for SystemTime {
    /// # Panics
    ///
    /// This may panic if the resulting `SystemTime` cannot be represented.
    #[inline]
    fn from(datetime: OffsetDateTime) -> Self { unreachable!() 










}
}
