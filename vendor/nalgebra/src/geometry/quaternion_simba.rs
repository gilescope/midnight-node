use simba::simd::SimdValue;

use crate::base::Vector4;
use crate::geometry::{Quaternion, UnitQuaternion};
use crate::Scalar;

impl<T: Scalar + SimdValue> SimdValue for Quaternion<T>
where
    T::Element: Scalar,
{
    const LANES: usize = T::LANES;
    type Element = Quaternion<T::Element>;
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

impl<T: Scalar + SimdValue> SimdValue for UnitQuaternion<T>
where
    T::Element: Scalar,
{
    const LANES: usize = T::LANES;
    type Element = UnitQuaternion<T::Element>;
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
