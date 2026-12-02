//! Decoders for percent-encoding.

use core::fmt;

#[cfg(feature = "alloc")]
use alloc::borrow::Cow;
#[cfg(feature = "alloc")]
use alloc::string::{FromUtf8Error, String};

use crate::parser::str::strip_decode_xdigits2;

/// Returns the result of [`percent-decode`] algorithm in the WHATWG URL Standard.
///
/// [`percent-decode`]: https://url.spec.whatwg.org/#percent-decode
///
/// # Examples
///
/// ```
/// use iri_string::percent_encode::decode::decode_whatwg_bytes;
///
/// let decoded = decode_whatwg_bytes(b"hello%20world");
///
/// assert_eq!(decoded.not_yet_decoded(), &b"hello%20world"[..]);
///
/// // This requires `alloc` feature since
/// // `into_bytes()` returns `Cow<'_, [u8]>`.
/// # #[cfg(feature = "alloc")]
/// assert_eq!(decoded.into_bytes(), &b"hello world"[..]);
/// ```
#[inline]
#[must_use]
pub fn decode_whatwg_bytes(bytes: &[u8]) -> PercentDecodedWhatwgBytes<'_> { unreachable!() 

}

/// A percent-decoded string based on [`percent-decode`] algorithm of the WHATWG URL standard.
///
/// Note that this type does not guarantee that the string is valid
/// percent-encoded string. The raw string may have stray percent character or
/// the following digits may be invalid as hexadecimal digits.
///
/// Note that comparisons and hashing via std traits (such as `Eq` and `Hash`)
/// will use the raw value, not the content after decoding.
///
/// [`percent-decode`]: https://url.spec.whatwg.org/#percent-decode
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PercentDecodedWhatwgBytes<'a> {
    /// Not-yet-decoded string.
    not_yet_decoded: &'a [u8],
}

impl<'a> PercentDecodedWhatwgBytes<'a> {
    /// Creates a `PercentDecodedWhatwgBytes` from the possibly non-decoded raw bytes.
    #[inline]
    #[must_use]
    fn from_raw(not_yet_decoded: &'a [u8]) -> Self { unreachable!() 

}

