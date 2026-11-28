use pallas_codec::utils::KeepRaw;
use pallas_primitives::{
    alonzo::{self, BootstrapWitness, NativeScript, VKeyWitness},
    conway, PlutusData, PlutusScript,
};

use crate::{MultiEraRedeemer, MultiEraTx};

impl<'b> MultiEraTx<'b> {
    pub fn vkey_witnesses(&self) -> &[VKeyWitness] { unreachable!() 





















}

    pub fn native_scripts(&self) -> &[KeepRaw<'b, NativeScript>] { unreachable!() 





















}

    pub fn bootstrap_witnesses(&self) -> &[BootstrapWitness] { unreachable!() 





















}

    pub fn plutus_v1_scripts(&self) -> &[alonzo::PlutusScript<1>] { unreachable!() 





















}

    pub fn plutus_data(&self) -> &[KeepRaw<'b, PlutusData>] { unreachable!() 





















}

    pub fn redeemers(&self) -> Vec<MultiEraRedeemer> { unreachable!() 




























}

    pub fn find_spend_redeemer(&self, input_order: u32) -> Option<MultiEraRedeemer> { unreachable!() 



}

    pub fn find_mint_redeemer(&self, mint_order: u32) -> Option<MultiEraRedeemer> { unreachable!() 



}

    pub fn find_withdrawal_redeemer(&self, withdrawal_order: u32) -> Option<MultiEraRedeemer> { unreachable!() 




}

    pub fn find_certificate_redeemer(&self, certificate_order: u32) -> Option<MultiEraRedeemer> { unreachable!() 




}

    pub fn plutus_v2_scripts(&self) -> &[PlutusScript<2>] { unreachable!() 
















}

    pub fn plutus_v3_scripts(&self) -> &[PlutusScript<3>] { unreachable!() 











}
}
