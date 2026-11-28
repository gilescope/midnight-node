//! Random blinding support for [`Scalar`]

use super::Scalar;
use crate::{CurveArithmetic, ops::Invert};
use common::Generate;
use core::fmt;
use rand_core::{CryptoRng, TryCryptoRng};
use subtle::CtOption;
use zeroize::Zeroize;

#[cfg(feature = "getrandom")]
use common::getrandom::{self, SysRng, rand_core::UnwrapErr};

/// Scalar blinded with a randomly generated masking value.
///
/// This provides a randomly blinded impl of [`Invert`] which is useful for
/// e.g. ECDSA ephemeral (`k`) scalars.
///
/// It implements masked variable-time inversions using Stein's algorithm, which
/// may be helpful for performance on embedded platforms.
#[derive(Clone)]
pub struct BlindedScalar<C>
where
    C: CurveArithmetic,
{
    /// Actual scalar value.
    scalar: Scalar<C>,

    /// Mask value.
    mask: Scalar<C>,
}

impl<C: CurveArithmetic> fmt::Debug for BlindedScalar<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl<C> BlindedScalar<C>
where
    C: CurveArithmetic,
{
    /// Create a new [`BlindedScalar`] using the system's ambient secure RNG.
    #[cfg(feature = "getrandom")]
    pub fn new(scalar: Scalar<C>) -> Self { unreachable!() 

}

    /// Create a new [`BlindedScalar`] using the system's ambient secure RNG.
    ///
    /// # Errors
    /// Returns [`getrandom::Error`] if there is an internal failure in the system's secure RNG.
    #[cfg(feature = "getrandom")]
    pub fn try_new(scalar: Scalar<C>) -> Result<Self, getrandom::Error> { unreachable!() 

}

    /// Create a new [`BlindedScalar`] from a scalar and a [`CryptoRng`].
    pub fn new_from_rng<R: CryptoRng + ?Sized>(scalar: Scalar<C>, rng: &mut R) -> Self { unreachable!() 


}

    /// Create a new [`BlindedScalar`] from a scalar and a [`CryptoRng`].
    ///
    /// # Errors
    /// Returns `R::Error` in the event of an RNG failure.
    pub fn try_new_from_rng<R>(scalar: Scalar<C>, rng: &mut R) -> Result<Self, R::Error>
    where
        R: TryCryptoRng + ?Sized,
    { unreachable!() 


}
}

impl<C> AsRef<Scalar<C>> for BlindedScalar<C>
where
    C: CurveArithmetic,
{
    fn as_ref(&self) -> &Scalar<C> { unreachable!() 

}
}

impl<C> Invert for BlindedScalar<C>
where
    C: CurveArithmetic,
{
    type Output = CtOption<Scalar<C>>;

    fn invert(&self) -> CtOption<Scalar<C>> { unreachable!() 





}
}

impl<C> Drop for BlindedScalar<C>
where
    C: CurveArithmetic,
{
    fn drop(&mut self) { unreachable!() 


}
}
