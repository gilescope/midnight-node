//! ASN.1 DER-encoded documents stored on the heap.

use crate::{Decode, Encode, Error, FixedTag, Header, Length, Reader, SliceReader, Tag, Writer};
use alloc::vec::Vec;
use core::fmt::{self, Debug};

#[cfg(feature = "pem")]
use {crate::pem, alloc::string::String};

#[cfg(feature = "std")]
use std::{fs, path::Path};

#[cfg(all(feature = "pem", feature = "std"))]
use alloc::borrow::ToOwned;

#[cfg(feature = "zeroize")]
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

/// ASN.1 DER-encoded document.
///
/// This type wraps an encoded ASN.1 DER message. The document checked to
/// ensure it contains a valid DER-encoded `SEQUENCE`.
///
/// It implements common functionality related to encoding/decoding such
/// documents, such as PEM encapsulation as well as reading/writing documents
/// from/to the filesystem.
///
/// The [`SecretDocument`] provides a wrapper for this type with additional
/// hardening applied.
#[derive(Clone, Eq, PartialEq)]
pub struct Document {
    /// ASN.1 DER encoded bytes.
    der_bytes: Vec<u8>,

    /// Length of this document.
    length: Length,
}

impl Document {
    /// Get the ASN.1 DER-encoded bytes of this document.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] { unreachable!() 

}

    /// Convert to a [`SecretDocument`].
    #[cfg(feature = "zeroize")]
    #[must_use]
    pub fn into_secret(self) -> SecretDocument { unreachable!() 

}

    /// Convert to an ASN.1 DER-encoded byte vector.
    #[must_use]
    pub fn into_vec(self) -> Vec<u8> { unreachable!() 

}

    /// Return an ASN.1 DER-encoded byte vector.
    #[must_use]
    pub fn to_vec(&self) -> Vec<u8> { unreachable!() 

}

    /// Get the length of the encoded ASN.1 DER in bytes.
    #[must_use]
    pub fn len(&self) -> Length { unreachable!() 

}

    /// Try to decode the inner ASN.1 DER message contained in this
    /// [`Document`] as the given type.
    ///
    /// # Errors
    /// If a decoding error occurred.
    pub fn decode_msg<'a, T: Decode<'a>>(&'a self) -> Result<T, T::Error> { unreachable!() 

}

    /// Encode the provided type as ASN.1 DER, storing the resulting encoded DER
    /// as a [`Document`].
    ///
    /// # Errors
    /// If an encoding error occurred.
    pub fn encode_msg<T: Encode>(msg: &T) -> Result<Self, Error> { unreachable!() 

}

    /// Decode ASN.1 DER document from PEM.
    ///
    /// Returns the PEM label and decoded [`Document`] on success.
    ///
    /// # Errors
    /// If a decoding error occurred.
    #[cfg(feature = "pem")]
    pub fn from_pem(pem: &str) -> Result<(&str, Self), Error> { unreachable!() 


}

    /// Encode ASN.1 DER document as a PEM string with encapsulation boundaries
    /// containing the provided PEM type `label` (e.g. `CERTIFICATE`).
    ///
    /// # Errors
    /// If an encoding error occurred.
    #[cfg(feature = "pem")]
    pub fn to_pem(
        &self,
        label: &'static str,
        line_ending: pem::LineEnding,
    ) -> Result<String, Error> { unreachable!() 

}

    /// Read ASN.1 DER document from a file.
    ///
    /// # Errors
    /// If the file could not be read, or a decoding error occurred.
    #[cfg(feature = "std")]
    pub fn read_der_file(path: impl AsRef<Path>) -> Result<Self, Error> { unreachable!() 

}

    /// Write ASN.1 DER document to a file.
    ///
    /// # Errors
    /// If the file could not be written to, or an encoding error occurred.
    #[cfg(feature = "std")]
    pub fn write_der_file(&self, path: impl AsRef<Path>) -> Result<(), Error> { unreachable!() 

}

    /// Read PEM-encoded ASN.1 DER document from a file.
    ///
    /// # Errors
    /// If the file could not be read, or a decoding error occurred.
    #[cfg(all(feature = "pem", feature = "std"))]
    pub fn read_pem_file(path: impl AsRef<Path>) -> Result<(String, Self), Error> { unreachable!() 

}

    /// Write PEM-encoded ASN.1 DER document to a file.
    ///
    /// # Errors
    /// If the file could not be written to, or an encoding error occurred.
    #[cfg(all(feature = "pem", feature = "std"))]
    pub fn write_pem_file(
        &self,
        path: impl AsRef<Path>,
        label: &'static str,
        line_ending: pem::LineEnding,
    ) -> Result<(), Error> { unreachable!() 


}
}

impl AsRef<[u8]> for Document {
    fn as_ref(&self) -> &[u8] { unreachable!() 

}
}

impl Debug for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 







}
}

impl<'a> Decode<'a> for Document {
    type Error = Error;

    fn decode<R: Reader<'a>>(reader: &mut R) -> Result<Document, Error> { unreachable!() 









}
}

impl Encode for Document {
    fn encoded_len(&self) -> Result<Length, Error> { unreachable!() 

}

    fn encode(&self, writer: &mut impl Writer) -> Result<(), Error> { unreachable!() 

}
}

impl FixedTag for Document {
    const TAG: Tag = Tag::Sequence;
}

impl TryFrom<&[u8]> for Document {
    type Error = Error;

    fn try_from(der_bytes: &[u8]) -> Result<Self, Error> { unreachable!() 

}
}

impl TryFrom<Vec<u8>> for Document {
    type Error = Error;

