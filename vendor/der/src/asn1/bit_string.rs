//! ASN.1 `BIT STRING` support.

pub mod allowed_len_bit_string;

use crate::{
    BytesRef, DecodeValue, DerOrd, EncodeValue, Error, ErrorKind, FixedTag, Header, Length, Reader,
    Result, Tag, ValueOrd, Writer,
};
use core::{cmp::Ordering, iter::FusedIterator};
use unused_bits::UnusedBits;

#[cfg(feature = "flagset")]
use core::mem::size_of_val;

/// ASN.1 `BIT STRING` type.
///
/// This type contains a sequence of any number of bits, modeled internally as
/// a sequence of bytes with a known number of "unused bits".
///
/// This is a zero-copy reference type which borrows from the input data.
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub struct BitStringRef<'a> {
    /// Number of unused bits in the final octet.
    unused_bits: UnusedBits,

    /// Bitstring represented as a slice of bytes.
    inner: &'a BytesRef,
}

impl<'a> BitStringRef<'a> {
    /// Create a new ASN.1 `BIT STRING` from a byte slice.
    ///
    /// Accepts an optional number of "unused bits" (0-7) which are omitted
    /// from the final octet. This number is 0 if the value is octet-aligned.
    ///
    /// # Errors
    /// Returns [`Error`] if any of the following occur:
    /// - `unused_bits` is invalid
    /// - `bytes` is too long
    /// - an overflow occurred calculating the bit length
    pub fn new(unused_bits: u8, bytes: &'a [u8]) -> Result<Self> { unreachable!() 







}

    /// Internal function. Assumptions:
    /// - [`UnusedBits`] was checked for given [`BytesRef`],
    /// - [`BitStringRef::bit_len_checked`] was called and returned `Ok`.
    pub(crate) fn new_unchecked(unused_bits: UnusedBits, inner: &'a BytesRef) -> Self { unreachable!() 

}

    /// Create a new ASN.1 `BIT STRING` from the given bytes.
    ///
    /// The "unused bits" are set to 0.
    ///
    /// # Errors
    /// Has the same error cases as [`BitStringRef::new`].
    pub fn from_bytes(bytes: &'a [u8]) -> Result<Self> { unreachable!() 

}

    /// Get the number of unused bits in this byte slice.
    #[must_use]
    pub fn unused_bits(&self) -> u8 { unreachable!() 

}

    /// Is the number of unused bits a value other than 0?
    #[must_use]
    pub fn has_unused_bits(&self) -> bool { unreachable!() 

}

    /// Get the length of this `BIT STRING` in bits, or `None` if the value overflows.
    ///
    /// Ensured to be valid in the constructor.
    fn bit_len_checked(&self) -> Option<usize> { unreachable!() 




}

    /// Get the length of this `BIT STRING` in bits.
    #[must_use]
    pub fn bit_len(&self) -> usize { unreachable!() 





}

    /// Get the number of bytes/octets needed to represent this `BIT STRING`
    /// when serialized in an octet-aligned manner.
    #[must_use]
    pub fn byte_len(&self) -> Length { unreachable!() 

}

    /// Is the inner byte slice empty?
    #[must_use]
    pub fn is_empty(&self) -> bool { unreachable!() 

}

    /// Borrow the inner byte slice.
    ///
    /// Returns `None` if the number of unused bits is *not* equal to zero,
    /// i.e. if the `BIT STRING` is not octet aligned.
    ///
    /// Use [`BitString::raw_bytes`] to obtain access to the raw value
    /// regardless of the presence of unused bits.
    #[must_use]
    pub fn as_bytes(&self) -> Option<&'a [u8]> { unreachable!() 





}

    /// Borrow the raw bytes of this `BIT STRING`.
    ///
    /// Note that the byte string may contain extra unused bits in the final
    /// octet. If the number of unused bits is expected to be 0, the
    /// [`BitStringRef::as_bytes`] function can be used instead.
    #[must_use]
    pub fn raw_bytes(&self) -> &'a [u8] { unreachable!() 

}

    /// Iterator over the bits of this `BIT STRING`.
    #[must_use]
    pub fn bits(self) -> BitStringIter<'a> { unreachable!() 




}

    /// Returns Some(bit) if index is valid
    #[must_use]
    pub fn get(&self, position: usize) -> Option<bool> { unreachable!() 







}
}

