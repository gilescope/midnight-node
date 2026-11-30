/*
This module generates code to try efficiently convert some arbitrary `T: 'static` into
a `Internal`.
*/

#[cfg(feature = "alloc")]
use crate::std::string::String;

use crate::ValueBag;

// NOTE: The casts for unsized values (str) are dubious here. To really do this properly
// we need https://github.com/rust-lang/rust/issues/81513
// NOTE: With some kind of const `Any::is<T>` we could do all this at compile-time
// Older versions of `value-bag` did this, but the infrastructure just wasn't worth
// the tiny performance improvement
use crate::std::any::TypeId;

enum Void {}

#[repr(transparent)]
struct VoidRef<'a>(*const &'a Void);

macro_rules! check_type_ids {
    (&$l:lifetime $v:ident => $(
        $(#[cfg($($cfg:tt)*)])*
            $ty:ty,
        )*
    ) => {
        $(
            $(#[cfg($($cfg)*)])*
            if TypeId::of::<T>() == TypeId::of::<$ty>() {
                // SAFETY: We verify the value is $ty before casting
                let v = unsafe { *($v.0 as *const & $l $ty) };

                return Some(ValueBag::from(v));
            }
        )*
        $(
            $(#[cfg($($cfg)*)])*
            if TypeId::of::<T>() == TypeId::of::<Option<$ty>>() {
                // SAFETY: We verify the value is Option<$ty> before casting
                let v = unsafe { *($v.0 as *const & $l Option<$ty>) };

                if let Some(v) = v {
                    return Some(ValueBag::from(v));
                } else {
                    return Some(ValueBag::empty());
                }
            }
        )*
    };
}

pub(in crate::internal) fn from_any<'v, T: ?Sized + 'static>(value: &'v T) -> Option<ValueBag<'v>> { unreachable!() 





































}

#[cfg(feature = "owned")]
pub(in crate::internal) fn from_owned_any<'a, T: ?Sized + 'static>(
    value: &'a T,
) -> Option<ValueBag<'static>> { unreachable!() 



























}
