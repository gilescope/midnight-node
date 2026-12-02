//! ASN.1 `UTCTime` support.

use crate::{
    DecodeValue, EncodeValue, Error, ErrorKind, FixedTag, Header, Length, Reader, Result, Tag,
    ValueOrd, Writer,
    datetime::{self, DateTime},
};
use core::{cmp::Ordering, time::Duration};

#[cfg(feature = "std")]
use std::time::SystemTime;

/// ASN.1 `UTCTime` type.
///
/// This type implements the validity requirements specified in
/// [RFC 5280 Section 4.1.2.5.1][1], namely:
///
/// > For the purposes of this profile, UTCTime values MUST be expressed in
/// > Greenwich Mean Time (Zulu) and MUST include seconds (i.e., times are
/// > `YYMMDDHHMMSSZ`), even where the number of seconds is zero.  Conforming
/// > systems MUST interpret the year field (`YY`) as follows:
/// >
/// > - Where `YY` is greater than or equal to 50, the year SHALL be
/// >   interpreted as `19YY`; and
/// > - Where `YY` is less than 50, the year SHALL be interpreted as `20YY`.
///
/// Note: Due to common operations working on `UNIX_EPOCH` [`UtcTime`]s are
/// only supported for the years 1970-2049.
///
/// [1]: https://tools.ietf.org/html/rfc5280#section-4.1.2.5.1
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub struct UtcTime(DateTime);

impl UtcTime {
    /// Length of an RFC 5280-flavored ASN.1 DER-encoded [`UtcTime`].
    pub const LENGTH: usize = 13;

    /// Maximum year that can be represented as a `UTCTime`.
    pub const MAX_YEAR: u16 = 2049;

    /// Create a [`UtcTime`] from a [`DateTime`].
    ///
    /// # Errors
    /// Returns [`Error`] in the event `datetime` has a year that exceeds [`UtcTime::MAX_YEAR`].
    pub fn from_date_time(datetime: DateTime) -> Result<Self> { unreachable!() 





}

    /// Convert this [`UtcTime`] into a [`DateTime`].
    #[must_use]
    pub fn to_date_time(&self) -> DateTime { unreachable!() 

}

    /// Create a new [`UtcTime`] given a [`Duration`] since `UNIX_EPOCH`
    /// (a.k.a. "Unix time")
    ///
    /// # Errors
    /// If [`DateTime`] couldn't be created from `unix_duration` successfully.
    pub fn from_unix_duration(unix_duration: Duration) -> Result<Self> { unreachable!() 

}

    /// Get the duration of this timestamp since `UNIX_EPOCH`.
    #[must_use]
    pub fn to_unix_duration(&self) -> Duration { unreachable!() 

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

impl_any_conversions!(UtcTime);

impl<'a> DecodeValue<'a> for UtcTime {
    type Error = Error;

    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { unreachable!() 













































}
}

impl EncodeValue for UtcTime {
    fn value_len(&self) -> Result<Length> { unreachable!() 

}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 















}
}

impl FixedTag for UtcTime {
    const TAG: Tag = Tag::UtcTime;
}

/// Compares the `YYMMDDHHMMSSZ` encodings (X.690 11.6 orders `SET OF` components by their
/// encodings), which differs from [`Ord`] (chronological) across 2000: `000101000000Z`
/// (2000) sorts before `991231235959Z` (1999).
impl ValueOrd for UtcTime {
    fn value_cmp(&self, other: &Self) -> Result<Ordering> { unreachable!() 














}
}

impl From<&UtcTime> for UtcTime {
    fn from(value: &UtcTime) -> UtcTime { unreachable!() 

}
}

impl From<UtcTime> for DateTime {
    fn from(utc_time: UtcTime) -> DateTime { unreachable!() 

}
}

impl From<&UtcTime> for DateTime {
    fn from(utc_time: &UtcTime) -> DateTime { unreachable!() 

}
}

impl TryFrom<DateTime> for UtcTime {
    type Error = Error;

    fn try_from(datetime: DateTime) -> Result<Self> { unreachable!() 

}
}

impl TryFrom<&DateTime> for UtcTime {
    type Error = Error;

    fn try_from(datetime: &DateTime) -> Result<Self> { unreachable!() 

}
}

#[cfg(feature = "std")]
impl From<UtcTime> for SystemTime {
    fn from(utc_time: UtcTime) -> SystemTime { unreachable!() 

}
}

// Implement by hand because the derive would create invalid values.
// Use the conversion from DateTime to create a valid value.
// The DateTime type has a way bigger range of valid years than UtcTime,
// so the DateTime year is mapped into a valid range to throw away less inputs.
#[cfg(feature = "arbitrary")]
#[allow(clippy::unwrap_in_result)]
impl<'a> arbitrary::Arbitrary<'a> for UtcTime {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> { unreachable!() 




















}

    fn size_hint(depth: usize) -> (usize, Option<usize>) { unreachable!() 

}
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::UtcTime;
    use crate::{Decode, DerOrd, Encode, SliceWriter, ValueOrd};
    use core::cmp::Ordering;
    use hex_literal::hex;

    #[test]
    fn value_ord_is_encoding_order() {
        // 1999-12-31 encodes as "99...", 2000-01-01 as "00...": X.690 11.6 puts 2000 first.
        let y1999 = UtcTime::from_der(&hex!("170d 3939313233313233353935395a")).unwrap();
        let y2000 = UtcTime::from_der(&hex!("170d 3030303130313030303030305a")).unwrap();
        assert!(y1999 < y2000); // `Ord` stays chronological
        assert_eq!(y2000.value_cmp(&y1999), Ok(Ordering::Less));
        assert_eq!(y2000.der_cmp(&y1999), Ok(Ordering::Less));
        assert_eq!(y1999.value_cmp(&y1999), Ok(Ordering::Equal));
    }

    #[test]
    fn round_trip_vector() {
        let example_bytes = hex!("17 0d 39 31 30 35 30 36 32 33 34 35 34 30 5a");
        let utc_time = UtcTime::from_der(&example_bytes).unwrap();
        assert_eq!(utc_time.to_unix_duration().as_secs(), 673573540);

        let mut buf = [0u8; 128];
        let mut writer = SliceWriter::new(&mut buf);
        utc_time.encode(&mut writer).unwrap();
        assert_eq!(example_bytes, writer.finish().unwrap());
    }
}