impl_any_conversions!(BitStringRef<'a>, 'a);

impl<'a> DecodeValue<'a> for BitStringRef<'a> {
    type Error = Error;

    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { unreachable!() 





}
}

impl EncodeValue for BitStringRef<'_> {
    fn value_len(&self) -> Result<Length> { unreachable!() 

}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 


}
}

impl ValueOrd for BitStringRef<'_> {
    fn value_cmp(&self, other: &Self) -> Result<Ordering> { unreachable!() 




}
}

impl<'a> From<&BitStringRef<'a>> for BitStringRef<'a> {
    fn from(value: &BitStringRef<'a>) -> BitStringRef<'a> { unreachable!() 

}
}

impl<'a> TryFrom<&'a [u8]> for BitStringRef<'a> {
    type Error = Error;

    fn try_from(bytes: &'a [u8]) -> Result<BitStringRef<'a>> { unreachable!() 

}
}

/// Hack for simplifying the custom derive use case.
impl<'a> TryFrom<&&'a [u8]> for BitStringRef<'a> {
    type Error = Error;

    fn try_from(bytes: &&'a [u8]) -> Result<BitStringRef<'a>> { unreachable!() 

}
}

impl<'a, const N: usize> TryFrom<&'a [u8; N]> for BitStringRef<'a> {
    type Error = Error;

    fn try_from(bytes: &'a [u8; N]) -> Result<BitStringRef<'a>> { unreachable!() 

}
}

impl<'a, const N: usize> TryFrom<BitStringRef<'a>> for [u8; N] {
    type Error = Error;

    fn try_from(bit_string: BitStringRef<'a>) -> Result<Self> { unreachable!() 




}
}

impl<'a> TryFrom<BitStringRef<'a>> for &'a [u8] {
    type Error = Error;

    fn try_from(bit_string: BitStringRef<'a>) -> Result<&'a [u8]> { unreachable!() 



}
}

impl FixedTag for BitStringRef<'_> {
    const TAG: Tag = Tag::BitString;
}

/// [`AsBitStringRef`] marks object that will act like a `BitString`.
///
/// It will allow to get a [`BitStringRef`] that points back to the underlying bytes.
///
/// Note: this trait does not simplify to [`AsRef<BitStringRef>`], because `BIT STRING`
/// contains unused bits prefix and therefore cannot be a simple `&'a BitStringRef` slice.
pub trait AsBitStringRef {
    /// Borrows the owned or ref `BIT STRING` as [`BitStringRef`]
    fn as_bit_string_ref(&self) -> BitStringRef<'_>;
}

impl AsBitStringRef for BitStringRef<'_> {
    fn as_bit_string_ref(&self) -> BitStringRef<'_> { unreachable!() 

}
}

/// Sealed, so that `UnusedBits` newtype can't be created directly
mod unused_bits {
    use core::ops::Deref;

    use crate::{Result, Tag};

    /// Value in range `0..=7`
    ///
    /// Must be zero for empty `BIT STRING`.
    #[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
    pub(crate) struct UnusedBits(u8);

    impl UnusedBits {
        /// Maximum number of unused bits allowed.
        pub const MAX_UNUSED_BITS: u8 = 7;

        /// Represents number of "unused bits" (0-7) in `BIT STRING` which are omitted
        /// from the final octet. This number is 0 if the value is octet-aligned.
        pub fn new(unused_bits: u8, bytes: &[u8]) -> Result<Self> { unreachable!() 





}
    }
    impl Deref for UnusedBits {
        type Target = u8;

        fn deref(&self) -> &Self::Target { unreachable!() 

}
    }
}

// Implement by hand because the derive would create invalid values.
// Use the constructor to create a valid value.
#[cfg(feature = "arbitrary")]
impl<'a> arbitrary::Arbitrary<'a> for BitStringRef<'a> {
    fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> { unreachable!() 





}

    fn size_hint(depth: usize) -> (usize, Option<usize>) { unreachable!() 

}
}

#[cfg(feature = "alloc")]
pub use self::allocating::BitString;

#[cfg(feature = "alloc")]
mod allocating {
    use super::*;
    use crate::{asn1::Any, referenced::*};
    use alloc::vec::Vec;

