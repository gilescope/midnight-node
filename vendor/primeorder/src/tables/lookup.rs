//! Precomputed lookup tables which allow multiples of an elliptic curve point to be selected in
//! constant time.

use elliptic_curve::{
    group::Group,
    subtle::{Choice, ConditionallySelectable, ConstantTimeEq},
};

/// Internal constant for the number of entries in a [`LookupTable`].
///
/// This is defined separately from `LookupTable::SIZE` because we can't use an inherent associated
/// constant of a generic type in generic contexts, and this doesn't vary depending on `Point`.
const LUT_SIZE: usize = 8;

/// Lookup table containing precomputed values `[p, 2p, 3p, ..., 8p]`
#[derive(Clone, Copy, Debug, Default)]
pub struct LookupTable<Point> {
    points: [Point; LUT_SIZE],
}

impl<Point> LookupTable<Point>
where
    Point: ConditionallySelectable + Group,
{
    /// Number of entries in the lookup table.
    pub const SIZE: usize = LUT_SIZE;

    /// Compute a new lookup table from the given point.
    #[inline]
    pub fn new(p: Point) -> Self { unreachable!() 







}

    /// Given `-8 <= x <= 8`, returns `x * p` in constant time.
    #[allow(clippy::cast_sign_loss)]
    #[inline]
    pub fn select(&self, x: i8) -> Point { unreachable!() 





















}

    /// Given `-8 <= x <= 8`, returns `x * p` in variable time.
    #[allow(clippy::cast_sign_loss)]
    #[inline]
    pub fn select_vartime(&self, x: i8) -> Point { unreachable!() 










}
}
