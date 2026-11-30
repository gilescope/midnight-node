//! Coerce a `Value` into some concrete types.
//!
//! These operations are cheap when the captured value is a simple primitive,
//! but may end up executing arbitrary caller code if the value is complex.
//! They will also attempt to downcast erased types into a primitive where possible.

use crate::std::fmt;

#[cfg(feature = "alloc")]
use crate::std::{borrow::ToOwned, string::String};

use super::{Internal, InternalVisitor};
use crate::{Error, ValueBag};

mod primitive;

impl ValueBag<'static> {
    /// Try capture an owned raw value.
    ///
    /// This method will return `Some` if the value is a simple primitive
    /// that can be captured without losing its structure. In other cases
    /// this method will return `None`.
    #[cfg(feature = "owned")]
    pub fn try_capture_owned<T>(value: &'_ T) -> Option<Self>
    where
        T: ?Sized + 'static,
    { unreachable!() 

}
}

impl<'v> ValueBag<'v> {
    /// Try capture a raw value.
    ///
    /// This method will return `Some` if the value is a simple primitive
    /// that can be captured without losing its structure. In other cases
    /// this method will return `None`.
    pub fn try_capture<T>(value: &'v T) -> Option<Self>
    where
        T: ?Sized + 'static,
    { unreachable!() 

}

    /// Try get a `u64` from this value.
    ///
    /// This method is cheap for primitive types, but may call arbitrary
    /// serialization implementations for complex ones.
    pub fn to_u64(&self) -> Option<u64> { unreachable!() 

}

    /// Try get a `i64` from this value.
    ///
    /// This method is cheap for primitive types, but may call arbitrary
    /// serialization implementations for complex ones.
    pub fn to_i64(&self) -> Option<i64> { unreachable!() 

}

    /// Try get a `u128` from this value.
    ///
    /// This method is cheap for primitive types, but may call arbitrary
    /// serialization implementations for complex ones.
    pub fn to_u128(&self) -> Option<u128> { unreachable!() 

}

    /// Try get a `i128` from this value.
    ///
    /// This method is cheap for primitive types, but may call arbitrary
    /// serialization implementations for complex ones.
    pub fn to_i128(&self) -> Option<i128> { unreachable!() 

}

    /// Try get a `f64` from this value.
    ///
    /// This method is cheap for primitive types, but may call arbitrary
    /// serialization implementations for complex ones.
    ///
    /// This method is based on standard `TryInto` conversions, and will
    /// only return `Some` if there's a guaranteed lossless conversion between
    /// the source and destination types. For a more lenient alternative, see
    /// [`ValueBag::as_f64`].
    pub fn to_f64(&self) -> Option<f64> { unreachable!() 

}

    /// Get a `f64` from this value.
    ///
    /// This method is cheap for primitive types, but may call arbitrary
    /// serialization implementations for complex ones.
    ///
    /// This method is like [`ValueBag::to_f64`] except will always return
    /// a `f64`, regardless of the actual type of underlying value. For
    /// numeric types, it will use a regular `as` conversion, which may be lossy.
    /// For non-numeric types it will return `NaN`.
    pub fn as_f64(&self) -> f64 { unreachable!() 

}

    /// Try get a `bool` from this value.
    ///
    /// This method is cheap for primitive types, but may call arbitrary
    /// serialization implementations for complex ones.
    pub fn to_bool(&self) -> Option<bool> { unreachable!() 

}

    /// Try get a `char` from this value.
    ///
    /// This method is cheap for primitive types, but may call arbitrary
    /// serialization implementations for complex ones.
    pub fn to_char(&self) -> Option<char> { unreachable!() 

}

    /// Try get a `str` from this value.
    ///
    /// This method is cheap for primitive types. It won't allocate an owned
    /// `String` if the value is a complex type.
    pub fn to_borrowed_str(&self) -> Option<&'v str> { unreachable!() 

}