    /// Owned form of ASN.1 `BIT STRING` type.
    ///
    /// This type provides the same functionality as [`BitStringRef`] but owns the
    /// backing data.
    #[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
    pub struct BitString {
        /// Number of unused bits in the final octet.
        unused_bits: UnusedBits,

        /// Bitstring represented as a slice of bytes.
        inner: Vec<u8>,
    }

    impl BitString {
        /// Maximum number of unused bits allowed.
        pub const MAX_UNUSED_BITS: u8 = 7;

        /// Create a new ASN.1 `BIT STRING` from a byte slice.
        ///
        /// Accepts an optional number of "unused bits" (0-7) which are omitted
        /// from the final octet. This number is 0 if the value is octet-aligned.
        ///
        /// # Errors
        /// Returns [`Error`] if any of the following occur:
        /// - `unused_bits` is invalid
        /// - `bytes` is too long
        /// - an overflow occurred calculating the bit length
        pub fn new(unused_bits: u8, bytes: impl Into<Vec<u8>>) -> Result<Self> { unreachable!() 









}

        /// Create a new ASN.1 `BIT STRING` from the given bytes.
        ///
        /// The "unused bits" are set to 0.
        ///
        /// # Errors
        /// If `bytes` is too long.
        pub fn from_bytes(bytes: &[u8]) -> Result<Self> { unreachable!() 

}

        /// Get the number of unused bits in the octet serialization of this
        /// `BIT STRING`.
        #[must_use]
        pub fn unused_bits(&self) -> u8 { unreachable!() 

}

        /// Is the number of unused bits a value other than 0?
        #[must_use]
        pub fn has_unused_bits(&self) -> bool { unreachable!() 

}

        /// Returns inner [`BytesRef`] slice.
        pub(crate) fn bytes_ref(&self) -> &BytesRef { unreachable!() 


}

        /// Get the length of this `BIT STRING` in bits, or `None` if the value overflows.
        ///
        /// Ensured to be valid in the constructor.
        fn bit_len_checked(&self) -> Option<usize> { unreachable!() 

}

        /// Get the length of this `BIT STRING` in bits.
        #[must_use]
        pub fn bit_len(&self) -> usize { unreachable!() 





}

        /// Is the inner byte slice empty?
        #[must_use]
        pub fn is_empty(&self) -> bool { unreachable!() 

}

        /// Borrow the inner byte slice.
        ///
        /// Returns `None` if the number of unused bits is *not* equal to zero,
        /// i.e. if the `BIT STRING` is not octet aligned.
        ///
        /// Use [`BitString::raw_bytes`] to obtain access to the raw value
        /// regardless of the presence of unused bits.
        #[must_use]
        pub fn as_bytes(&self) -> Option<&[u8]> { unreachable!() 





}

        /// Borrow the raw bytes of this `BIT STRING`.
        #[must_use]
        pub fn raw_bytes(&self) -> &[u8] { unreachable!() 

}

        /// Iterator over the bits of this `BIT STRING`.
        #[must_use]
        pub fn bits(&self) -> BitStringIter<'_> { unreachable!() 

}