    /// Returns the not-yet-decoded input bytes.
    ///
    /// # Examples
    ///
    /// ```
    /// use iri_string::percent_encode::decode::decode_whatwg_bytes;
    ///
    /// let decoded = decode_whatwg_bytes(b"hello%20world");
    ///
    /// assert_eq!(decoded.not_yet_decoded(), &b"hello%20world"[..]);
    /// ```
    #[inline]
    #[must_use]
    pub fn not_yet_decoded(&self) -> &'a [u8] { unreachable!() 

}

    /// Decodes the bytes as much as possible.
    ///
    /// If the string contains a decodable percent-encoded triplet, returns
    /// a tuple of:
    ///
    /// 1. the length of the prefix that contains no percent-encoded triplets,
    /// 1. the first decoded byte, and
    /// 1. the suffix after the decoded percent-encoded triplet.
    #[must_use]
    fn try_non_allocating_decode(&self) -> Option<(usize, u8, &'a [u8])> { unreachable!() 
























}

    /// Returns the decoded bytes as a slice if no memory allocation is needed.
    ///
    /// # Examples
    ///
    /// ```
    /// use iri_string::percent_encode::decode::decode_whatwg_bytes;
    ///
    /// let no_alloc = decode_whatwg_bytes(b"99% unsafe");
    /// assert_eq!(no_alloc.to_bytes(), Some(&b"99% unsafe"[..]));
    ///
    /// let alloc_needed = decode_whatwg_bytes(b"hello%20world");
    /// assert_eq!(alloc_needed.to_bytes(), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn to_bytes(&self) -> Option<&'a [u8]> { unreachable!() 




}

    /// Decodes the bytes, based on [`percent-decode`] algorithm of the WHATWG URL standard.
    ///
    /// # Examples
    ///
    /// ```
    /// use iri_string::percent_encode::decode::decode_whatwg_bytes;
    ///
    /// let decoded = decode_whatwg_bytes(b"hello%20world");
    /// assert_eq!(decoded.into_bytes(), &b"hello world"[..]);
    /// ```
    ///
    /// [`percent-decode`]: https://url.spec.whatwg.org/#percent-decode
    #[cfg(feature = "alloc")]
    #[inline]
    #[must_use]
    pub fn into_bytes(&self) -> Cow<'a, [u8]> { unreachable!() 


























}

    /// Decodes the bytes into a string, based on [`percent-decode`] algorithm
    /// of the WHATWG URL standard.
    ///
    /// # Examples
    ///
    /// ```
    /// use iri_string::percent_encode::decode::decode_whatwg_bytes;
    ///
    /// let decoded = decode_whatwg_bytes(b"hello%20world");
    /// assert_eq!(
    ///     decoded.into_string(),
    ///     Ok("hello world".to_owned())
    /// );
    /// ```
    ///
    /// [`percent-decode`]: https://url.spec.whatwg.org/#percent-decode
    #[cfg(feature = "alloc")]
    #[inline]
    pub fn into_string(&self) -> Result<String, FromUtf8Error> { unreachable!() 

}

    /// Returns an iterator of decoded fragments.
    ///
    /// # Examples
    ///
    /// ```
    /// use iri_string::percent_encode::decode::{
    ///     decode_whatwg_bytes, DecodedFragment,
    /// };
    ///
    /// let mut i = decode_whatwg_bytes(b"100% hello%20world")
    ///     .bytes_fragments();
    ///
    /// assert_eq!(i.next(), Some(DecodedFragment::Direct(b"100")));
    /// assert_eq!(i.next(), Some(DecodedFragment::StrayPercent));
    /// assert_eq!(i.next(), Some(DecodedFragment::Direct(b" hello")));
    /// assert_eq!(i.next(), Some(DecodedFragment::DecodedByte(b' ')));
    /// assert_eq!(i.next(), Some(DecodedFragment::Direct(b"world")));
    /// assert_eq!(i.next(), None);
    /// ```
    #[inline]
    #[must_use]
    pub fn bytes_fragments(&self) -> PercentDecodedBytesFragments<'a> { unreachable!() 



}
}

impl fmt::Debug for PercentDecodedWhatwgBytes<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 







}
}

/// Fragments in a percent-decodable byte sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DecodedFragment<'a> {
    /// Bytes without percent characters nor percent-encoded triplets.
    Direct(&'a [u8]),
    /// A decoded byte from a percent-encoded triplet.
    DecodedByte(u8),
    /// A percent character that does not form a valid percent-encoded triplet.
    StrayPercent,
}

/// An iterator of fragments in a percent-decodable byte sequence.
//
// NOTE: Do not implement `Copy` since an iterator type with `Copy` is a foot-gun.
#[derive(Clone)]
pub struct PercentDecodedBytesFragments<'a> {
    /// Remaining string to decode.
    rest: &'a [u8],
}

impl fmt::Debug for PercentDecodedBytesFragments<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 







}
}

impl<'a> PercentDecodedBytesFragments<'a> {
    /// Returns the remaining not-yet-decoded bytes.
    ///
    /// # Examples
    ///
    /// ```
    /// use iri_string::percent_encode::decode::{
    ///     decode_whatwg_bytes, DecodedFragment,
    /// };
    ///
    /// let mut i = decode_whatwg_bytes(b"hello%20world")
    ///     .bytes_fragments();
    ///
    /// assert_eq!(i.next(), Some(DecodedFragment::Direct(b"hello")));
    /// assert_eq!(i.not_yet_decoded(), &b"%20world"[..]);
    /// ```
    #[inline]
    #[must_use]
    pub fn not_yet_decoded(&self) -> &'a [u8] { unreachable!() 

}
}

impl<'a> Iterator for PercentDecodedBytesFragments<'a> {
    type Item = DecodedFragment<'a>;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 





























}
}
