use num_complex::Complex;
use simba::simd::SimdValue;
use std::ops::Deref;

use crate::base::Unit;
use crate::geometry::UnitComplex;
use crate::SimdRealField;

impl<T: SimdRealField> SimdValue for UnitComplex<T>
where
    T::Element: SimdRealField,
{
    const LANES: usize = T::LANES;
    type Element = UnitComplex<T::Element>;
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