        /// Returns Some(bit) if index is valid
        #[must_use]
        pub fn get(&self, position: usize) -> Option<bool> { unreachable!() 

}
    }

    impl_any_conversions!(BitString);

    impl<'a> DecodeValue<'a> for BitString {
        type Error = Error;

        fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { unreachable!() 




}
    }

    impl EncodeValue for BitString {
        fn value_len(&self) -> Result<Length> { unreachable!() 

}

        fn encode_value(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 


}
    }

    impl FixedTag for BitString {
        const TAG: Tag = Tag::BitString;
    }

    impl<'a> From<&'a BitString> for BitStringRef<'a> {
        fn from(bit_string: &'a BitString) -> BitStringRef<'a> { unreachable!() 


}
    }

    impl From<BitStringRef<'_>> for Any {
        fn from(bit_string_ref: BitStringRef<'_>) -> Any { unreachable!() 

}
    }

    impl From<&BitStringRef<'_>> for Any {
        fn from(bit_string_ref: &BitStringRef<'_>) -> Any { unreachable!() 

}
    }

    impl From<BitString> for Any {
        fn from(bit_string: BitString) -> Any { unreachable!() 

}
    }

    impl From<&BitString> for Any {
        fn from(bit_string: &BitString) -> Any { unreachable!() 

}
    }

    /// Hack for simplifying the custom derive use case.
    impl<'a> TryFrom<&'a Vec<u8>> for BitStringRef<'a> {
        type Error = Error;

        fn try_from(bytes: &'a Vec<u8>) -> Result<BitStringRef<'a>> { unreachable!() 

}
    }

    /// Hack for simplifying the custom derive use case.
    impl<'a> TryFrom<BitStringRef<'a>> for Vec<u8> {
        type Error = Error;

        fn try_from(bit_string: BitStringRef<'a>) -> Result<Vec<u8>> { unreachable!() 




}
    }

    impl ValueOrd for BitString {
        fn value_cmp(&self, other: &Self) -> Result<Ordering> { unreachable!() 




}
    }

    // Implement by hand because the derive would create invalid values.
    // Use the constructor to create a valid value.
    #[cfg(feature = "arbitrary")]
    impl<'a> arbitrary::Arbitrary<'a> for BitString {
        fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> arbitrary::Result<Self> { unreachable!() 





}

        fn size_hint(depth: usize) -> (usize, Option<usize>) { unreachable!() 

}
    }

    impl<'a> RefToOwned<'a> for BitStringRef<'a> {
        type Owned = BitString;
        fn ref_to_owned(&self) -> Self::Owned { unreachable!() 




}
    }

    impl OwnedToRef for BitString {
        type Borrowed<'a> = BitStringRef<'a>;
        fn owned_to_ref(&self) -> Self::Borrowed<'_> { unreachable!() 

}
    }

    impl AsBitStringRef for BitString {
        fn as_bit_string_ref(&self) -> BitStringRef<'_> { unreachable!() 

}
    }
}

/// Iterator over the bits of a [`BitString`].
#[derive(Debug)]
pub struct BitStringIter<'a> {
    /// [`BitString`] being iterated over.
    bit_string: BitStringRef<'a>,

    /// Current bit position within the iterator.
    position: usize,
}

impl Iterator for BitStringIter<'_> {
    type Item = bool;

    #[allow(clippy::arithmetic_side_effects)]
    fn next(&mut self) -> Option<bool> { unreachable!() 








}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 


}
}

impl ExactSizeIterator for BitStringIter<'_> {
    fn len(&self) -> usize { unreachable!() 

}
}

impl FusedIterator for BitStringIter<'_> {}

#[cfg(feature = "flagset")]
impl<T: flagset::Flags> FixedTag for flagset::FlagSet<T> {
    const TAG: Tag = BitStringRef::TAG;
}

/// Compares the BIT STRING encodings (X.690 11.6 orders `SET OF` components by their
/// encodings). The encoding puts flag 0 in the most significant bit of the first octet and drops
/// trailing zero bits, so this differs from comparing [`FlagSet::bits`][flagset::FlagSet::bits]
/// as an integer.
#[cfg(feature = "flagset")]
impl<T> ValueOrd for flagset::FlagSet<T>
where
    T: flagset::Flags,
    T::Type: From<bool>,
    T::Type: core::ops::Shl<usize, Output = T::Type>,
    u128: From<T::Type>,
{
    fn value_cmp(&self, other: &Self) -> Result<Ordering> { unreachable!() 





}
}

#[cfg(feature = "flagset")]
#[allow(clippy::arithmetic_side_effects)]
impl<'a, T> DecodeValue<'a> for flagset::FlagSet<T>
where
    T: flagset::Flags,
    T::Type: From<bool>,
    T::Type: core::ops::Shl<usize, Output = T::Type>,
{
    type Error = Error;

    fn decode_value<R: Reader<'a>>(reader: &mut R, header: Header) -> Result<Self> { unreachable!() 














}
}

#[cfg(feature = "flagset")]
#[allow(clippy::arithmetic_side_effects)]
#[inline(always)]
fn encode_flagset<T>(set: &flagset::FlagSet<T>) -> (usize, [u8; 16])
where
    T: flagset::Flags,
    u128: From<T::Type>,
{
    let bits: u128 = set.bits().into();
    let mut swap = 0u128;

    for i in 0..128 {
        let on = bits & (1 << i);
        swap |= on >> i << (128 - i - 1);
    }

    (bits.leading_zeros() as usize, swap.to_be_bytes())
}

