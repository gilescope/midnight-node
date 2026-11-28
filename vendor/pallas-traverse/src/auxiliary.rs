use std::ops::Deref;

use pallas_primitives::alonzo;

use crate::MultiEraTx;

impl MultiEraTx<'_> {
    pub fn aux_plutus_v1_scripts(&self) -> &[alonzo::PlutusScript<1>] { unreachable!() 









}

    pub fn aux_native_scripts(&self) -> &[alonzo::NativeScript] { unreachable!() 

















}
}
