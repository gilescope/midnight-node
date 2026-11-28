use bech32::{FromBase32, ToBase32};
use bip39::rand_core::{CryptoRng, RngCore};
use bip39::{Language, Mnemonic};
use cryptoxide::{hmac::Hmac, pbkdf2::pbkdf2, sha2::Sha512};
use ed25519_bip32::{self, XPrv, XPub, XPRV_SIZE};
use pallas_crypto::key::ed25519::{self, SecretKeyExtended};

use crate::{Error, PrivateKey};

/// Ed25519-BIP32 HD Private Key
#[derive(Debug, PartialEq, Eq)]
pub struct Bip32PrivateKey(ed25519_bip32::XPrv);

impl Bip32PrivateKey {
    const BECH32_HRP: &'static str = "xprv";

    pub fn generate<T: RngCore + CryptoRng>(mut rng: T) -> Self { unreachable!() 





}

    pub fn generate_with_mnemonic<T: RngCore + CryptoRng>(
        mut rng: T,
        password: String,
    ) -> (Self, Mnemonic) { unreachable!() 















}

    pub fn from_bytes(bytes: [u8; 96]) -> Result<Self, Error> { unreachable!() 



}

    pub fn as_bytes(&self) -> Vec<u8> { unreachable!() 

}

    pub fn from_bip39_mnenomic(mnemonic: String, password: String) -> Result<Self, Error> { unreachable!() 











}

    pub fn derive(&self, index: u32) -> Self { unreachable!() 

}

    pub fn to_ed25519_private_key(&self) -> PrivateKey { unreachable!() 





}

    pub fn to_public(&self) -> Bip32PublicKey { unreachable!() 

}

    pub fn chain_code(&self) -> [u8; 32] { unreachable!() 

}

    pub fn to_bech32(&self) -> String { unreachable!() 






}

    pub fn from_bech32(bech32: String) -> Result<Self, Error> { unreachable!() 







}
}

/// Ed25519-BIP32 HD Public Key
#[derive(Debug, PartialEq, Eq)]
pub struct Bip32PublicKey(ed25519_bip32::XPub);

impl Bip32PublicKey {
    const BECH32_HRP: &'static str = "xpub";

    pub fn from_bytes(bytes: [u8; 64]) -> Self { unreachable!() 

}

    pub fn as_bytes(&self) -> Vec<u8> { unreachable!() 

}

    pub fn derive(&self, index: u32) -> Result<Self, Error> { unreachable!() 




}

    pub fn to_ed25519_pubkey(&self) -> ed25519::PublicKey { unreachable!() 

}

    pub fn chain_code(&self) -> [u8; 32] { unreachable!() 

}

    pub fn to_bech32(&self) -> String { unreachable!() 






}

    pub fn from_bech32(bech32: String) -> Result<Self, Error> { unreachable!() 









}
}

#[cfg(test)]
mod test {
    use bip39::rand_core::OsRng;

    use super::{Bip32PrivateKey, Bip32PublicKey};

    #[test]
    fn mnemonic_roundtrip() {
        let (xprv, mne) = Bip32PrivateKey::generate_with_mnemonic(OsRng, "".into());

        let xprv_from_mne =
            Bip32PrivateKey::from_bip39_mnenomic(mne.to_string(), "".into()).unwrap();

        assert_eq!(xprv, xprv_from_mne)
    }

    #[test]
    fn bech32_roundtrip() {
        let xprv = Bip32PrivateKey::generate(OsRng);

        let xprv_bech32 = xprv.to_bech32();

        let decoded_xprv = Bip32PrivateKey::from_bech32(xprv_bech32).unwrap();

        assert_eq!(xprv, decoded_xprv);

        let xpub = xprv.to_public();

        let xpub_bech32 = xpub.to_bech32();

        let decoded_xpub = Bip32PublicKey::from_bech32(xpub_bech32).unwrap();

        assert_eq!(xpub, decoded_xpub)
    }
}
