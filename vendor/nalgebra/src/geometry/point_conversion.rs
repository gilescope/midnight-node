use num::{One, Zero};
use simba::scalar::{ClosedDivAssign, SubsetOf, SupersetOf};
use simba::simd::PrimitiveSimdValue;

use crate::base::allocator::Allocator;
use crate::base::dimension::{DimNameAdd, DimNameSum, U1};
use crate::base::{Const, DefaultAllocator, Matrix, OVector, Scalar};

use crate::geometry::Point;
use crate::{DimName, OPoint};

/*
 * This file provides the following conversions:
 * =============================================
 *
 * Point -> Point
 * Point -> Vector (homogeneous)
 */

impl<T1, T2, D: DimName> SubsetOf<OPoint<T2, D>> for OPoint<T1, D>
where
    T1: Scalar,
    T2: Scalar + SupersetOf<T1>,
    DefaultAllocator: Allocator<D>,
{
    #[inline]
    fn to_superset(&self) -> OPoint<T2, D> { unreachable!() 

}

    #[inline]
    fn is_in_subset(m: &OPoint<T2, D>) -> bool { unreachable!() 



}

    #[inline]
    fn from_superset_unchecked(m: &OPoint<T2, D>) -> Self { unreachable!() 

}
}

impl<T1, T2, D> SubsetOf<OVector<T2, DimNameSum<D, U1>>> for OPoint<T1, D>
where
    D: DimNameAdd<U1>,
    T1: Scalar,
    T2: Scalar + Zero + One + ClosedDivAssign + SupersetOf<T1>,
    DefaultAllocator: Allocator<D> + Allocator<DimNameSum<D, U1>>,
    // + Allocator<T1, D>
    // + Allocator<D>,
{
    #[inline]
    fn to_superset(&self) -> OVector<T2, DimNameSum<D, U1>> { unreachable!() 


}

    #[inline]
    fn is_in_subset(v: &OVector<T2, DimNameSum<D, U1>>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(v: &OVector<T2, DimNameSum<D, U1>>) -> Self { unreachable!() 




}
}

impl<T: Scalar + Zero + One, D: DimName> From<OPoint<T, D>> for OVector<T, DimNameSum<D, U1>>
where
    D: DimNameAdd<U1>,
    DefaultAllocator: Allocator<DimNameSum<D, U1>> + Allocator<D>,
{
    #[inline]
    fn from(t: OPoint<T, D>) -> Self { unreachable!() 

}
}

impl<T: Scalar, const D: usize> From<[T; D]> for Point<T, D> {
    #[inline]
    fn from(coords: [T; D]) -> Self { unreachable!() 



}
}

impl<T: Scalar, const D: usize> From<Point<T, D>> for [T; D] {
    #[inline]
    fn from(p: Point<T, D>) -> Self { unreachable!() 

}
}

impl<T: Scalar, D: DimName> From<OVector<T, D>> for OPoint<T, D>
where
    DefaultAllocator: Allocator<D>,
{
    #[inline]
    fn from(coords: OVector<T, D>) -> Self { unreachable!() 

}
}

impl<T: Scalar + Copy + PrimitiveSimdValue, const D: usize> From<[Point<T::Element, D>; 2]>
    for Point<T, D>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 2]>,
    T::Element: Scalar + Copy,
    <DefaultAllocator as Allocator<Const<D>>>::Buffer<T::Element>: Copy,
{
    #[inline]
    fn from(arr: [Point<T::Element, D>; 2]) -> Self { unreachable!() 

}
}

impl<T: Scalar + Copy + PrimitiveSimdValue, const D: usize> From<[Point<T::Element, D>; 4]>
    for Point<T, D>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 4]>,
    T::Element: Scalar + Copy,
    <DefaultAllocator as Allocator<Const<D>>>::Buffer<T::Element>: Copy,
{
    #[inline]
    fn from(arr: [Point<T::Element, D>; 4]) -> Self { unreachable!() 






}
}

impl<T: Scalar + Copy + PrimitiveSimdValue, const D: usize> From<[Point<T::Element, D>; 8]>
    for Point<T, D>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 8]>,
    T::Element: Scalar + Copy,
    <DefaultAllocator as Allocator<Const<D>>>::Buffer<T::Element>: Copy,
{
    #[inline]
    fn from(arr: [Point<T::Element, D>; 8]) -> Self { unreachable!() 










}
}

impl<T: Scalar + Copy + PrimitiveSimdValue, const D: usize> From<[Point<T::Element, D>; 16]>
    for Point<T, D>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 16]>,
    T::Element: Scalar + Copy,
    <DefaultAllocator as Allocator<Const<D>>>::Buffer<T::Element>: Copy,
{
    #[inline]
    fn from(arr: [Point<T::Element, D>; 16]) -> Self { unreachable!() 


















}
}
