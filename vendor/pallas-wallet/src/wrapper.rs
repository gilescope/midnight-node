use cryptoxide::chacha20poly1305::ChaCha20Poly1305;
use cryptoxide::kdf::argon2;
use pallas_crypto::key::ed25519::{SecretKey, SecretKeyExtended};
use rand::{CryptoRng, RngCore};

use crate::{Error, PrivateKey};

const ITERATIONS: u32 = 2500;
const VERSION_SIZE: usize = 1;
const SALT_SIZE: usize = 16;
const NONCE_SIZE: usize = 12;
const TAG_SIZE: usize = 16;

pub fn encrypt_private_key<Rng>(mut rng: Rng, private_key: PrivateKey, password: &String) -> Vec<u8>
where
    Rng: RngCore + CryptoRng,
{ unreachable!() 










































}

#[allow(unused)]
pub fn decrypt_private_key(password: &String, data: Vec<u8>) -> Result<PrivateKey, Error> { unreachable!() 





























































}

#[cfg(test)]
mod tests {
    use pallas_crypto::key::ed25519::{SecretKey, SecretKeyExtended};
    use rand::rngs::OsRng;

    use crate::{
        wrapper::{decrypt_private_key, encrypt_private_key},
        PrivateKey,
    };

    #[test]
    fn private_key_encryption_roundtrip() {
        let password = "hunter123";

        // --- standard

        let private_key = PrivateKey::Normal(SecretKey::new(OsRng));

        let private_key_bytes = private_key.as_bytes();

        let encrypted_priv_key = encrypt_private_key(OsRng, private_key, &password.into());

        let decrypted_privkey = decrypt_private_key(&password.into(), encrypted_priv_key).unwrap();

        assert_eq!(private_key_bytes, decrypted_privkey.as_bytes());

        // --- extended

        let private_key = PrivateKey::Extended(SecretKeyExtended::new(OsRng));

        let private_key_bytes = private_key.as_bytes();

        let encrypted_priv_key = encrypt_private_key(OsRng, private_key, &password.into());

        let decrypted_privkey = decrypt_private_key(&password.into(), encrypted_priv_key).unwrap();

        assert_eq!(private_key_bytes, decrypted_privkey.as_bytes())
    }
}
