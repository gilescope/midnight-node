use cardano_serialization_lib as csl;
use std::collections::HashSet;

#[derive(Debug)]
pub struct NativeScriptExecutor<'a> {
    script: &'a csl::NativeScript,
    signatures: &'a HashSet<csl::Ed25519KeyHash>,
    slot: u64,
}

impl<'a> NativeScriptExecutor<'a> {
    pub fn new(
        script: &'a csl::NativeScript,
        signatures: &'a HashSet<csl::Ed25519KeyHash>,
        slot: u64,
    ) -> Self { unreachable!() 





}

    pub fn execute(&self) -> Result<bool, String> { unreachable!() 

}

    fn execute_internal(&self, script: &csl::NativeScript) -> Result<bool, String> { unreachable!() 























}

    fn execute_pubkey_script(&self, script_pubkey: csl::ScriptPubkey) -> Result<bool, String> { unreachable!() 

}

    fn execute_all_script(&self, script_all: csl::ScriptAll) -> Result<bool, String> { unreachable!() 








}

    fn execute_any_script(&self, script_any: csl::ScriptAny) -> Result<bool, String> { unreachable!() 








}

    fn execute_nofk_script(&self, script_nofk: csl::ScriptNOfK) -> Result<bool, String> { unreachable!() 









}

    fn execute_invalid_before_script(
        &self,
        timelock_start: csl::TimelockStart,
    ) -> Result<bool, String> { unreachable!() 






}

    fn execute_invalid_hereafter_script(
        &self,
        timelock_expiry: csl::TimelockExpiry,
    ) -> Result<bool, String> { unreachable!() 






}
}
