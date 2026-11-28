use std::borrow::Cow;

use pallas_codec::minicbor;
use pallas_primitives::{alonzo, conway};

use crate::MultiEraRedeemer;

impl<'b> MultiEraRedeemer<'b> {
    pub fn tag(&self) -> conway::RedeemerTag { unreachable!() 









}

    pub fn data(&self) -> &alonzo::PlutusData { unreachable!() 




}

    pub fn ex_units(&self) -> alonzo::ExUnits { unreachable!() 




}

    pub fn index(&self) -> u32 { unreachable!() 




}

    pub fn as_alonzo(&self) -> Option<&alonzo::Redeemer> { unreachable!() 




}

    pub fn as_conway(&self) -> Option<(&conway::RedeemersKey, &conway::RedeemersValue)> { unreachable!() 




}

    pub fn into_conway_deprecated(&self) -> Option<conway::Redeemer> { unreachable!() 









}

    pub fn from_alonzo_compatible(redeemer: &'b alonzo::Redeemer) -> Self { unreachable!() 

}

    pub fn from_conway(
        redeemers_key: &'b conway::RedeemersKey,
        redeemers_val: &'b conway::RedeemersValue,
    ) -> Self { unreachable!() 




}

    pub fn from_conway_deprecated(redeemer: &'b conway::Redeemer) -> Self { unreachable!() 










}

    pub fn encode(&self) -> Vec<u8> { unreachable!() 




}
}
