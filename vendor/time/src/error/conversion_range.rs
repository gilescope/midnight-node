//! Conversion range error

use core::fmt;

use crate::error;

/// An error type indicating that a conversion failed because the target type could not store the
/// initial value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConversionRange;

impl fmt::Display for ConversionRange {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl core::error::Error for ConversionRange {}

impl From<ConversionRange> for crate::Error {
    #[inline]
    fn from(err: ConversionRange) -> Self { unreachable!() 

}
}

impl TryFrom<crate::Error> for ConversionRange {
    type Error = error::DifferentVariant;

    #[inline]
    fn try_from(err: crate::Error) -> Result<Self, Self::Error> { unreachable!() 




}
}
