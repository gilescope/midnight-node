use aes_gcm::{aead::AeadMut, Aes256Gcm, KeyInit, Nonce}; // AES-GCM encryption
use base64::{engine::general_purpose, Engine as _};
use pbkdf2::pbkdf2_hmac; // PBKDF2 key derivation
use rand::RngCore; // Random number generation
use serde_json::json;
use sha2::Sha256;
use whisky_common::WError; // New base64 encoding

const IV_LENGTH: usize = 16;

pub fn encrypt_with_cipher(
    data: &str,
    key: &str,
    initialization_vector_size: Option<usize>,
) -> Result<String, WError> { unreachable!() 



































}

pub fn decrypt_with_cipher(encrypted_data_json: &str, key: &str) -> Result<String, WError> { unreachable!() 









































































}
