//! Point arithmetic implementation optimised for different curve equations
//!
//! Support for formulas specialized to the short Weierstrass equation's
//! 𝒂-coefficient.

use elliptic_curve::{Field, subtle::ConditionallySelectable};

use crate::{AffinePoint, PrimeCurveParams, ProjectivePoint};

mod sealed {
    use crate::{AffinePoint, PrimeCurveParams, ProjectivePoint};

    /// Elliptic point arithmetic implementation
    ///
    /// Provides implementation of point arithmetic (point addition, point doubling) which
    /// might be optimized for the curve.
    pub trait PointArithmetic<C: PrimeCurveParams> {
        /// Assigns `lhs + rhs` to `lhs`.
        fn add_assign(lhs: &mut ProjectivePoint<C>, rhs: &ProjectivePoint<C>);

        /// Assigns `lhs + rhs` to `lhs`.
        fn add_assign_mixed(lhs: &mut ProjectivePoint<C>, rhs: &AffinePoint<C>);

        /// Computes `point + point` and assigns it to `point`.
        fn double_in_place(point: &mut ProjectivePoint<C>);
    }
}

/// Allow crate-local visibility
pub(crate) use sealed::PointArithmetic;

// Debug-only checks to ensure we don't accidentally use formulas specialized for a different `a`.
#[inline(always)]
fn debug_assert_equation_a_is_minus_three<C: PrimeCurveParams>() {
    debug_assert_eq!(
        C::EQUATION_A,
        -C::FieldElement::from(3),
        "this implementation is only valid for C::EQUATION_A = -3"
    );
}

#[inline(always)]
fn debug_assert_equation_a_is_zero<C: PrimeCurveParams>() {
    debug_assert_eq!(
        C::EQUATION_A,
        C::FieldElement::ZERO,
        "this implementation is only valid for C::EQUATION_A = 0"
    );
}

/// The 𝒂-coefficient of the short Weierstrass equation does not have specific properties which
/// allow for an optimized implementation.
#[derive(Clone, Copy, Debug)]
pub struct EquationAIsGeneric;

impl<C: PrimeCurveParams> PointArithmetic<C> for EquationAIsGeneric {
    /// Implements complete addition for any curve
    ///
    /// Implements the complete addition formula from [Renes-Costello-Batina 2015]
    /// (Algorithm 1). The comments after each line indicate which algorithm steps
    /// are being performed.
    ///
    /// [Renes-Costello-Batina 2015]: https://eprint.iacr.org/2015/1060
    fn add_assign(lhs: &mut ProjectivePoint<C>, rhs: &ProjectivePoint<C>) { unreachable!() 














































}

    /// Implements complete mixed addition for curves with any `a`
    ///
    /// Implements the complete mixed addition formula from [Renes-Costello-Batina 2015]
    /// (Algorithm 2). The comments after each line indicate which algorithm
    /// steps are being performed.
    ///
    /// [Renes-Costello-Batina 2015]: https://eprint.iacr.org/2015/1060
    fn add_assign_mixed(lhs: &mut ProjectivePoint<C>, rhs: &AffinePoint<C>) { unreachable!() 







































}

    /// Implements point doubling for curves with any `a`
    ///
    /// Implements the exception-free point doubling formula from [Renes-Costello-Batina 2015]
    /// (Algorithm 3). The comments after each line indicate which algorithm
    /// steps are being performed.
    ///
    /// [Renes-Costello-Batina 2015]: https://eprint.iacr.org/2015/1060
    fn double_in_place(point: &mut ProjectivePoint<C>) { unreachable!() 





































}
}

/// The 𝒂-coefficient of the short Weierstrass equation is `-3`.
#[derive(Clone, Copy, Debug)]
pub struct EquationAIsMinusThree;

impl<C: PrimeCurveParams> PointArithmetic<C> for EquationAIsMinusThree {
    /// Implements complete addition for curves with `a = -3`
    ///
    /// Implements the complete addition formula from [Renes-Costello-Batina 2015]
    /// (Algorithm 4). The comments after each line indicate which algorithm steps
    /// are being performed.
    ///
    /// [Renes-Costello-Batina 2015]: https://eprint.iacr.org/2015/1060
    fn add_assign(lhs: &mut ProjectivePoint<C>, rhs: &ProjectivePoint<C>) { unreachable!() 






















}

    /// Implements complete mixed addition for curves with `a = -3`
    ///
    /// Implements the complete mixed addition formula from [Renes-Costello-Batina 2015]
    /// (Algorithm 5). The comments after each line indicate which algorithm
    /// steps are being performed.
    ///
    /// [Renes-Costello-Batina 2015]: https://eprint.iacr.org/2015/1060
    fn add_assign_mixed(lhs: &mut ProjectivePoint<C>, rhs: &AffinePoint<C>) { unreachable!() 

























}

    /// Implements point doubling for curves with `a = -3`
    ///
    /// Implements the exception-free point doubling formula from [Renes-Costello-Batina 2015]
    /// (Algorithm 6). The comments after each line indicate which algorithm
    /// steps are being performed.
    ///
    /// [Renes-Costello-Batina 2015]: https://eprint.iacr.org/2015/1060
    fn double_in_place(point: &mut ProjectivePoint<C>) { unreachable!() 




























}
}

/// The 𝒂-coefficient of the short Weierstrass equation is `0`.
#[derive(Clone, Copy, Debug)]
pub struct EquationAIsZero;

impl<C: PrimeCurveParams> PointArithmetic<C> for EquationAIsZero {
    /// Implements complete addition for curves with `a = 0`
    ///
    /// Implements the complete addition formula from [Renes-Costello-Batina 2015]
    /// (Algorithm 7). The comments after each line indicate which algorithm steps
    /// are being performed.
    ///
    /// [Renes-Costello-Batina 2015]: https://eprint.iacr.org/2015/1060
    fn add_assign(lhs: &mut ProjectivePoint<C>, rhs: &ProjectivePoint<C>) { unreachable!() 









































}

    /// Implements complete mixed addition for curves with `a = 0`
    ///
    /// Implements the complete mixed addition formula from [Renes-Costello-Batina 2015]
    /// (Algorithm 8). The comments after each line indicate which algorithm
    /// steps are being performed.
    ///
    /// [Renes-Costello-Batina 2015]: https://eprint.iacr.org/2015/1060
    fn add_assign_mixed(lhs: &mut ProjectivePoint<C>, rhs: &AffinePoint<C>) { unreachable!() 


































}

    /// Implements point doubling for curves with `a = 0`
    ///
    /// Implements the exception-free point doubling formula from [Renes-Costello-Batina 2015]
    /// (Algorithm 9). The comments after each line indicate which algorithm
    /// steps are being performed.
    ///
    /// [Renes-Costello-Batina 2015]: https://eprint.iacr.org/2015/1060
    fn double_in_place(point: &mut ProjectivePoint<C>) { unreachable!() 


























}
}
