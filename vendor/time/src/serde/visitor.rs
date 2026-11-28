//! Serde visitor for various types.

use core::fmt;
use core::marker::PhantomData;

#[cfg(feature = "parsing")]
use serde_core::Deserializer;
use serde_core::de;

#[cfg(feature = "parsing")]
use super::{
    DATE_FORMAT, OFFSET_DATE_TIME_FORMAT, PRIMITIVE_DATE_TIME_FORMAT, TIME_FORMAT,
    UTC_DATE_TIME_FORMAT, UTC_OFFSET_FORMAT,
};
use crate::error::ComponentRange;
#[cfg(feature = "parsing")]
use crate::format_description::well_known::*;
use crate::{
    Date, Duration, Month, OffsetDateTime, PrimitiveDateTime, Time, UtcDateTime, UtcOffset, Weekday,
};

/// A serde visitor for various types.
pub(super) struct Visitor<T>(pub(super) PhantomData<T>)
where
    T: ?Sized;

impl<'a> de::Visitor<'a> for Visitor<Date> {
    type Value = Date;

    #[inline]
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    #[cfg(feature = "parsing")]
    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<Date, E>
    where
        E: de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_seq<A>(self, mut seq: A) -> Result<Date, A::Error>
    where
        A: de::SeqAccess<'a>,
    { unreachable!() 



}
}

impl<'a> de::Visitor<'a> for Visitor<Duration> {
    type Value = Duration;

    #[inline]
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<Duration, E>
    where
        E: de::Error,
    { unreachable!() 



















}

    #[inline]
    fn visit_seq<A>(self, mut seq: A) -> Result<Duration, A::Error>
    where
        A: de::SeqAccess<'a>,
    { unreachable!() 



}
}

impl<'a> de::Visitor<'a> for Visitor<OffsetDateTime> {
    type Value = OffsetDateTime;

    #[inline]
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    #[cfg(feature = "parsing")]
    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<OffsetDateTime, E>
    where
        E: de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_seq<A>(self, mut seq: A) -> Result<OffsetDateTime, A::Error>
    where
        A: de::SeqAccess<'a>,
    { unreachable!() 

















}
}

impl<'a> de::Visitor<'a> for Visitor<PrimitiveDateTime> {
    type Value = PrimitiveDateTime;

    #[inline]
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    #[cfg(feature = "parsing")]
    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<PrimitiveDateTime, E>
    where
        E: de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_seq<A>(self, mut seq: A) -> Result<PrimitiveDateTime, A::Error>
    where
        A: de::SeqAccess<'a>,
    { unreachable!() 










}
}

impl<'a> de::Visitor<'a> for Visitor<UtcDateTime> {
    type Value = UtcDateTime;

    #[inline]
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    #[cfg(feature = "parsing")]
    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<UtcDateTime, E>
    where
        E: de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_seq<A>(self, mut seq: A) -> Result<UtcDateTime, A::Error>
    where
        A: de::SeqAccess<'a>,
    { unreachable!() 











}
}

impl<'a> de::Visitor<'a> for Visitor<Time> {
    type Value = Time;

    #[inline]
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    #[cfg(feature = "parsing")]
    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<Time, E>
    where
        E: de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_seq<A>(self, mut seq: A) -> Result<Time, A::Error>
    where
        A: de::SeqAccess<'a>,
    { unreachable!() 






}
}

impl<'a> de::Visitor<'a> for Visitor<UtcOffset> {
    type Value = UtcOffset;

    #[inline]
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    #[cfg(feature = "parsing")]
    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<UtcOffset, E>
    where
        E: de::Error,
    { unreachable!() 

}

    #[inline]
    fn visit_seq<A>(self, mut seq: A) -> Result<UtcOffset, A::Error>
    where
        A: de::SeqAccess<'a>,
    { unreachable!() 












}
}

impl de::Visitor<'_> for Visitor<Weekday> {
    type Value = Weekday;

    #[inline]
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<Weekday, E>
    where
        E: de::Error,
    { unreachable!() 










}

    #[inline]
    fn visit_u64<E>(self, value: u64) -> Result<Weekday, E>
    where
        E: de::Error,
    { unreachable!() 













}
}

impl de::Visitor<'_> for Visitor<Month> {
    type Value = Month;

    #[inline]
    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

    #[inline]
    fn visit_str<E>(self, value: &str) -> Result<Month, E>
    where
        E: de::Error,
    { unreachable!() 















}

    #[inline]
    fn visit_u64<E>(self, value: u64) -> Result<Month, E>
    where
        E: de::Error,
    { unreachable!() 


















}
}

/// Implement a visitor for a well-known format.
macro_rules! well_known {
    ($article:literal, $name:literal, $($ty:tt)+) => {
        #[cfg(feature = "parsing")]
        impl de::Visitor<'_> for Visitor<$($ty)+> {
            type Value = OffsetDateTime;

            #[inline]
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(concat!($article, " ", $name, "-formatted `OffsetDateTime`"))
            }

            #[inline]
            fn visit_str<E>(self, value: &str) -> Result<OffsetDateTime, E>
            where
                E: de::Error,
            {
                OffsetDateTime::parse(value, &$($ty)+).map_err(E::custom)
            }
        }

        #[cfg(feature = "parsing")]
        impl<'a> de::Visitor<'a> for Visitor<Option<$($ty)+>> {
            type Value = Option<OffsetDateTime>;

            #[inline]
            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(concat!(
                    $article,
                    " ",
                    $name,
                    "-formatted `Option<OffsetDateTime>`"
                ))
            }

            #[inline]
            fn visit_some<D>(self, deserializer: D) -> Result<Option<OffsetDateTime>, D::Error>
            where
                D: Deserializer<'a>,
            {
                deserializer
                    .deserialize_any(Visitor::<$($ty)+>(PhantomData))
                    .map(Some)
            }

            #[inline]
            fn visit_none<E>(self) -> Result<Option<OffsetDateTime>, E>
            where
                E: de::Error,
            {
                Ok(None)
            }

            #[inline]
            fn visit_unit<E>(self) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(None)
            }
        }
    };
}

well_known!("an", "RFC2822", Rfc2822);
well_known!("an", "RFC3339", Rfc3339);
well_known!(
    "an",
    "ISO 8601",
    Iso8601::<{ super::iso8601::SERDE_CONFIG }>
);
