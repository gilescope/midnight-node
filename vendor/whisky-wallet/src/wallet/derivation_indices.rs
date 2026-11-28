use crate::wallet_constants::HARDENED_KEY_START;

pub struct DerivationIndices(pub Vec<u32>);

impl Default for DerivationIndices {
    fn default() -> Self { unreachable!() 







}
}

impl DerivationIndices {
    pub fn payment(account_index: u32, key_index: u32) -> Self { unreachable!() 







}

    pub fn stake(account_index: u32, key_index: u32) -> Self { unreachable!() 







}

    pub fn drep(account_index: u32, key_index: u32) -> Self { unreachable!() 







}

    pub fn from_str(derivation_path_str: &str) -> Self { unreachable!() 
















}
}
