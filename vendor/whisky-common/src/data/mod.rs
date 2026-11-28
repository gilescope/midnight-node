mod aliases;
pub mod blueprint;  // Public so blueprint types can be accessed via data::blueprint::
mod credentials;
mod primitives;
mod value;
use std::fmt::Debug;

pub use aliases::*;
// Note: Blueprint types are NOT wildcard exported to avoid conflicts
// Access them via whisky::data::blueprint::TypeName
pub use credentials::*;
pub use primitives::*;
pub use value::*;

pub trait PlutusDataJson: Clone + Debug {
    fn to_json(&self) -> serde_json::Value;
    fn to_json_string(&self) -> String { unreachable!() 

}
    fn to_constr_field(&self) -> Vec<serde_json::Value> { unreachable!() 

}
}

#[derive(Clone, Debug)]
pub enum PlutusData {
    Integer(Int),
    ByteString(ByteString),
    List(List<PlutusData>),
    Map(Map<PlutusData, PlutusData>),
    Bool(Bool),
    Constr(Constr<Box<PlutusData>>),
}

impl PlutusDataJson for PlutusData {
    fn to_json(&self) -> serde_json::Value { unreachable!() 








}

    fn to_json_string(&self) -> String { unreachable!() 

}

    fn to_constr_field(&self) -> Vec<serde_json::Value> { unreachable!() 








}
}

// Implementation for Box<PlutusData>
impl PlutusDataJson for Box<PlutusData> {
    fn to_json(&self) -> serde_json::Value { unreachable!() 

}

    fn to_json_string(&self) -> String { unreachable!() 

}

    fn to_constr_field(&self) -> Vec<serde_json::Value> { unreachable!() 

}
}

// Implementation for Box<List<T>>
impl<T: PlutusDataJson + Clone> PlutusDataJson for Box<List<T>> {
    fn to_json(&self) -> serde_json::Value { unreachable!() 

}

    fn to_json_string(&self) -> String { unreachable!() 

}

    fn to_constr_field(&self) -> Vec<serde_json::Value> { unreachable!() 

}
}

// Macro to implement PlutusDataJson for Box<SingleType>
macro_rules! impl_box_plutus_data {
    ($($ty:ty),+) => {
        $(
            impl PlutusDataJson for Box<$ty> {
                fn to_json(&self) -> serde_json::Value {
                    self.as_ref().to_json()
                }

                fn to_json_string(&self) -> String {
                    self.to_json().to_string()
                }

                fn to_constr_field(&self) -> Vec<serde_json::Value> {
                    vec![self.to_json()]
                }
            }
        )+
    };
}

// Implement for common single types that are often boxed
impl_box_plutus_data!(
    ByteString,
    Int,
    Bool
);
