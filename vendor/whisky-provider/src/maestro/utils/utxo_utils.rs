use whisky_common::{
    models::UTxO,
    WError,
};
use whisky_csl::

csl::{NativeScript, PlutusScript, ScriptRef}
;

use crate::maestro::models::utxo::Utxo;

#[derive(Debug, Clone)]
pub enum ScriptType {
    Plutus(PlutusScript),
    Native(NativeScript),
}

pub fn to_utxo(utxo: &Utxo) -> Result<UTxO, WError> { unreachable!() 






























}

pub fn resolve_script(utxo: &Utxo) -> Result<Option<String>, WError> { unreachable!() 






















































}

pub fn normalize_plutus_script(script_hex: &str) -> Result<String, WError> { unreachable!() 

}

pub fn to_script_ref(script: &ScriptType) -> ScriptRef { unreachable!() 




}
