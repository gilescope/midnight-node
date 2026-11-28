use core::cmp::Ordering;
use core::ops::Sub;
use std::time::SystemTime;

use crate::{Duration, UtcDateTime};

impl Sub<SystemTime> for UtcDateTime {
    type Output = Duration;

    /// # Panics
    ///
    /// This may panic if an overflow occurs.
    #[inline]
    #[track_caller]
    fn sub(self, rhs: SystemTime) -> Self::Output { unreachable!() 

}
}

impl Sub<UtcDateTime> for SystemTime {
    type Output = Duration;

    /// # Panics
    ///
    /// This may panic if an overflow occurs.
    #[inline]
    #[track_caller]
    fn sub(self, rhs: UtcDateTime) -> Self::Output { unreachable!() 

}
}

impl PartialEq<SystemTime> for UtcDateTime {
    #[inline]
    fn eq(&self, rhs: &SystemTime) -> bool { unreachable!() 

}
}

impl PartialEq<UtcDateTime> for SystemTime {
    #[inline]
    fn eq(&self, rhs: &UtcDateTime) -> bool { unreachable!() 

}
}

impl PartialOrd<SystemTime> for UtcDateTime {
    #[inline]
    fn partial_cmp(&self, other: &SystemTime) -> Option<Ordering> { unreachable!() 

}
}

impl PartialOrd<UtcDateTime> for SystemTime {
    #[inline]
    fn partial_cmp(&self, other: &UtcDateTime) -> Option<Ordering> { unreachable!() 

}
}

impl From<SystemTime> for UtcDateTime {
    #[inline]
    fn from(system_time: SystemTime) -> Self { unreachable!() 




}
}

impl From<UtcDateTime> for SystemTime {
    /// # Panics
    ///
    /// This may panic if the resulting `SystemTime` cannot be represented.
    #[inline]
    fn from(datetime: UtcDateTime) -> Self { unreachable!() 










}
}
