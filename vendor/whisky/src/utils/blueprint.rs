use crate::*;
use std::marker::PhantomData;
use whisky_common::data::{ByteString, PlutusDataJson};

#[derive(Debug, Clone)]
pub struct MintingBlueprint<P = (), R = ByteString>
where
    P: PlutusDataJson,
    R: PlutusDataJson,
{
    pub version: LanguageVersion,
    pub cbor: String,
    pub hash: String,
    _phantom_param: PhantomData<P>,
    _phantom_redeemer: PhantomData<R>,
}

impl<P, R> MintingBlueprint<P, R>
where
    P: PlutusDataJson,
    R: PlutusDataJson,
{
    pub fn new(version: LanguageVersion) -> Self { unreachable!() 







}

    pub fn param_script(
        &mut self,
        compiled_code: &str,
        params: &[&str],
        params_type: BuilderDataType,
    ) -> Result<&mut Self, WError> { unreachable!() 





}

    pub fn no_param_script(&mut self, compiled_code: &str) -> Result<&mut Self, WError> { unreachable!() 





}

    pub fn params(&self, params: &[P]) -> Vec<String> { unreachable!() 




}

    pub fn redeemer(&self, redeemer: R) -> WData { unreachable!() 

}
}

#[derive(Debug, Clone)]
pub struct WithdrawalBlueprint<P = ByteString, R = ByteString>
where
    P: PlutusDataJson,
    R: PlutusDataJson,
{
    pub version: LanguageVersion,
    pub network_id: u8,
    pub cbor: String,
    pub hash: String,
    pub address: String,
    _phantom_param: PhantomData<P>,
    _phantom_redeemer: PhantomData<R>,
}

impl<P, R> WithdrawalBlueprint<P, R>
where
    P: PlutusDataJson,
    R: PlutusDataJson,
{
    pub fn new(version: LanguageVersion, network_id: u8) -> Self { unreachable!() 









}

    pub fn param_script(
        &mut self,
        compiled_code: &str,
        params: &[&str],
        params_type: BuilderDataType,
    ) -> Result<&mut Self, WError> { unreachable!() 






}

    pub fn no_param_script(&mut self, compiled_code: &str) -> Result<&mut Self, WError> { unreachable!() 






}

    pub fn params(&self, params: &[P]) -> Vec<String> { unreachable!() 




}

    pub fn redeemer(&self, redeemer: R) -> WData { unreachable!() 

}
}

#[derive(Debug, Clone)]
pub struct SpendingBlueprint<P = ByteString, R = ByteString, D = ByteString>
where
    P: PlutusDataJson,
    R: PlutusDataJson,
    D: PlutusDataJson,
{
    pub version: LanguageVersion,
    pub network_id: u8,
    pub stake_hash: Option<(String, bool)>,
    pub cbor: String,
    pub hash: String,
    pub address: String,
    _phantom_param: PhantomData<[P]>,
    _phantom_redeemer: PhantomData<R>,
    _phantom_datum: PhantomData<D>,
}

impl<P, R, D> SpendingBlueprint<P, R, D>
where
    P: PlutusDataJson,
    R: PlutusDataJson,
    D: PlutusDataJson,
{
    pub fn new(
        version: LanguageVersion,
        network_id: u8,
        stake_hash: Option<(String, bool)>,
    ) -> Self { unreachable!() 











}

    pub fn param_script(
        &mut self,
        compiled_code: &str,
        params: &[&str],
        params_type: BuilderDataType,
    ) -> Result<&mut Self, WError> { unreachable!() 












}

    pub fn no_param_script(&mut self, compiled_code: &str) -> Result<&mut Self, WError> { unreachable!() 











}

    pub fn params(&self, params: &[P]) -> Vec<String> { unreachable!() 




}

    pub fn redeemer(&self, redeemer: R) -> WData { unreachable!() 

}

    pub fn datum(&self, datum: D) -> WData { unreachable!() 

}
}
