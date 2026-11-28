use std::ops::Deref;

use pallas_primitives::{alonzo, conway};

use crate::{MultiEraPolicyAssets, MultiEraValue};

impl MultiEraValue<'_> {
    pub fn into_alonzo(&self) -> alonzo::Value { unreachable!() 



















}

    pub fn into_conway(&self) -> conway::Value { unreachable!() 

























}

    /// The amount of ADA asset expressed in Lovelace unit
    ///
    /// The value returned provides the amount of the ADA in a particular
    /// output. The value is expressed in 'lovelace' (1 ADA = 1,000,000
    /// lovelace).
    pub fn coin(&self) -> u64 { unreachable!() 











}

    /// List of native assets in the output
    ///
    /// Returns a list of Asset structs where each one represent a native asset
    /// present in the output of the tx. ADA assets are not included in this
    /// list.
    pub fn assets(&self) -> Vec<MultiEraPolicyAssets<'_>> { unreachable!() 

















}
}
