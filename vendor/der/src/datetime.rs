//! Date and time functionality shared between various ASN.1 types
//! (e.g. `GeneralizedTime`, `UTCTime`)

// Adapted from the `humantime` crate.
// Copyright (c) 2016 The humantime Developers
// Released under the MIT OR Apache 2.0 licenses

use crate::{Error, ErrorKind, Result, Tag, Writer};
use core::{fmt, str::FromStr, time::Duration};

#[cfg(feature = "std")]
use std::time::{SystemTime, UNIX_EPOCH};

use const_range::const_contains_u8;
#[cfg(feature = "time")]
use time::PrimitiveDateTime;

/// Minimum year allowed in [`DateTime`] values.
const MIN_YEAR: u16 = 1970;

/// Maximum duration since `UNIX_EPOCH` which can be represented as a
/// [`DateTime`] (non-inclusive).
///
/// This corresponds to: 9999-12-31T23:59:59Z
const MAX_UNIX_DURATION: Duration = Duration::from_secs(253_402_300_799);

/// Date-and-time type shared by multiple ASN.1 types
/// (e.g. `GeneralizedTime`, `UTCTime`).
///
/// Following conventions from RFC 5280, this type is always Z-normalized
/// (i.e. represents a UTC time). However, it isn't named "UTC time" in order
/// to prevent confusion with ASN.1 `UTCTime`.
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub struct DateTime {
    /// Full year (e.g. 2000).
    ///
    /// Must be >=1970 to permit positive conversions to Unix time.
    year: u16,

    /// Month (1-12)
    month: u8,

    /// Day of the month (1-31)
    day: u8,

    /// Hour (0-23)
    hour: u8,

    /// Minutes (0-59)
    minutes: u8,

    /// Seconds (0-59)
    seconds: u8,

    /// [`Duration`] since the Unix epoch.
    unix_duration: Duration,
}

impl DateTime {
    /// This is the maximum date represented by the [`DateTime`]
    /// This corresponds to: 9999-12-31T23:59:59Z
    pub const INFINITY: DateTime = DateTime {
        year: 9999,
        month: 12,
        day: 31,
        hour: 23,
        minutes: 59,
        seconds: 59,
        unix_duration: MAX_UNIX_DURATION,
    };

    /// Create a new [`DateTime`] from the given UTC time components.
    ///
    /// # Errors
    /// Returns [`Error`] with [`ErrorKind::DateTime`] in the event the date is invalid.
    pub const fn new(
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minutes: u8,
        seconds: u8,
    ) -> Result<Self> {
        match Self::from_ymd_hms(year, month, day, hour, minutes, seconds) {
            Some(date) => Ok(date),
            None => Err(Error::from_kind(ErrorKind::DateTime)),
        }
    }

    /// Create a new [`DateTime`] from the given UTC time components.
    ///
    /// Returns `None` if the value is outside the supported date range.
    // TODO(tarcieri): checked arithmetic
    #[allow(clippy::arithmetic_side_effects)]
    pub(crate) const fn from_ymd_hms(
        year: u16,
        month: u8,
        day: u8,
        hour: u8,
        minutes: u8,
        seconds: u8,
    ) -> Option<Self> {
        // Basic validation of the components.
        if year < MIN_YEAR
            || !const_contains_u8(1..=12, month)
            || !const_contains_u8(1..=31, day)
            || !const_contains_u8(0..=23, hour)
            || !const_contains_u8(0..=59, minutes)
            || !const_contains_u8(0..=59, seconds)
        {
            return None;
        }

        let leap_years =
            ((year - 1) - 1968) / 4 - ((year - 1) - 1900) / 100 + ((year - 1) - 1600) / 400;

        let is_leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);

