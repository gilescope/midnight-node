//! This module provides the matrix exponent (exp) function to square matrices.
//!
use crate::{
    base::{
        allocator::Allocator,
        dimension::{Const, Dim, DimMin, DimMinimum},
        DefaultAllocator,
    },
    convert, try_convert, ComplexField, OMatrix, RealField,
};

use crate::num::Zero;

/// Precomputed factorials for integers in range `0..=34`.
/// Note: `35!` does not fit into 128 bits.
// TODO: find a better place for this array?
const FACTORIAL: [u128; 35] = [
    1,
    1,
    2,
    6,
    24,
    120,
    720,
    5040,
    40320,
    362880,
    3628800,
    39916800,
    479001600,
    6227020800,
    87178291200,
    1307674368000,
    20922789888000,
    355687428096000,
    6402373705728000,
    121645100408832000,
    2432902008176640000,
    51090942171709440000,
    1124000727777607680000,
    25852016738884976640000,
    620448401733239439360000,
    15511210043330985984000000,
    403291461126605635584000000,
    10888869450418352160768000000,
    304888344611713860501504000000,
    8841761993739701954543616000000,
    265252859812191058636308480000000,
    8222838654177922817725562880000000,
    263130836933693530167218012160000000,
    8683317618811886495518194401280000000,
    295232799039604140847618609643520000000,
];

// https://github.com/scipy/scipy/blob/c1372d8aa90a73d8a52f135529293ff4edb98fc8/scipy/sparse/linalg/matfuncs.py
struct ExpmPadeHelper<T, D>
where
    T: ComplexField,
    D: DimMin<D>,
    DefaultAllocator: Allocator<D, D> + Allocator<DimMinimum<D, D>>,
{
    use_exact_norm: bool,
    ident: OMatrix<T, D, D>,

    a: OMatrix<T, D, D>,
    a2: Option<OMatrix<T, D, D>>,
    a4: Option<OMatrix<T, D, D>>,
    a6: Option<OMatrix<T, D, D>>,
    a8: Option<OMatrix<T, D, D>>,
    a10: Option<OMatrix<T, D, D>>,

    d4_exact: Option<T::RealField>,
    d6_exact: Option<T::RealField>,
    d8_exact: Option<T::RealField>,
    d10_exact: Option<T::RealField>,

    d4_approx: Option<T::RealField>,
    d6_approx: Option<T::RealField>,
    d8_approx: Option<T::RealField>,
    d10_approx: Option<T::RealField>,
}

impl<T, D> ExpmPadeHelper<T, D>
where
    T: ComplexField,
    D: DimMin<D>,
    DefaultAllocator: Allocator<D, D> + Allocator<DimMinimum<D, D>>,
{
    fn new(a: OMatrix<T, D, D>, use_exact_norm: bool) -> Self { unreachable!() 



















}

    fn calc_a2(&mut self) { unreachable!() 



}

    fn calc_a4(&mut self) { unreachable!() 





}

    fn calc_a6(&mut self) { unreachable!() 







}

    fn calc_a8(&mut self) { unreachable!() 







}

    fn calc_a10(&mut self) { unreachable!() 







}

    fn d4_tight(&mut self) -> T::RealField { unreachable!() 





}

    fn d6_tight(&mut self) -> T::RealField { unreachable!() 





}

    fn d8_tight(&mut self) -> T::RealField { unreachable!() 





}

    fn d10_tight(&mut self) -> T::RealField { unreachable!() 





}

    fn d4_loose(&mut self) -> T::RealField { unreachable!() 














}

    fn d6_loose(&mut self) -> T::RealField { unreachable!() 














}

    fn d8_loose(&mut self) -> T::RealField { unreachable!() 














}

    fn d10_loose(&mut self) -> T::RealField { unreachable!() 














}

    fn pade3(&mut self) -> (OMatrix<T, D, D>, OMatrix<T, D, D>) { unreachable!() 






}

    fn pade5(&mut self) -> (OMatrix<T, D, D>, OMatrix<T, D, D>) { unreachable!() 


















}

    fn pade7(&mut self) -> (OMatrix<T, D, D>, OMatrix<T, D, D>) { unreachable!() 























}

    fn pade9(&mut self) -> (OMatrix<T, D, D>, OMatrix<T, D, D>) { unreachable!() 




























}

    fn pade13_scaled(&mut self, s: u64) -> (OMatrix<T, D, D>, OMatrix<T, D, D>) { unreachable!() 








































}
}

/// Compute `n!`
#[inline(always)]
fn factorial(n: usize) -> u128 {
    match FACTORIAL.get(n) {
        Some(f) => *f,
        None => panic!("{}! is greater than u128::MAX", n),
    }
}

/// Compute the 1-norm of a non-negative integer power of a non-negative matrix.
fn onenorm_matrix_power_nonm<T, D>(a: &OMatrix<T, D, D>, p: usize) -> T
where
    T: RealField,
    D: Dim,
    DefaultAllocator: Allocator<D, D> + Allocator<D>,
{ unreachable!() 









}

fn ell<T, D>(a: &OMatrix<T, D, D>, m: usize) -> u64
where
    T: ComplexField,
    D: Dim,
    DefaultAllocator: Allocator<D, D> + Allocator<D> + Allocator<D> + Allocator<D, D>,
{ unreachable!() 
























}

fn solve_p_q<T, D>(u: OMatrix<T, D, D>, v: OMatrix<T, D, D>) -> OMatrix<T, D, D>
where
    T: ComplexField,
    D: DimMin<D, Output = D>,
    DefaultAllocator: Allocator<D, D> + Allocator<DimMinimum<D, D>>,
{ unreachable!() 




}

fn one_norm<T, D>(m: &OMatrix<T, D, D>) -> T::RealField
where
    T: ComplexField,
    D: Dim,
    DefaultAllocator: Allocator<D, D>,
{ unreachable!() 













}

impl<T: ComplexField, D> OMatrix<T, D, D>
where
    D: DimMin<D, Output = D>,
    DefaultAllocator: Allocator<D, D>
        + Allocator<DimMinimum<D, D>>
        + Allocator<D>
        + Allocator<D>
        + Allocator<D, D>,
{
    /// Computes exponential of this matrix
    #[must_use]
    pub fn exp(&self) -> Self { unreachable!() 

























































}
}

#[cfg(test)]
mod tests {
    #[test]
    #[allow(clippy::float_cmp)]
    fn one_norm() {
        use crate::Matrix3;
        let m = Matrix3::new(-3.0, 5.0, 7.0, 2.0, 6.0, 4.0, 0.0, 2.0, 8.0);

        assert_eq!(super::one_norm(&m), 19.0);
    }
}