    /// Check whether this value is empty.
    pub fn is_empty(&self) -> bool { unreachable!() 

}

    /// Check whether this value can be downcast to `T`.
    pub fn is<T: 'static>(&self) -> bool { unreachable!() 

}

    /// Try downcast this value to `T`.
    pub fn downcast_ref<T: 'static>(&self) -> Option<&T> { unreachable!() 






































}
}

impl<'v> Internal<'v> {
    /// Cast the inner value to another type.
    #[inline]
    fn cast(&self) -> Cast<'v> { unreachable!() 



























































































































































}
}

pub(in crate::internal) enum Cast<'v> {
    Signed(i64),
    Unsigned(u64),
    BigSigned(i128),
    BigUnsigned(u128),
    Float(f64),
    Bool(bool),
    Char(char),
    Str(&'v str),
    None,
    #[cfg(feature = "alloc")]
    String(String),
}

impl<'v> Cast<'v> {
    #[inline]
    fn into_borrowed_str(self) -> Option<&'v str> { unreachable!() 





}

    #[inline]
    fn into_u64(self) -> Option<u64> { unreachable!() 







}

    #[inline]
    fn into_i64(self) -> Option<i64> { unreachable!() 







}

    #[inline]
    fn into_u128(self) -> Option<u128> { unreachable!() 







}

    #[inline]
    fn into_i128(self) -> Option<i128> { unreachable!() 







}

    #[inline]
    fn into_f64(self) -> Option<f64> { unreachable!() 
















}

    #[inline]
    fn as_f64(self) -> f64 { unreachable!() 








}

    #[inline]
    fn into_char(self) -> Option<char> { unreachable!() 





}

    #[inline]
    fn into_bool(self) -> Option<bool> { unreachable!() 





}
}

#[cfg(feature = "alloc")]
mod alloc_support {
    use super::*;

    use crate::std::borrow::Cow;

