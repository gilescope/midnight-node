use whisky_common::{
    models::{Asset, UTxO, UtxoInput, UtxoOutput},
    WError,
};
use whisky_csl::{
    apply_double_cbor_encoding,
    csl::{self, NativeScript, PlutusScript, ScriptRef},
};

use crate::blockfrost::{
    models::{utxo::BlockfrostUtxo, Script, Type},
    BlockfrostProvider,
};

#[derive(Debug, Clone)]
pub enum ScriptType {
    Plutus(PlutusScript),
    Native(NativeScript),
}

impl BlockfrostProvider {
    pub async fn to_utxo(&self, utxo: &BlockfrostUtxo) -> Result<UTxO, WError> { unreachable!() 

























}

    pub async fn resolve_script_ref(&self, script_hash: &str) -> Result<Option<String>, WError> { unreachable!() 








































































}
}

pub fn normalize_plutus_script(script_hex: &str) -> Result<String, WError> { unreachable!() 

}

pub fn to_script_ref(script: &ScriptType) -> ScriptRef { unreachable!() 




}
