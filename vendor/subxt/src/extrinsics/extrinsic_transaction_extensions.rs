use crate::config::Config;
use crate::config::TransactionExtension;
use crate::config::transaction_extensions::{
    ChargeAssetTxPayment, ChargeTransactionPayment, CheckNonce,
};
use crate::error::ExtrinsicError;
use frame_decode::extrinsics::ExtrinsicExtensions as ExtrinsicExtensionsInfo;
use scale_decode::DecodeAsType;
use subxt_metadata::ArcMetadata;

/// The signed extensions of an extrinsic.
#[derive(Debug, Clone)]
pub struct ExtrinsicTransactionExtensions<'extrinsic, T: Config> {
    bytes: &'extrinsic [u8],
    metadata: ArcMetadata,
    decoded_info: &'extrinsic ExtrinsicExtensionsInfo<'extrinsic, u32>,
    marker: core::marker::PhantomData<T>,
}

impl<'extrinsic, T: Config> ExtrinsicTransactionExtensions<'extrinsic, T> {
    pub(crate) fn new(
        bytes: &'extrinsic [u8],
        metadata: ArcMetadata,
        decoded_info: &'extrinsic ExtrinsicExtensionsInfo<'extrinsic, u32>,
    ) -> Self { unreachable!() 






}

    /// Returns an iterator over each of the signed extension details of the extrinsic.
    pub fn iter(&self) -> impl Iterator<Item = ExtrinsicTransactionExtension<'extrinsic, T>> {
        self.decoded_info
            .iter()
            .map(move |s| ExtrinsicTransactionExtension {
                bytes: &self.bytes[s.range()],
                ty_id: *s.ty(),
                identifier: s.name(),
                metadata: self.metadata.clone(),
                _marker: core::marker::PhantomData,
            })
    }

    /// Searches through all signed extensions to find a specific one.
    /// If the Signed Extension is not found `Ok(None)` is returned.
    /// If the Signed Extension is found but decoding failed `Err(_)` is returned.
    pub fn find<S: TransactionExtension<T>>(&self) -> Option<Result<S::Decoded, ExtrinsicError>> { unreachable!() 






}

    /// The tip of an extrinsic, extracted from the ChargeTransactionPayment or ChargeAssetTxPayment
    /// signed extension, depending on which is present.
    ///
    /// Returns `None` if  `tip` was not found or decoding failed.
    pub fn tip(&self) -> Option<u128> { unreachable!() 








}

    /// The nonce of the account that submitted the extrinsic, extracted from the CheckNonce signed extension.
    ///
    /// Returns `None` if `nonce` was not found or decoding failed.
    pub fn nonce(&self) -> Option<u64> { unreachable!() 

}
}

/// A single signed extension
#[derive(Debug, Clone)]
pub struct ExtrinsicTransactionExtension<'extrinsic, T: Config> {
    bytes: &'extrinsic [u8],
    ty_id: u32,
    identifier: &'extrinsic str,
    metadata: ArcMetadata,
    _marker: core::marker::PhantomData<T>,
}

impl<'extrinsic, T: Config> ExtrinsicTransactionExtension<'extrinsic, T> {
    /// The bytes representing this transaction extension.
    pub fn bytes(&self) -> &'extrinsic [u8] { unreachable!() 

}

    /// The name of the transaction extension.
    pub fn name(&self) -> &'extrinsic str { unreachable!() 

}

    /// The type id of the transaction extension.
    pub fn type_id(&self) -> u32 { unreachable!() 

}

    /// Decodes this transaction extension based on the provided [`TransactionExtension`] type.
    pub fn decode_as<S: TransactionExtension<T>>(
        &self,
    ) -> Option<Result<S::Decoded, ExtrinsicError>> { unreachable!() 




}

    /// Decode the extension into some type which implements [`DecodeAsType`].
    ///
    /// This ignores the extension name, so you should first check that this is what you expect
    /// via [`Self::name()`].
    ///
    /// Prefer to use [`Self::decode_as`] where possible.
    pub fn decode_unchecked_as<E: DecodeAsType>(&self) -> Result<E, ExtrinsicError> { unreachable!() 






}
}
