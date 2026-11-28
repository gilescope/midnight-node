use std::{borrow::Cow, ops::Deref};

use pallas_addresses::{Address, ByronAddress, Error as AddressError};
use pallas_codec::minicbor;
use pallas_primitives::{alonzo, babbage, byron, conway};

use crate::{Era, MultiEraOutput, MultiEraPolicyAssets, MultiEraValue};

impl<'b> MultiEraOutput<'b> {
    pub fn from_byron(output: &'b byron::TxOut) -> Self { unreachable!() 

}

    pub fn from_alonzo_compatible(output: &'b alonzo::TransactionOutput, era: Era) -> Self { unreachable!() 

}

    pub fn from_babbage(output: &'b babbage::MintedTransactionOutput<'b>) -> Self { unreachable!() 

}

    pub fn from_conway(output: &'b conway::MintedTransactionOutput<'b>) -> Self { unreachable!() 

}

    pub fn datum(&self) -> Option<conway::MintedDatumOption> { unreachable!() 


















}

    pub fn script_ref(&self) -> Option<conway::MintedScriptRef> { unreachable!() 
















}

    pub fn address(&self) -> Result<Address, AddressError> { unreachable!() 














}

    pub fn as_alonzo(&self) -> Option<&alonzo::TransactionOutput> { unreachable!() 






}

    pub fn as_babbage(&self) -> Option<&babbage::MintedTransactionOutput> { unreachable!() 






}

    pub fn as_byron(&self) -> Option<&byron::TxOut> { unreachable!() 






}

    pub fn as_conway(&self) -> Option<&conway::MintedTransactionOutput> { unreachable!() 






}

    pub fn era(&self) -> Era { unreachable!() 






}

    pub fn encode(&self) -> Vec<u8> { unreachable!() 







}

    pub fn decode(era: Era, cbor: &'b [u8]) -> Result<Self, minicbor::decode::Error> { unreachable!() 






















}

    pub fn value(&self) -> MultiEraValue<'_> { unreachable!() 






















}

    #[deprecated(note = "Use `value().coin()` instead")]
    pub fn lovelace_amount(&self) -> u64 { unreachable!() 

}

    #[deprecated(note = "Use `value().assets()` instead")]
    pub fn non_ada_assets(&self) -> Vec<MultiEraPolicyAssets> { unreachable!() 










































}
}