    impl<'v> ValueBag<'v> {
        /// Try get a `str` from this value.
        ///
        /// This method is cheap for primitive types, but may call arbitrary
        /// serialization implementations for complex ones. If the serialization
        /// implementation produces a short lived string it will be allocated.
        #[inline]
        pub fn to_str(&self) -> Option<Cow<'v, str>> { unreachable!() 

}
    }

    impl<'v> Cast<'v> {
        #[inline]
        pub(in crate::internal) fn into_str(self) -> Option<Cow<'v, str>> { unreachable!() 





}
    }

    #[cfg(test)]
    mod tests {
        #[cfg(target_arch = "wasm32")]
        use wasm_bindgen_test::*;

        use crate::{std::borrow::ToOwned, test::IntoValueBag, ValueBag};

        #[test]
        #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
        fn primitive_cast() {
            let short_lived = "a string".to_owned();
            assert_eq!(
                "a string",
                (&*short_lived)
                    .into_value_bag()
                    .to_borrowed_str()
                    .expect("invalid value")
            );
            assert_eq!(
                "a string",
                &*"a string".into_value_bag().to_str().expect("invalid value")
            );
            assert_eq!(
                "a string",
                (&*short_lived)
                    .into_value_bag()
                    .to_borrowed_str()
                    .expect("invalid value")
            );
            assert_eq!(
                "a string",
                ValueBag::try_capture(&short_lived)
                    .expect("invalid value")
                    .to_borrowed_str()
                    .expect("invalid value")
            );
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::*;

    use super::*;

    use crate::test::IntoValueBag;

    #[test]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn is_empty() {
        assert!(ValueBag::from(None::<i32>).is_empty(),);

        assert!(ValueBag::try_capture(&None::<i32>).unwrap().is_empty(),);
    }

    #[test]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn primitive_capture_str() {
        let s: &str = "short lived";
        assert_eq!(
            "short lived",
            ValueBag::try_capture(s)
                .unwrap()
                .to_borrowed_str()
                .expect("invalid value")
        );
    }

    #[test]
    #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]
    fn primitive_cast() {
        assert_eq!(
            "a string",
            "a string"
                .into_value_bag()
                .by_ref()
                .to_borrowed_str()
                .expect("invalid value")
        );

        assert_eq!(
            1u64,
            1u8.into_value_bag()
                .by_ref()
                .to_u64()
                .expect("invalid value")
        );
        assert_eq!(
            1u64,
            1u16.into_value_bag()
                .by_ref()
                .to_u64()
                .expect("invalid value")
        );
        assert_eq!(
            1u64,
            1u32.into_value_bag()
                .by_ref()
                .to_u64()
                .expect("invalid value")
        );
        assert_eq!(
            1u64,
            1u64.into_value_bag()
                .by_ref()
                .to_u64()
                .expect("invalid value")
        );
        assert_eq!(
            1u64,
            1usize
                .into_value_bag()
                .by_ref()
                .to_u64()
                .expect("invalid value")
        );
        assert_eq!(
            1u128,
            1u128
                .into_value_bag()
                .by_ref()
                .to_u128()
                .expect("invalid value")
        );

        assert_eq!(
            -1i64,
            -(1i8
                .into_value_bag()
                .by_ref()
                .to_i64()
                .expect("invalid value"))
        );
        assert_eq!(
            -1i64,
            -(1i8
                .into_value_bag()
                .by_ref()
                .to_i64()
                .expect("invalid value"))
        );
        assert_eq!(
            -1i64,
            -(1i8
                .into_value_bag()
                .by_ref()
                .to_i64()
                .expect("invalid value"))
        );
        assert_eq!(
            -1i64,
            -(1i64
                .into_value_bag()
                .by_ref()
                .to_i64()
                .expect("invalid value"))
        );
        assert_eq!(
            -1i64,
            -(1isize
                .into_value_bag()
                .by_ref()
                .to_i64()
                .expect("invalid value"))
        );
        assert_eq!(
            -1i128,
            -(1i128
                .into_value_bag()
                .by_ref()
                .to_i128()
                .expect("invalid value"))
        );

        assert!(1f64.into_value_bag().by_ref().to_f64().is_some());
        assert!(1u64.into_value_bag().by_ref().to_f64().is_some());
        assert!((-1i64).into_value_bag().by_ref().to_f64().is_some());
        assert!(1u128.into_value_bag().by_ref().to_f64().is_some());
        assert!((-1i128).into_value_bag().by_ref().to_f64().is_some());

        assert!(u64::MAX.into_value_bag().by_ref().to_u128().is_some());
        assert!(i64::MIN.into_value_bag().by_ref().to_i128().is_some());
        assert!(i64::MAX.into_value_bag().by_ref().to_u64().is_some());

        assert!((-1i64).into_value_bag().by_ref().to_u64().is_none());
        assert!(u64::MAX.into_value_bag().by_ref().to_i64().is_none());
        assert!(u64::MAX.into_value_bag().by_ref().to_f64().is_none());

        assert!(i128::MAX.into_value_bag().by_ref().to_i64().is_none());
        assert!(u128::MAX.into_value_bag().by_ref().to_u64().is_none());

        assert!(1f64.into_value_bag().by_ref().to_u64().is_none());

        assert_eq!(
            'a',
            'a'.into_value_bag()
                .by_ref()
                .to_char()
                .expect("invalid value")
        );
        assert!(true
            .into_value_bag()
            .by_ref()
            .to_bool()
            .expect("invalid value"));
    }

    #[test]
    fn as_cast() {
        assert_eq!(1.0, 1f64.into_value_bag().as_f64());
        assert_eq!(1.0, 1u64.into_value_bag().as_f64());
        assert_eq!(-1.0, -(1i64.into_value_bag().as_f64()));
        assert!(true.into_value_bag().as_f64().is_nan());
    }
}
