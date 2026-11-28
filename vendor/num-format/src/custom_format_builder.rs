use crate::custom_format::CustomFormat;
use crate::error::Error;
use crate::format::Format;
use crate::grouping::Grouping;
use crate::locale::Locale;
use crate::strings::{DecString, InfString, MinString, NanString, PlusString, SepString};

/// Type for building [`CustomFormat`]s.
///
/// [`CustomFormat`]: struct.CustomFormat.html
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
#[cfg_attr(feature = "with-serde", derive(Serialize, Deserialize))]
pub struct CustomFormatBuilder {
    dec: Result<DecString, Error>,
    grp: Grouping,
    inf: Result<InfString, Error>,
    min: Result<MinString, Error>,
    nan: Result<NanString, Error>,
    plus: Result<PlusString, Error>,
    sep: Result<SepString, Error>,
}

impl CustomFormatBuilder {
    pub(crate) fn new() -> Self { unreachable!() 









}

    /// Construct a [`CustomFormat`].
    ///
    /// # Errors
    ///
    /// Return an error if:
    /// - The "decimal" is longer than 8 bytes
    /// - The "infinity sign" is longer than 128 bytes
    /// - The "minus sign" is longer than 8 bytes
    /// - The "nan symbol" is longer than 64 bytes
    /// - The "plus sign" is longer than 8 bytes
    /// - The "separator" is longer than 8 bytes
    ///
    /// [`CustomFormat`]: struct.CustomFormat.html
    pub fn build(self) -> Result<CustomFormat, Error> { unreachable!() 









}

    /// Sets the character used to represent decimal points.
    pub fn decimal<S>(mut self, s: S) -> Self
    where
        S: AsRef<str>,
    { unreachable!() 


}

    /// Sets all fields based on the provided format.
    pub fn format<F>(mut self, value: &F) -> Self
    where
        F: Format,
    { unreachable!() 








}

    /// Sets the [`Grouping`] used to separate digits.
    ///
    /// [`Grouping`]: enum.Grouping.html
    pub fn grouping(mut self, value: Grouping) -> Self { unreachable!() 


}

    /// Sets the string representation of infinity.
    pub fn infinity<S>(mut self, s: S) -> Self
    where
        S: AsRef<str>,
    { unreachable!() 


}

    /// Sets the string representation of a minus sign.
    pub fn minus_sign<S>(mut self, s: S) -> Self
    where
        S: AsRef<str>,
    { unreachable!() 


}

    /// Sets the string representation of NaN.
    pub fn nan<S>(mut self, s: S) -> Self
    where
        S: AsRef<str>,
    { unreachable!() 


}

    /// Sets the string representation of a plus sign.
    pub fn plus_sign<S>(mut self, s: S) -> Self
    where
        S: AsRef<str>,
    { unreachable!() 


}

    /// Sets the string representation of a thousands separator.
    pub fn separator<S>(mut self, s: S) -> Self
    where
        S: AsRef<str>,
    { unreachable!() 


}
}

impl From<CustomFormat> for CustomFormatBuilder {
    fn from(format: CustomFormat) -> Self { unreachable!() 

}
}

impl From<Locale> for CustomFormatBuilder {
    fn from(locale: Locale) -> Self { unreachable!() 

}
}

#[cfg(all(feature = "with-system-locale", any(unix, windows)))]
mod standard {
    use super::*;
    use crate::system_locale::SystemLocale;

    impl From<SystemLocale> for CustomFormatBuilder {
        fn from(locale: SystemLocale) -> Self {
            CustomFormat::builder().format(&locale)
        }
    }
}
