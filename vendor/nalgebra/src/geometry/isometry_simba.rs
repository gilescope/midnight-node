use simba::simd::SimdValue;

use crate::SimdRealField;

use crate::geometry::{AbstractRotation, Isometry, Translation};

impl<T: SimdRealField, R, const D: usize> SimdValue for Isometry<T, R, D>
where
    T::Element: SimdRealField,
    R: SimdValue<SimdBool = T::SimdBool> + AbstractRotation<T, D>,
    R::Element: AbstractRotation<T::Element, D>,
{
    const LANES: usize = T::LANES;
    type Element = Isometry<T::Element, R::Element, D>;
    type SimdBool = T::SimdBool;

    #[inline]
    fn splat(val: Self::Element) -> Self { unreachable!() 

}

    #[inline]
    fn extract(&self, i: usize) -> Self::Element { unreachable!() 

}

    #[inline]
    unsafe fn extract_unchecked(&self, i: usize) -> Self::Element { unreachable!() 




}

    #[inline]
    fn replace(&mut self, i: usize, val: Self::Element) { unreachable!() 


}

    #[inline]
    unsafe fn replace_unchecked(&mut self, i: usize, val: Self::Element) { unreachable!() 


}

    #[inline]
    fn select(self, cond: Self::SimdBool, other: Self) -> Self { unreachable!() 




}
}