        let (mut ydays, mdays): (u16, u8) = match month {
            1 => (0, 31),
            2 if is_leap_year => (31, 29),
            2 => (31, 28),
            3 => (59, 31),
            4 => (90, 30),
            5 => (120, 31),
            6 => (151, 30),
            7 => (181, 31),
            8 => (212, 31),
            9 => (243, 30),
            10 => (273, 31),
            11 => (304, 30),
            12 => (334, 31),
            _ => return None,
        };

        if day > mdays || day == 0 {
            return None;
        }

        ydays += day as u16 - 1;

        if is_leap_year && month > 2 {
            ydays += 1;
        }

        let days = ((year - 1970) as u64) * 365 + leap_years as u64 + ydays as u64;
        let time = seconds as u64 + (minutes as u64 * 60) + (hour as u64 * 3600);
        let unix_duration = Duration::from_secs(time + days * 86400);

        if unix_duration.as_secs() > MAX_UNIX_DURATION.as_secs() {
            return None;
        }

        Some(Self {
            year,
            month,
            day,
            hour,
            minutes,
            seconds,
            unix_duration,
        })
    }

    /// Compute a [`DateTime`] from the given [`Duration`] since the `UNIX_EPOCH`.
    ///
    /// # Errors
    /// Returns error if the value is outside the supported date range.
    // TODO(tarcieri): checked arithmetic
    #[allow(clippy::arithmetic_side_effects)]
    pub fn from_unix_duration(unix_duration: Duration) -> Result<Self> { unreachable!() 









































































}

    /// Get the year.
    #[must_use]
    pub fn year(&self) -> u16 { unreachable!() 

}

    /// Get the month.
    #[must_use]
    pub fn month(&self) -> u8 { unreachable!() 

}

    /// Get the day.
    #[must_use]
    pub fn day(&self) -> u8 { unreachable!() 

}

    /// Get the hour.
    #[must_use]
    pub fn hour(&self) -> u8 { unreachable!() 

}

    /// Get the minutes.
    #[must_use]
    pub fn minutes(&self) -> u8 { unreachable!() 

}

    /// Get the seconds.
    #[must_use]
    pub fn seconds(&self) -> u8 { unreachable!() 

}

    /// Compute [`Duration`] since `UNIX_EPOCH` from the given calendar date.
    #[must_use]
    pub fn unix_duration(&self) -> Duration { unreachable!() 

}

    /// Instantiate from [`SystemTime`].
    ///
    /// # Errors
    /// If a time conversion error occurred.
    #[cfg(feature = "std")]
    pub fn from_system_time(time: SystemTime) -> Result<Self> { unreachable!() 



}

    /// Convert to [`SystemTime`].
    #[cfg(feature = "std")]
    #[must_use]
    pub fn to_system_time(&self) -> SystemTime { unreachable!() 

}
}

impl FromStr for DateTime {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> { unreachable!() 


































}
}

impl fmt::Display for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 





}
}

#[cfg(feature = "std")]
impl From<DateTime> for SystemTime {
    fn from(time: DateTime) -> SystemTime { unreachable!() 

}
}

#[cfg(feature = "std")]
impl From<&DateTime> for SystemTime {
    fn from(time: &DateTime) -> SystemTime { unreachable!() 

}
}

#[cfg(feature = "std")]
impl TryFrom<SystemTime> for DateTime {
    type Error = Error;

    fn try_from(time: SystemTime) -> Result<DateTime> { unreachable!() 

}
}

#[cfg(feature = "std")]
impl TryFrom<&SystemTime> for DateTime {
    type Error = Error;

    fn try_from(time: &SystemTime) -> Result<DateTime> { unreachable!() 

}
}

#[cfg(feature = "time")]
impl TryFrom<DateTime> for PrimitiveDateTime {
    type Error = Error;

    fn try_from(time: DateTime) -> Result<PrimitiveDateTime> { unreachable!() 





}
}

#[cfg(feature = "time")]
impl TryFrom<PrimitiveDateTime> for DateTime {
    type Error = Error;

    fn try_from(time: PrimitiveDateTime) -> Result<DateTime> { unreachable!() 








}
}

