use num::{One, Zero};

use simba::scalar::{RealField, SubsetOf, SupersetOf};
use simba::simd::PrimitiveSimdValue;

use crate::base::allocator::Allocator;
use crate::base::dimension::{DimNameAdd, DimNameSum, U1};
use crate::base::{Const, DefaultAllocator, DimName, OMatrix, OVector, SVector, Scalar};

use crate::geometry::{
    AbstractRotation, Isometry, Similarity, SuperTCategoryOf, TAffine, Transform, Translation,
    Translation3, UnitDualQuaternion, UnitQuaternion,
};
use crate::{ArrayStorage, Point};

/*
 * This file provides the following conversions:
 * =============================================
 *
 * Translation -> Translation
 * Translation -> Isometry
 * Translation3 -> UnitDualQuaternion
 * Translation -> Similarity
 * Translation -> Transform
 * Translation -> Matrix (homogeneous)
 */

impl<T1, T2, const D: usize> SubsetOf<Translation<T2, D>> for Translation<T1, D>
where
    T1: Scalar,
    T2: Scalar + SupersetOf<T1>,
{
    #[inline]
    fn to_superset(&self) -> Translation<T2, D> { unreachable!() 

}

    #[inline]
    fn is_in_subset(rot: &Translation<T2, D>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(rot: &Translation<T2, D>) -> Self { unreachable!() 



}
}

impl<T1, T2, R, const D: usize> SubsetOf<Isometry<T2, R, D>> for Translation<T1, D>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    R: AbstractRotation<T2, D>,
{
    #[inline]
    fn to_superset(&self) -> Isometry<T2, R, D> { unreachable!() 

}

    #[inline]
    fn is_in_subset(iso: &Isometry<T2, R, D>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(iso: &Isometry<T2, R, D>) -> Self { unreachable!() 

}
}

impl<T1, T2> SubsetOf<UnitDualQuaternion<T2>> for Translation3<T1>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
{
    #[inline]
    fn to_superset(&self) -> UnitDualQuaternion<T2> { unreachable!() 


}

    #[inline]
    fn is_in_subset(dq: &UnitDualQuaternion<T2>) -> bool { unreachable!() 


}

    #[inline]
    fn from_superset_unchecked(dq: &UnitDualQuaternion<T2>) -> Self { unreachable!() 


}
}

impl<T1, T2, R, const D: usize> SubsetOf<Similarity<T2, R, D>> for Translation<T1, D>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    R: AbstractRotation<T2, D>,
{
    #[inline]
    fn to_superset(&self) -> Similarity<T2, R, D> { unreachable!() 

}

    #[inline]
    fn is_in_subset(sim: &Similarity<T2, R, D>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(sim: &Similarity<T2, R, D>) -> Self { unreachable!() 

}
}

impl<T1, T2, C, const D: usize> SubsetOf<Transform<T2, C, D>> for Translation<T1, D>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    C: SuperTCategoryOf<TAffine>,
    Const<D>: DimNameAdd<U1>,
    DefaultAllocator: Allocator<DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>,
{
    #[inline]
    fn to_superset(&self) -> Transform<T2, C, D> { unreachable!() 

}

    #[inline]
    fn is_in_subset(t: &Transform<T2, C, D>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(t: &Transform<T2, C, D>) -> Self { unreachable!() 

}
}

impl<T1, T2, const D: usize>
    SubsetOf<OMatrix<T2, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>> for Translation<T1, D>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    Const<D>: DimNameAdd<U1>,
    DefaultAllocator: Allocator<Const<D>, Buffer<T1> = ArrayStorage<T1, D, 1>>
        + Allocator<DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>,
{
    #[inline]
    fn to_superset(&self) -> OMatrix<T2, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>> { unreachable!() 

}

    #[inline]
    fn is_in_subset(m: &OMatrix<T2, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>) -> bool { unreachable!() 








}

    #[inline]
    fn from_superset_unchecked(
        m: &OMatrix<T2, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>,
    ) -> Self { unreachable!() 




}
}

impl<T: Scalar + Zero + One, const D: usize> From<Translation<T, D>>
    for OMatrix<T, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>
where
    Const<D>: DimNameAdd<U1>,
    DefaultAllocator:
        Allocator<DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>> + Allocator<Const<D>>,
{
    #[inline]
    fn from(t: Translation<T, D>) -> Self { unreachable!() 

}
}

impl<T: Scalar, const D: usize> From<OVector<T, Const<D>>> for Translation<T, D> {
    #[inline]
    fn from(vector: OVector<T, Const<D>>) -> Self { unreachable!() 

}
}

impl<T: Scalar, const D: usize> From<[T; D]> for Translation<T, D> {
    #[inline]
    fn from(coords: [T; D]) -> Self { unreachable!() 



}
}

impl<T: Scalar, const D: usize> From<Point<T, D>> for Translation<T, D> {
    #[inline]
    fn from(pt: Point<T, D>) -> Self { unreachable!() 

}
}

impl<T: Scalar, const D: usize> From<Translation<T, D>> for [T; D] {
    #[inline]
    fn from(t: Translation<T, D>) -> Self { unreachable!() 

}
}

impl<T: Scalar + PrimitiveSimdValue, const D: usize> From<[Translation<T::Element, D>; 2]>
    for Translation<T, D>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 2]>,
    T::Element: Scalar,
{
    #[inline]
    fn from(arr: [Translation<T::Element, D>; 2]) -> Self { unreachable!() 




}
}

impl<T: Scalar + PrimitiveSimdValue, const D: usize> From<[Translation<T::Element, D>; 4]>
    for Translation<T, D>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 4]>,
    T::Element: Scalar,
{
    #[inline]
    fn from(arr: [Translation<T::Element, D>; 4]) -> Self { unreachable!() 






}
}

impl<T: Scalar + PrimitiveSimdValue, const D: usize> From<[Translation<T::Element, D>; 8]>
    for Translation<T, D>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 8]>,
    T::Element: Scalar,
{
    #[inline]
    fn from(arr: [Translation<T::Element, D>; 8]) -> Self { unreachable!() 










}
}

impl<T: Scalar + PrimitiveSimdValue, const D: usize> From<[Translation<T::Element, D>; 16]>
    for Translation<T, D>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 16]>,
    T::Element: Scalar,
{
    #[inline]
    fn from(arr: [Translation<T::Element, D>; 16]) -> Self { unreachable!() 


















}
}