#[cfg(feature = "flagset")]
#[allow(clippy::cast_possible_truncation, clippy::arithmetic_side_effects)]
impl<T: flagset::Flags> EncodeValue for flagset::FlagSet<T>
where
    T::Type: From<bool>,
    T::Type: core::ops::Shl<usize, Output = T::Type>,
    u128: From<T::Type>,
{
    fn value_len(&self) -> Result<Length> { unreachable!() 



}

    fn encode_value(&self, writer: &mut impl Writer) -> Result<()> { unreachable!() 



}
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use core::cmp::Ordering;

    use super::{BitStringRef, Result, Tag};
    use crate::asn1::AnyRef;
    use hex_literal::hex;

    /// Parse a `BitString` from an ASN.1 `Any` value to test decoding behaviors.
    fn parse_bitstring(bytes: &[u8]) -> Result<BitStringRef<'_>> {
        AnyRef::new(Tag::BitString, bytes)?.try_into()
    }

    #[test]
    fn decode_empty_bitstring() {
        let bs = parse_bitstring(&hex!("00")).unwrap();
        assert_eq!(bs.as_bytes().unwrap(), &[]);
    }

    #[test]
    fn decode_non_empty_bitstring() {
        let bs = parse_bitstring(&hex!("00010203")).unwrap();
        assert_eq!(bs.as_bytes().unwrap(), &[0x01, 0x02, 0x03]);
    }

    #[test]
    fn decode_bitstring_with_unused_bits() {
        let bs = parse_bitstring(&hex!("066e5dc0")).unwrap();
        assert_eq!(bs.unused_bits(), 6);
        assert_eq!(bs.raw_bytes(), &hex!("6e5dc0"));

        // Expected: 011011100101110111
        let mut bits = bs.bits();
        assert_eq!(bits.len(), 18);

        for bit in [0, 1, 1, 0, 1, 1, 1, 0, 0, 1, 0, 1, 1, 1, 0, 1, 1, 1] {
            assert_eq!(u8::from(bits.next().unwrap()), bit);
        }

        // Ensure `None` is returned on successive calls
        assert_eq!(bits.next(), None);
        assert_eq!(bits.next(), None);
    }

    #[test]
    fn reject_unused_bits_in_empty_string() {
        assert_eq!(
            parse_bitstring(&[0x03]).err().unwrap().kind(),
            Tag::BitString.value_error()
        );
    }

    #[test]
    fn bitstring_valueord_value_cmp() {
        use crate::ord::DerOrd;

        let bs1 = parse_bitstring(&hex!("00010204")).unwrap();
        let bs2 = parse_bitstring(&hex!("00010203")).unwrap();
        assert_eq!(bs1.der_cmp(&bs2), Ok(Ordering::Greater));
    }

    #[cfg(feature = "flagset")]
    #[test]
    fn flagset_valueord_is_encoding_order() {
        use crate::{DerOrd, Encode, ValueOrd};

        flagset::flags! {
            enum Flags: u16 {
                A, B, C, D, E, F, G, H, I,
            }
        }

        // {A} encodes as `03 02 07 80`, {B} as `03 02 06 40`: {B} sorts first.
        let a = flagset::FlagSet::from(Flags::A);
        let b = flagset::FlagSet::from(Flags::B);
        assert_eq!(b.value_cmp(&a), Ok(Ordering::Less));
        assert_eq!(a.der_cmp(&b), Ok(Ordering::Greater));

        // every pair agrees with the order of the encodings
        let all: [flagset::FlagSet<Flags>; 512] =
            core::array::from_fn(|i| flagset::FlagSet::new(u16::try_from(i).unwrap()).unwrap());
        for x in &all {
            for y in &all {
                let mut bx = [0u8; 8];
                let mut by = [0u8; 8];
                let ex = x.encode_to_slice(&mut bx).unwrap();
                let ey = y.encode_to_slice(&mut by).unwrap();
                assert_eq!(x.der_cmp(y), Ok(ex.cmp(ey)), "{x:?} vs {y:?}");
            }
        }
    }
}
