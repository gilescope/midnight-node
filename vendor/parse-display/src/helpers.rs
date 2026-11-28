use ::core::{
    fmt::{self, Display, Formatter},
    ops::Fn,
};

#[cfg(feature = "std")]
pub use super::helpers_std::*;

use crate::{DisplayFormat, FromStrFormat};

pub struct Formatted<'a, T: ?Sized, F: DisplayFormat<T>> {
    pub value: &'a T,
    pub format: F,
}
impl<T: ?Sized, F: DisplayFormat<T>> fmt::Display for Formatted<'_, T, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

pub fn parse_with<T, F>(fmt: F, s: &str) -> Result<T, F::Err>
where
    F: FromStrFormat<T>,
{ unreachable!() 

}

struct FmtPointer<'a, T: ?Sized + fmt::Pointer>(&'a T);

impl<T: ?Sized + fmt::Pointer> fmt::Pointer for FmtPointer<'_, T> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

}
}

pub fn fmt_pointer<T: ?Sized + fmt::Pointer>(value: &T) -> impl fmt::Pointer + '_ {
    FmtPointer(value)
}

pub struct OptionFormatHelper<'a, T, F> {
    pub value: &'a Option<T>,
    pub f: F,
    pub none_value: &'a str,
}
impl<'a, T, F> Display for OptionFormatHelper<'a, T, F>
where
    F: Fn(&'a T, &mut Formatter) -> fmt::Result,
{
    fn fmt(&self, f: &mut Formatter) -> fmt::Result { unreachable!() 





}
}

#[deprecated(
    note = "`#[from_str(default_fields)]` will be removed in a future version. Use `#[from_str(default)]` instead."
)]
pub fn from_str_default_fields() {}
