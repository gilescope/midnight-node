use pallas_crypto::hash::Hash;

use crate::{MultiEraAsset, MultiEraPolicyAssets};

impl MultiEraPolicyAssets<'_> {
    pub fn policy(&self) -> &Hash<28> { unreachable!() 






}

    pub fn is_output(&self) -> bool { unreachable!() 






}

    pub fn is_mint(&self) -> bool { unreachable!() 






}

    pub fn assets(&self) -> Vec<MultiEraAsset> { unreachable!() 


















}

    pub fn collect<'a, T>(&'a self) -> T
    where
        T: FromIterator<(&'a [u8], i128)>,
    { unreachable!() 
















}
}

impl MultiEraAsset<'_> {
    pub fn policy(&self) -> &Hash<28> { unreachable!() 






}

    pub fn name(&self) -> &[u8] { unreachable!() 






}

    pub fn is_output(&self) -> bool { unreachable!() 






}

    pub fn is_mint(&self) -> bool { unreachable!() 






}

    pub fn mint_coin(&self) -> Option<i64> { unreachable!() 






}

    pub fn output_coin(&self) -> Option<u64> { unreachable!() 






}

    pub fn any_coin(&self) -> i128 { unreachable!() 






}

    pub fn to_ascii_name(&self) -> Option<String> { unreachable!() 


}
}
