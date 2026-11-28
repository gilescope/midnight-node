use crate::ListValue;

impl From<Vec<crate::Value>> for ListValue {
    fn from(values: Vec<crate::Value>) -> Self { unreachable!() 

}
}

impl<const N: usize> From<[crate::Value; N]> for ListValue {
    fn from(values: [crate::Value; N]) -> Self { unreachable!() 



}
}

impl FromIterator<crate::value::Kind> for ListValue {
    fn from_iter<T>(iter: T) -> Self
    where
        T: IntoIterator<Item = crate::value::Kind>,
    { unreachable!() 



}
}

impl FromIterator<crate::Value> for ListValue {
    fn from_iter<T>(iter: T) -> Self
    where
        T: IntoIterator<Item = crate::Value>,
    { unreachable!() 



}
}

impl serde::Serialize for ListValue {
    fn serialize<S>(&self, ser: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    { unreachable!() 

}
}

impl<'de> serde::Deserialize<'de> for ListValue {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    { unreachable!() 

}
}

struct ListValueVisitor;

impl<'de> serde::de::Visitor<'de> for ListValueVisitor {
    type Value = ListValue;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { unreachable!() 

}

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: serde::de::SeqAccess<'de>,
    { unreachable!() 







}
}

#[cfg(test)]
mod tests {
    use crate::Value;

    #[test]
    fn mixed_types() {
        assert_eq!(
            serde_json::to_value(Value::from([true.into(), "HELLO".into(), false.into()])).unwrap(),
            serde_json::json!([true, "HELLO", false])
        );
    }

    #[test]
    fn list_value() {
        assert_eq!(
            serde_json::to_value(Value::from([false.into(), true.into(), false.into()])).unwrap(),
            serde_json::json!([false, true, false])
        );
        assert_eq!(
            serde_json::to_value(Value::from(true)).unwrap(),
            serde_json::json!(true)
        );
    }
}
