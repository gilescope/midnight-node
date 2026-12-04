//! Deserialization support for [`Spanned`]

use serde_core::de::IntoDeserializer as _;
use serde_core::de::value::BorrowedStrDeserializer;

use crate::Spanned;


/// Deserializer / format support for emitting [`Spanned`]
pub struct SpannedDeserializer<'de, T, E>
where
    T: serde_core::de::IntoDeserializer<'de, E>,
    E: serde_core::de::Error,
{
    start: Option<usize>,
    end: Option<usize>,
    value: Option<T>,
    _lifetime: core::marker::PhantomData<&'de ()>,
    _error: core::marker::PhantomData<E>,
}

impl<'de, T, E> SpannedDeserializer<'de, T, E>
where
    T: serde_core::de::IntoDeserializer<'de, E>,
    E: serde_core::de::Error,
{
    /// Create a deserializer to emit [`Spanned`]
    pub fn new(value: T, span: core::ops::Range<usize>) -> Self { unreachable!() 







}
}

