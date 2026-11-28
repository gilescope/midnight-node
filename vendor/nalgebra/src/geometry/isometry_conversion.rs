use simba::scalar::{RealField, SubsetOf, SupersetOf};
use simba::simd::{PrimitiveSimdValue, SimdRealField, SimdValue};

use crate::base::allocator::Allocator;
use crate::base::dimension::{DimMin, DimNameAdd, DimNameSum, U1};
use crate::base::{Const, DefaultAllocator, OMatrix, Scalar};

use crate::geometry::{
    AbstractRotation, Isometry, Isometry3, Similarity, SuperTCategoryOf, TAffine, Transform,
    Translation, UnitDualQuaternion, UnitQuaternion,
};
use crate::{ArrayStorage, Point, SVector};

/*
 * This file provides the following conversions:
 * =============================================
 *
 * Isometry -> Isometry
 * Isometry3 -> UnitDualQuaternion
 * Isometry -> Similarity
 * Isometry -> Transform
 * Isometry -> Matrix (homogeneous)
 */

impl<T1, T2, R1, R2, const D: usize> SubsetOf<Isometry<T2, R2, D>> for Isometry<T1, R1, D>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    R1: AbstractRotation<T1, D> + SubsetOf<R2>,
    R2: AbstractRotation<T2, D>,
{
    #[inline]
    fn to_superset(&self) -> Isometry<T2, R2, D> { unreachable!() 

}

    #[inline]
    fn is_in_subset(iso: &Isometry<T2, R2, D>) -> bool { unreachable!() 


}

    #[inline]
    fn from_superset_unchecked(iso: &Isometry<T2, R2, D>) -> Self { unreachable!() 




}
}

impl<T1, T2> SubsetOf<UnitDualQuaternion<T2>> for Isometry3<T1>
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

impl<T1, T2, R1, R2, const D: usize> SubsetOf<Similarity<T2, R2, D>> for Isometry<T1, R1, D>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    R1: AbstractRotation<T1, D> + SubsetOf<R2>,
    R2: AbstractRotation<T2, D>,
{
    #[inline]
    fn to_superset(&self) -> Similarity<T2, R2, D> { unreachable!() 

}

    #[inline]
    fn is_in_subset(sim: &Similarity<T2, R2, D>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(sim: &Similarity<T2, R2, D>) -> Self { unreachable!() 

}
}

impl<T1, T2, R, C, const D: usize> SubsetOf<Transform<T2, C, D>> for Isometry<T1, R, D>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    C: SuperTCategoryOf<TAffine>,
    R: AbstractRotation<T1, D>
        + SubsetOf<OMatrix<T1, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>>
        + SubsetOf<OMatrix<T2, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>>,
    Const<D>: DimNameAdd<U1> + DimMin<Const<D>, Output = Const<D>>, // needed by .is_special_orthogonal()
    DefaultAllocator: Allocator<DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>,
    // + Allocator<T1, D>
    // + Allocator<D>
    // + Allocator<D, D>
    // + Allocator<D>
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

impl<T1, T2, R, const D: usize>
    SubsetOf<OMatrix<T2, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>> for Isometry<T1, R, D>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    R: AbstractRotation<T1, D>
        + SubsetOf<OMatrix<T1, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>>
        + SubsetOf<OMatrix<T2, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>>,
    Const<D>: DimNameAdd<U1> + DimMin<Const<D>, Output = Const<D>>, // needed by .is_special_orthogonal()
    DefaultAllocator: Allocator<Const<D>, Const<1>, Buffer<T1> = ArrayStorage<T1, D, 1>>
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

impl<T: SimdRealField, R: AbstractRotation<T, D>, const D: usize> From<Translation<T, D>>
    for Isometry<T, R, D>
{
    #[inline]
    fn from(tra: Translation<T, D>) -> Self { unreachable!() 

}
}

impl<T: SimdRealField, R, const D: usize> From<Isometry<T, R, D>>
    for OMatrix<T, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>
where
    Const<D>: DimNameAdd<U1>,
    R: SubsetOf<OMatrix<T, DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>>,
    DefaultAllocator: Allocator<DimNameSum<Const<D>, U1>, DimNameSum<Const<D>, U1>>, // + Allocator<D>,
{
    #[inline]
    fn from(iso: Isometry<T, R, D>) -> Self { unreachable!() 

}
}

impl<T: SimdRealField, R, const D: usize> From<[T; D]> for Isometry<T, R, D>
where
    R: AbstractRotation<T, D>,
{
    #[inline]
    fn from(coords: [T; D]) -> Self { unreachable!() 

}
}

impl<T: SimdRealField, R, const D: usize> From<SVector<T, D>> for Isometry<T, R, D>
where
    R: AbstractRotation<T, D>,
{
    #[inline]
    fn from(coords: SVector<T, D>) -> Self { unreachable!() 

}
}
impl<T: SimdRealField, R, const D: usize> From<Point<T, D>> for Isometry<T, R, D>
where
    R: AbstractRotation<T, D>,
{
    #[inline]
    fn from(coords: Point<T, D>) -> Self { unreachable!() 

}
}

impl<T: Scalar + PrimitiveSimdValue, R, const D: usize>
    From<[Isometry<T::Element, R::Element, D>; 2]> for Isometry<T, R, D>
where
    T: From<[<T as SimdValue>::Element; 2]>,
    R: SimdValue + AbstractRotation<T, D> + From<[<R as SimdValue>::Element; 2]>,
    R::Element: AbstractRotation<T::Element, D>,
    T::Element: Scalar + Copy,
    R::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [Isometry<T::Element, R::Element, D>; 2]) -> Self { unreachable!() 




}
}

impl<T: Scalar + PrimitiveSimdValue, R, const D: usize>
    From<[Isometry<T::Element, R::Element, D>; 4]> for Isometry<T, R, D>
where
    T: From<[<T as SimdValue>::Element; 4]>,
    R: SimdValue + AbstractRotation<T, D> + From<[<R as SimdValue>::Element; 4]>,
    R::Element: AbstractRotation<T::Element, D>,
    T::Element: Scalar + Copy,
    R::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [Isometry<T::Element, R::Element, D>; 4]) -> Self { unreachable!() 














}
}

impl<T: Scalar + PrimitiveSimdValue, R, const D: usize>
    From<[Isometry<T::Element, R::Element, D>; 8]> for Isometry<T, R, D>
where
    T: From<[<T as SimdValue>::Element; 8]>,
    R: SimdValue + AbstractRotation<T, D> + From<[<R as SimdValue>::Element; 8]>,
    R::Element: AbstractRotation<T::Element, D>,
    T::Element: Scalar + Copy,
    R::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [Isometry<T::Element, R::Element, D>; 8]) -> Self { unreachable!() 






















}
}

impl<T: Scalar + PrimitiveSimdValue, R, const D: usize>
    From<[Isometry<T::Element, R::Element, D>; 16]> for Isometry<T, R, D>
where
    T: From<[<T as SimdValue>::Element; 16]>,
    R: SimdValue + AbstractRotation<T, D> + From<[<R as SimdValue>::Element; 16]>,
    R::Element: AbstractRotation<T::Element, D>,
    T::Element: Scalar + Copy,
    R::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [Isometry<T::Element, R::Element, D>; 16]) -> Self { unreachable!() 






































}
}
