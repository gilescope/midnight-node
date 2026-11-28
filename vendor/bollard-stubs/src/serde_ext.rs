
pub(crate) mod none_as_empty_string {
    use std::{fmt::Display, str::FromStr};

    pub fn serialize<T, S>(value: &Option<T>, serializer: S) -> Result<S::Ok, S::Error>
    where
        T: Display,
        S: serde::Serializer,
    { unreachable!() 




}

    pub fn deserialize<'de, Str, D>(deserializer: D) -> Result<Option<Str>, D::Error>
    where
        Str: FromStr,
        Str::Err: Display,
        D: serde::Deserializer<'de>,
    { unreachable!() 








}
}
