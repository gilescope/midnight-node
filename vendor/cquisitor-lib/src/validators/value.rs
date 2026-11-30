use std::fmt;
use schemars::JsonSchema;
use std::convert::TryFrom;
use serde::{Serialize, Deserialize, ser::{SerializeStruct, Serializer}, de::{self, Deserializer, Visitor}};
use cardano_serialization_lib as csl;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub struct Value {
    pub assets: MultiAsset,
    pub coins: i128,
}

#[derive(Debug, Clone,Hash, Serialize, Deserialize, JsonSchema)]
pub struct MultiAsset {
    assets: Vec<ValidatorAsset>,
}

impl Eq for MultiAsset {}
impl PartialEq for MultiAsset {
    fn eq(&self, other: &Self) -> bool { unreachable!() 









}
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ValidatorAsset {
    pub unit: String,
    pub quantity: i128,
}

impl MultiAsset {
    pub fn new() -> Self { unreachable!() 



}

    pub fn new_from_csl_multiasset(multiasset: &csl::MultiAsset, abs: bool) -> Self { unreachable!() 























}

    pub fn add_asset(&mut self, unit: String, quantity: i128) { unreachable!() 


















}

    pub fn set_asset(&mut self, unit: String, quantity: i128) { unreachable!() 


}

    pub fn add(&mut self, other: &MultiAsset) { unreachable!() 



}

    pub fn subtract(&mut self, other: &MultiAsset) { unreachable!() 



}

    pub fn is_empty(&self) -> bool { unreachable!() 

}

    pub fn is_positive(&self) -> bool { unreachable!() 






}

    pub fn iter(&self) -> std::slice::Iter<'_, ValidatorAsset> { unreachable!() 

}
}

impl Value {
    // Create an empty value (zero)
    pub fn zero() -> Self { unreachable!() 




}

    // Create a new value with only ADA/Lovelace
    pub fn new_from_coins(coins: i128) -> Self { unreachable!() 




}

    pub fn new_from_common_assets(assets: &Vec<crate::common::Asset>) -> Self { unreachable!() 









}

    pub fn new_from_csl_value(value: &csl::Value) -> Self { unreachable!() 







}

    // Add ADA/Lovelace to this value
    pub fn add_coins(&mut self, coins: i128) { unreachable!() 

}

    // Add another Value to this Value (internal implementation)
    pub fn add_ref(&mut self, other: &Value) { unreachable!() 




}

    // Add another Value to this Value (public API)
    pub fn add(&mut self, other: &Value) { unreachable!() 

}

    // Add a specific asset to this Value
    pub fn add_asset(&mut self, unit: String, quantity: i128) { unreachable!() 

}

    pub fn add_multiasset(&mut self, other: &MultiAsset) { unreachable!() 

}

    pub fn set_asset(&mut self, unit: String, quantity: i128) { unreachable!() 

}

    // Subtract another Value from this Value (internal implementation)
    pub fn subtract_ref(&mut self, other: &Value) { unreachable!() 




}

    // Subtract another Value from this Value (public API)
    pub fn subtract(&mut self, other: &Value) { unreachable!() 

}

    pub fn subtract_multiasset(&mut self, other: &MultiAsset) { unreachable!() 

}

    // Get the difference between this Value and another Value
    pub fn difference(&self, other: &Value) -> Value { unreachable!() 



}

    pub fn has_assets(&self) -> bool { unreachable!() 

}

    // Check if this Value is positive (all coins and assets >= 0)
    pub fn is_positive(&self) -> bool { unreachable!() 




}

    // Sum multiple Values
    pub fn sum(values: &[Value]) -> Value { unreachable!() 





}
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 



}
}

// Make Value implement the std::ops::Add trait
impl std::ops::Add for Value {
    type Output = Value;

    fn add(mut self, other: Value) -> Value { unreachable!() 


}
}

// Make Value implement the std::ops::AddAssign trait
impl std::ops::AddAssign for Value {
    fn add_assign(&mut self, other: Self) { unreachable!() 

}
}

// Make Value implement the std::ops::Sub trait
impl std::ops::Sub for Value {
    type Output = Value;

    fn sub(mut self, other: Value) -> Value { unreachable!() 


}
}

impl std::ops::Sub for &Value {
    type Output = Value;

    fn sub(self, other: &Value) -> Value { unreachable!() 



}
}
// Make Value implement the std::ops::SubAssign trait
impl std::ops::SubAssign for Value {
    fn sub_assign(&mut self, other: Value) { unreachable!() 

}
}

impl Serialize for ValidatorAsset {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    { unreachable!() 





}
}

impl JsonSchema for ValidatorAsset {
    fn schema_name() -> std::borrow::Cow<'static, str> { unreachable!() 

}
    
    fn json_schema(_gen: &mut schemars::SchemaGenerator) -> schemars::Schema { unreachable!() 















}
}

impl<'de> Deserialize<'de> for ValidatorAsset {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    { unreachable!() 



























































}
} 