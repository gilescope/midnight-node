use simba::simd::SimdValue;

use crate::base::{OMatrix, Scalar};

use crate::geometry::Rotation;

impl<T, const D: usize> SimdValue for Rotation<T, D>
where
    T: Scalar + SimdValue,
    T::Element: Scalar,
{
    const LANES: usize = T::LANES;
    type Element = Rotation<T::Element, D>;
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
