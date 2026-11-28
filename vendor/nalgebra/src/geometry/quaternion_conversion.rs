use num::Zero;

use simba::scalar::{RealField, SubsetOf, SupersetOf};
use simba::simd::{PrimitiveSimdValue, SimdRealField, SimdValue};

use crate::base::{Matrix3, Matrix4, Scalar, Vector4};
use crate::geometry::{
    AbstractRotation, Isometry, Quaternion, Rotation, Rotation3, Similarity, SuperTCategoryOf,
    TAffine, Transform, Translation, UnitDualQuaternion, UnitQuaternion,
};

/*
 * This file provides the following conversions:
 * =============================================
 *
 * Quaternion     -> Quaternion
 * UnitQuaternion -> UnitQuaternion
 * UnitQuaternion -> Rotation<3>
 * UnitQuaternion -> Isometry<3>
 * UnitQuaternion -> UnitDualQuaternion
 * UnitQuaternion -> Similarity<3>
 * UnitQuaternion -> Transform<3>
 * UnitQuaternion -> Matrix<U4> (homogeneous)
 *
 * NOTE:
 * UnitQuaternion -> Quaternion is already provided by: Unit<T> -> T
 */

impl<T1, T2> SubsetOf<Quaternion<T2>> for Quaternion<T1>
where
    T1: Scalar,
    T2: Scalar + SupersetOf<T1>,
{
    #[inline]
    fn to_superset(&self) -> Quaternion<T2> { unreachable!() 

}

    #[inline]
    fn is_in_subset(q: &Quaternion<T2>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(q: &Quaternion<T2>) -> Self { unreachable!() 



}
}

impl<T1, T2> SubsetOf<UnitQuaternion<T2>> for UnitQuaternion<T1>
where
    T1: Scalar,
    T2: Scalar + SupersetOf<T1>,
{
    #[inline]
    fn to_superset(&self) -> UnitQuaternion<T2> { unreachable!() 

}

    #[inline]
    fn is_in_subset(uq: &UnitQuaternion<T2>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(uq: &UnitQuaternion<T2>) -> Self { unreachable!() 

}
}

impl<T1, T2> SubsetOf<Rotation<T2, 3>> for UnitQuaternion<T1>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
{
    #[inline]
    fn to_superset(&self) -> Rotation3<T2> { unreachable!() 


}

    #[inline]
    fn is_in_subset(rot: &Rotation3<T2>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(rot: &Rotation3<T2>) -> Self { unreachable!() 


}
}

impl<T1, T2, R> SubsetOf<Isometry<T2, R, 3>> for UnitQuaternion<T1>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    R: AbstractRotation<T2, 3> + SupersetOf<Self>,
{
    #[inline]
    fn to_superset(&self) -> Isometry<T2, R, 3> { unreachable!() 

}

    #[inline]
    fn is_in_subset(iso: &Isometry<T2, R, 3>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(iso: &Isometry<T2, R, 3>) -> Self { unreachable!() 

}
}

impl<T1, T2> SubsetOf<UnitDualQuaternion<T2>> for UnitQuaternion<T1>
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

impl<T1, T2, R> SubsetOf<Similarity<T2, R, 3>> for UnitQuaternion<T1>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    R: AbstractRotation<T2, 3> + SupersetOf<Self>,
{
    #[inline]
    fn to_superset(&self) -> Similarity<T2, R, 3> { unreachable!() 

}

    #[inline]
    fn is_in_subset(sim: &Similarity<T2, R, 3>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(sim: &Similarity<T2, R, 3>) -> Self { unreachable!() 

}
}

impl<T1, T2, C> SubsetOf<Transform<T2, C, 3>> for UnitQuaternion<T1>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
    C: SuperTCategoryOf<TAffine>,
{
    #[inline]
    fn to_superset(&self) -> Transform<T2, C, 3> { unreachable!() 

}

    #[inline]
    fn is_in_subset(t: &Transform<T2, C, 3>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(t: &Transform<T2, C, 3>) -> Self { unreachable!() 

}
}

impl<T1: RealField, T2: RealField + SupersetOf<T1>> SubsetOf<Matrix4<T2>> for UnitQuaternion<T1> {
    #[inline]
    fn to_superset(&self) -> Matrix4<T2> { unreachable!() 

}

    #[inline]
    fn is_in_subset(m: &Matrix4<T2>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(m: &Matrix4<T2>) -> Self { unreachable!() 


}
}

impl<T: SimdRealField> From<UnitQuaternion<T>> for Matrix4<T>
where
    T::Element: SimdRealField,
{
    #[inline]
    fn from(q: UnitQuaternion<T>) -> Self { unreachable!() 

}
}

impl<T: SimdRealField> From<UnitQuaternion<T>> for Rotation3<T>
where
    T::Element: SimdRealField,
{
    #[inline]
    fn from(q: UnitQuaternion<T>) -> Self { unreachable!() 

}
}

impl<T: SimdRealField> From<Rotation3<T>> for UnitQuaternion<T>
where
    T::Element: SimdRealField,
{
    #[inline]
    fn from(q: Rotation3<T>) -> Self { unreachable!() 

}
}

impl<T: SimdRealField> From<UnitQuaternion<T>> for Matrix3<T>
where
    T::Element: SimdRealField,
{
    #[inline]
    fn from(q: UnitQuaternion<T>) -> Self { unreachable!() 

}
}

impl<T: Scalar> From<Vector4<T>> for Quaternion<T> {
    #[inline]
    fn from(coords: Vector4<T>) -> Self { unreachable!() 

}
}

impl<T: Scalar> From<[T; 4]> for Quaternion<T> {
    #[inline]
    fn from(coords: [T; 4]) -> Self { unreachable!() 



}
}

impl<T: Scalar + PrimitiveSimdValue> From<[Quaternion<T::Element>; 2]> for Quaternion<T>
where
    T: From<[<T as SimdValue>::Element; 2]>,
    T::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [Quaternion<T::Element>; 2]) -> Self { unreachable!() 

}
}

impl<T: Scalar + PrimitiveSimdValue> From<[Quaternion<T::Element>; 4]> for Quaternion<T>
where
    T: From<[<T as SimdValue>::Element; 4]>,
    T::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [Quaternion<T::Element>; 4]) -> Self { unreachable!() 






}
}

impl<T: Scalar + PrimitiveSimdValue> From<[Quaternion<T::Element>; 8]> for Quaternion<T>
where
    T: From<[<T as SimdValue>::Element; 8]>,
    T::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [Quaternion<T::Element>; 8]) -> Self { unreachable!() 










}
}

impl<T: Scalar + PrimitiveSimdValue> From<[Quaternion<T::Element>; 16]> for Quaternion<T>
where
    T: From<[<T as SimdValue>::Element; 16]>,
    T::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [Quaternion<T::Element>; 16]) -> Self { unreachable!() 


















}
}

impl<T: Scalar + Copy + PrimitiveSimdValue> From<[UnitQuaternion<T::Element>; 2]>
    for UnitQuaternion<T>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 2]>,
    T::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [UnitQuaternion<T::Element>; 2]) -> Self { unreachable!() 

}
}

impl<T: Scalar + Copy + PrimitiveSimdValue> From<[UnitQuaternion<T::Element>; 4]>
    for UnitQuaternion<T>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 4]>,
    T::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [UnitQuaternion<T::Element>; 4]) -> Self { unreachable!() 






}
}

impl<T: Scalar + Copy + PrimitiveSimdValue> From<[UnitQuaternion<T::Element>; 8]>
    for UnitQuaternion<T>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 8]>,
    T::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [UnitQuaternion<T::Element>; 8]) -> Self { unreachable!() 










}
}

impl<T: Scalar + Copy + PrimitiveSimdValue> From<[UnitQuaternion<T::Element>; 16]>
    for UnitQuaternion<T>
where
    T: From<[<T as simba::simd::SimdValue>::Element; 16]>,
    T::Element: Scalar + Copy,
{
    #[inline]
    fn from(arr: [UnitQuaternion<T::Element>; 16]) -> Self { unreachable!() 


















}
}
