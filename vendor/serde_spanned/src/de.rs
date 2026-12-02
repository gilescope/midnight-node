//! Deserialization support for [`Spanned`]

use serde_core::de::IntoDeserializer as _;
use serde_core::de::value::BorrowedStrDeserializer;

use crate::Spanned;

/// Check if deserializing a [`Spanned`]
pub fn is_spanned(name: &'static str) -> bool { unreachable!() 

}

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

impl<'de, T, E> serde_core::de::MapAccess<'de> for SpannedDeserializer<'de, T, E>
where
    T: serde_core::de::IntoDeserializer<'de, E>,
    E: serde_core::de::Error,
{
    type Error = E;
    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Self::Error>
    where
        K: serde_core::de::DeserializeSeed<'de>,
    { unreachable!() 












}

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Self::Error>
    where
        V: serde_core::de::DeserializeSeed<'de>,
    { unreachable!() 









}
}
