//! This module provides the matrix exponent (exp) function to square matrices.
//!
use crate::{
    base::{
        allocator::Allocator,
        dimension::{Dim, DimMin, DimMinimum},
        DefaultAllocator,
    }
, ComplexField, OMatrix, RealField,
};

use crate::num::Zero;










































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
