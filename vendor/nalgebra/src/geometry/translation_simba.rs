use simba::simd::SimdValue;

use crate::base::OVector;
use crate::Scalar;

use crate::geometry::Translation;

impl<T: Scalar + SimdValue, const D: usize> SimdValue for Translation<T, D>
where
    T::Element: Scalar,
{
    const LANES: usize = T::LANES;
    type Element = Translation<T::Element, D>;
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