    fn try_from(der_bytes: Vec<u8>) -> Result<Self, Error> { unreachable!() 






}
}

/// Secret [`Document`] type.
///
/// Useful for formats which represent potentially secret data, such as
/// cryptographic keys.
///
/// This type provides additional hardening such as ensuring that the contents
/// are zeroized-on-drop, and also using more restrictive file permissions when
/// writing files to disk.
#[cfg(feature = "zeroize")]
#[derive(Clone)]
pub struct SecretDocument(Document);

#[cfg(feature = "zeroize")]
impl SecretDocument {
    /// Borrow the inner serialized bytes of this document.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] { unreachable!() 

}

    /// Return an allocated ASN.1 DER serialization as a byte vector.
    #[must_use]
    pub fn to_bytes(&self) -> Zeroizing<Vec<u8>> { unreachable!() 

}

    /// Get the length of the encoded ASN.1 DER in bytes.
    #[must_use]
    pub fn len(&self) -> Length { unreachable!() 

}

    /// Try to decode the inner ASN.1 DER message as the given type.
    ///
    /// # Errors
    /// Returns `T::Error` if a decoding error occurred.
    pub fn decode_msg<'a, T: Decode<'a>>(&'a self) -> Result<T, T::Error> { unreachable!() 

}

    /// Encode the provided type as ASN.1 DER.
    ///
    /// # Errors
    /// If an encoding error occurred.
    pub fn encode_msg<T: Encode>(msg: &T) -> Result<Self, Error> { unreachable!() 

}

    /// Decode ASN.1 DER document from PEM.
    ///
    /// # Errors
    /// If a decoding error occurred.
    #[cfg(feature = "pem")]
    pub fn from_pem(pem: &str) -> Result<(&str, Self), Error> { unreachable!() 

}

    /// Encode ASN.1 DER document as a PEM string.
    ///
    /// # Errors
    /// If an encoding error occurred.
    #[cfg(feature = "pem")]
    pub fn to_pem(
        &self,
        label: &'static str,
        line_ending: pem::LineEnding,
    ) -> Result<Zeroizing<String>, Error> { unreachable!() 

}

    /// Read ASN.1 DER document from a file.
    ///
    /// # Errors
    /// If file could not be read, or a decoding error occurred.
    #[cfg(feature = "std")]
    pub fn read_der_file(path: impl AsRef<Path>) -> Result<Self, Error> { unreachable!() 

}

    /// Write ASN.1 DER document to a file.
    ///
    /// # Errors
    /// If file could not be written, or an encoding error occurred.
    #[cfg(feature = "std")]
    pub fn write_der_file(&self, path: impl AsRef<Path>) -> Result<(), Error> { unreachable!() 

}

    /// Read PEM-encoded ASN.1 DER document from a file.
    ///
    /// # Errors
    /// If file could not be read, or a decoding error occurred.
    #[cfg(all(feature = "pem", feature = "std"))]
    pub fn read_pem_file(path: impl AsRef<Path>) -> Result<(String, Self), Error> { unreachable!() 

}

    /// Write PEM-encoded ASN.1 DER document to a file.
    ///
    /// # Errors
    /// If file could not be written, or an encoding error occurred.
    #[cfg(all(feature = "pem", feature = "std"))]
    pub fn write_pem_file(
        &self,
        path: impl AsRef<Path>,
        label: &'static str,
        line_ending: pem::LineEnding,
    ) -> Result<(), Error> { unreachable!() 

}
}
#[cfg(feature = "zeroize")]
impl Debug for SecretDocument {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

#[cfg(feature = "zeroize")]
impl Drop for SecretDocument {
    fn drop(&mut self) { unreachable!() 

}
}

#[cfg(feature = "zeroize")]
impl From<Document> for SecretDocument {
    fn from(doc: Document) -> SecretDocument { unreachable!() 

}
}

#[cfg(feature = "zeroize")]
impl TryFrom<&[u8]> for SecretDocument {
    type Error = Error;

    fn try_from(der_bytes: &[u8]) -> Result<Self, Error> { unreachable!() 

}
}

#[cfg(feature = "zeroize")]
impl TryFrom<Vec<u8>> for SecretDocument {
    type Error = Error;

    fn try_from(der_bytes: Vec<u8>) -> Result<Self, Error> { unreachable!() 

}
}

#[cfg(feature = "zeroize")]
impl ZeroizeOnDrop for SecretDocument {}

/// Attempt to decode a ASN.1 `SEQUENCE` from the given decoder, returning the
/// entire sequence including the header.
fn decode_sequence<'a>(decoder: &mut SliceReader<'a>) -> Result<&'a [u8], Error> { unreachable!() 





}

/// Write a file containing secret data to the filesystem, restricting the
/// file permissions so it's only readable by the owner
#[cfg(all(unix, feature = "std", feature = "zeroize"))]
fn write_secret_file(path: impl AsRef<Path>, data: &[u8]) -> Result<(), Error> {
    use std::{io::Write, os::unix::fs::OpenOptionsExt};

    /// File permissions for secret data
    #[cfg(unix)]
    const SECRET_FILE_PERMS: u32 = 0o600;

    fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(SECRET_FILE_PERMS)
        .open(path)
        .and_then(|mut file| file.write_all(data))?;

    Ok(())
}

/// Write a file containing secret data to the filesystem
// TODO(tarcieri): permissions hardening on Windows
#[cfg(all(not(unix), feature = "std", feature = "zeroize"))]
fn write_secret_file(path: impl AsRef<Path>, data: &[u8]) -> Result<(), Error> {
    fs::write(path, data)?;
    Ok(())
}
