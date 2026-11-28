use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Network {
    Mainnet,
    Preprod,
    Preview,
    Custom(Vec<Vec<i64>>),
}

impl TryFrom<String> for Network {
    type Error = serde_json::Error;

    fn try_from(s: String) -> Result<Self, Self::Error> { unreachable!() 






}
}
