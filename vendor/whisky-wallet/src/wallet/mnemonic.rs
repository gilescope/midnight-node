use super::derivation_indices::DerivationIndices;

pub struct MnemonicWallet {
    pub mnemonic_phrase: String,
    pub derivation_indices: DerivationIndices,
}

impl MnemonicWallet {
    pub fn payment_account(&mut self, account_index: u32, key_index: u32) -> &mut Self { unreachable!() 


}

    pub fn stake_account(&mut self, account_index: u32, key_index: u32) -> &mut Self { unreachable!() 


}

    pub fn drep_account(&mut self, account_index: u32, key_index: u32) -> &mut Self { unreachable!() 


}
}
