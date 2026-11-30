// Copyright 2019-2026 Parity Technologies (UK) Ltd.
// This file is dual-licensed as Apache-2.0 or GPL-3.0.
// see LICENSE for license details.

use crate::error::StorageValueError;
use core::marker::PhantomData;
use frame_decode::storage::StorageInfo;
use scale_decode::DecodeAsType;
use scale_info::PortableRegistry;
use std::sync::Arc;

/// This represents a storage value.
#[derive(Debug)]
pub struct StorageValue<'info, Value> {
    pub(crate) info: Arc<StorageInfo<'info, u32>>,
    pub(crate) types: &'info PortableRegistry,
    bytes: Vec<u8>,
    marker: PhantomData<Value>,
}

impl<'info, Value: DecodeAsType> StorageValue<'info, Value> {
    pub(crate) fn new(
        info: Arc<StorageInfo<'info, u32>>,
        types: &'info PortableRegistry,
        bytes: Vec<u8>,
    ) -> StorageValue<'info, Value> { unreachable!() 






}

    /// Get the raw bytes for this storage value.
    pub fn bytes(&self) -> &[u8] { unreachable!() 

}

    /// The type ID for this storage value.
    pub fn type_id(&self) -> u32 { unreachable!() 

}

    /// Consume this storage value and return the raw bytes.
    pub fn into_bytes(self) -> Vec<u8> { unreachable!() 

}

    /// Decode this storage value into the provided response type.
    pub fn decode(&self) -> Result<Value, StorageValueError> { unreachable!() 

}

    /// Decode this storage value into an arbitrary type.
    pub fn decode_as<T: DecodeAsType>(&self) -> Result<T, StorageValueError> { unreachable!() 

















}

    /// Visit this storage value with the provided visitor, returning the output from it.
    pub fn visit<V>(&self, visitor: V) -> Result<V::Value<'_, 'info>, V::Error>
    where
        V: scale_decode::visitor::Visitor<TypeResolver = PortableRegistry>,
    { unreachable!() 






}
}