// Implement by hand because the derive would create invalid values.
// Use the conversion from Duration to create a valid value.
#[cfg(feature = "arbitrary")]
impl<'a> arbitrary::Arbitrary<'a> for DateTime {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> { unreachable!() 





}

    fn size_hint(depth: usize) -> (usize, Option<usize>) { unreachable!() 

}
}

/// Decode 2-digit decimal value
// TODO(tarcieri): checked arithmetic
#[allow(clippy::arithmetic_side_effects)]
pub(crate) fn decode_decimal(tag: Tag, hi: u8, lo: u8) -> Result<u8> { unreachable!() 





}

/// Encode 2-digit decimal value
pub(crate) fn encode_decimal<W>(writer: &mut W, tag: Tag, value: u8) -> Result<()>
where
    W: Writer + ?Sized,
{ unreachable!() 








}

/// Decode 4-digit year.
// TODO(tarcieri): checked arithmetic
#[allow(clippy::arithmetic_side_effects)]
fn decode_year(year: [u8; 4]) -> Result<u16> { unreachable!() 




}

mod const_range {
    use core::ops::RangeInclusive;

    /// const [`RangeInclusive::contains`]
    #[inline]
    pub const fn const_contains_u8(range: RangeInclusive<u8>, item: u8) -> bool {
        item >= *range.start() && item <= *range.end()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::DateTime;

    /// Ensure a day is OK
    fn is_date_valid(year: u16, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> bool {
        DateTime::new(year, month, day, hour, minute, second).is_ok()
    }

    #[test]
    fn feb_leap_year_handling() {
        assert!(is_date_valid(2000, 2, 29, 0, 0, 0));
        assert!(!is_date_valid(2001, 2, 29, 0, 0, 0));
        assert!(!is_date_valid(2100, 2, 29, 0, 0, 0));
    }

    #[test]
    fn invalid_dates() {
        assert!(!is_date_valid(2, 3, 25, 0, 0, 0));

        assert!(is_date_valid(1970, 1, 26, 0, 0, 0));
        assert!(!is_date_valid(1969, 1, 26, 0, 0, 0));
        assert!(!is_date_valid(1968, 1, 26, 0, 0, 0));
        assert!(!is_date_valid(1600, 1, 26, 0, 0, 0));

        assert!(is_date_valid(2039, 2, 27, 0, 0, 0));
        assert!(!is_date_valid(2039, 2, 27, 255, 0, 0));
        assert!(!is_date_valid(2039, 2, 27, 0, 255, 0));
        assert!(!is_date_valid(2039, 2, 27, 0, 0, 255));

        assert!(is_date_valid(2055, 12, 31, 0, 0, 0));
        assert!(is_date_valid(2055, 12, 31, 23, 0, 0));
        assert!(!is_date_valid(2055, 12, 31, 24, 0, 0));
        assert!(is_date_valid(2055, 12, 31, 0, 59, 0));
        assert!(!is_date_valid(2055, 12, 31, 0, 60, 0));
        assert!(is_date_valid(2055, 12, 31, 0, 0, 59));
        assert!(!is_date_valid(2055, 12, 31, 0, 0, 60));
    }

    #[test]
    fn from_str() {
        let datetime = "2001-01-02T12:13:14Z".parse::<DateTime>().unwrap();
        assert_eq!(datetime.year(), 2001);
        assert_eq!(datetime.month(), 1);
        assert_eq!(datetime.day(), 2);
        assert_eq!(datetime.hour(), 12);
        assert_eq!(datetime.minutes(), 13);
        assert_eq!(datetime.seconds(), 14);
    }

    #[cfg(feature = "alloc")]
    #[test]
    fn display() {
        use alloc::string::ToString;
        let datetime = DateTime::new(2001, 1, 2, 12, 13, 14).unwrap();
        assert_eq!(&datetime.to_string(), "2001-01-02T12:13:14Z");
    }
}
