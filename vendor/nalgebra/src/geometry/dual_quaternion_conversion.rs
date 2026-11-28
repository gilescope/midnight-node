use simba::scalar::{RealField, SubsetOf, SupersetOf};
use simba::simd::SimdRealField;

use crate::base::{Matrix4, Vector4};
use crate::geometry::{
    DualQuaternion, Isometry3, Similarity3, SuperTCategoryOf, TAffine, Transform, Translation3,
    UnitDualQuaternion, UnitQuaternion,
};

/*
 * This file provides the following conversions:
 * =============================================
 *
 * DualQuaternion     -> DualQuaternion
 * UnitDualQuaternion -> UnitDualQuaternion
 * UnitDualQuaternion -> Isometry<3>
 * UnitDualQuaternion -> Similarity<3>
 * UnitDualQuaternion -> Transform<3>
 * UnitDualQuaternion -> Matrix<U4> (homogeneous)
 *
 * NOTE:
 * UnitDualQuaternion -> DualQuaternion is already provided by: Unit<T> -> T
 */

impl<T1, T2> SubsetOf<DualQuaternion<T2>> for DualQuaternion<T1>
where
    T1: SimdRealField,
    T2: SimdRealField + SupersetOf<T1>,
{
    #[inline]
    fn to_superset(&self) -> DualQuaternion<T2> { unreachable!() 

}

    #[inline]
    fn is_in_subset(dq: &DualQuaternion<T2>) -> bool { unreachable!() 


}

    #[inline]
    fn from_superset_unchecked(dq: &DualQuaternion<T2>) -> Self { unreachable!() 




}
}

impl<T1, T2> SubsetOf<UnitDualQuaternion<T2>> for UnitDualQuaternion<T1>
where
    T1: SimdRealField,
    T2: SimdRealField + SupersetOf<T1>,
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

impl<T1, T2> SubsetOf<Isometry3<T2>> for UnitDualQuaternion<T1>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
{
    #[inline]
    fn to_superset(&self) -> Isometry3<T2> { unreachable!() 



}

    #[inline]
    fn is_in_subset(iso: &Isometry3<T2>) -> bool { unreachable!() 


}

    #[inline]
    fn from_superset_unchecked(iso: &Isometry3<T2>) -> Self { unreachable!() 


}
}

impl<T1, T2> SubsetOf<Similarity3<T2>> for UnitDualQuaternion<T1>
where
    T1: RealField,
    T2: RealField + SupersetOf<T1>,
{
    #[inline]
    fn to_superset(&self) -> Similarity3<T2> { unreachable!() 

}

    #[inline]
    fn is_in_subset(sim: &Similarity3<T2>) -> bool { unreachable!() 

}

    #[inline]
    fn from_superset_unchecked(sim: &Similarity3<T2>) -> Self { unreachable!() 

}
}

impl<T1, T2, C> SubsetOf<Transform<T2, C, 3>> for UnitDualQuaternion<T1>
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

impl<T1: RealField, T2: RealField + SupersetOf<T1>> SubsetOf<Matrix4<T2>>
    for UnitDualQuaternion<T1>
{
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

impl<T: SimdRealField + RealField> From<UnitDualQuaternion<T>> for Matrix4<T>
where
    T::Element: SimdRealField,
{
    #[inline]
    fn from(dq: UnitDualQuaternion<T>) -> Self { unreachable!() 

}
}

impl<T: SimdRealField> From<UnitDualQuaternion<T>> for Isometry3<T>
where
    T::Element: SimdRealField,
{
    #[inline]
    fn from(dq: UnitDualQuaternion<T>) -> Self { unreachable!() 

}
}

impl<T: SimdRealField> From<Isometry3<T>> for UnitDualQuaternion<T>
where
    T::Element: SimdRealField,
{
    #[inline]
    fn from(iso: Isometry3<T>) -> Self { unreachable!() 

}
}
