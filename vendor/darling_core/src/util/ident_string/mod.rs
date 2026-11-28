use std::fmt;
use std::hash::{Hash, Hasher};

use proc_macro2::{Span, TokenStream};
use quote::ToTokens;
use syn::{Ident, Meta};

use crate::{FromMeta, Result};

#[cfg(feature = "serde")]
mod serde;

/// A wrapper for an `Ident` which also keeps the value as a string.
///
/// This struct can be used to perform string comparisons and operations.
///
/// With the optional `serde` feature, this will be serialized as a string and
/// supports being deserialized from a string.
#[derive(Clone, PartialOrd, Ord)]
pub struct IdentString {
    ident: Ident,
    string: String,
}

impl IdentString {
    /// Create a new `IdentString`.
    pub fn new(ident: Ident) -> Self { unreachable!() 




}

    /// Get the ident as a `proc_macro2::Ident`.
    pub fn as_ident(&self) -> &Ident { unreachable!() 

}

    /// Get the ident as a string.
    pub fn as_str(&self) -> &str { unreachable!() 

}

    /// Get the location of this `Ident` in source.
    pub fn span(&self) -> Span { unreachable!() 

}

    /// Apply some transform to the ident's string representation.
    ///
    /// # Panics
    /// This will panic if the transform produces an invalid ident.
    pub fn map<F, S>(self, map_fn: F) -> Self
    where
        F: FnOnce(String) -> S,
        S: AsRef<str>,
    { unreachable!() 



}
}

impl AsRef<Ident> for IdentString {
    fn as_ref(&self) -> &Ident { unreachable!() 

}
}

impl AsRef<str> for IdentString {
    fn as_ref(&self) -> &str { unreachable!() 

}
}

impl From<Ident> for IdentString {
    fn from(ident: Ident) -> Self { unreachable!() 

}
}

impl From<IdentString> for Ident {
    fn from(v: IdentString) -> Ident { unreachable!() 

}
}

impl From<IdentString> for String {
    fn from(v: IdentString) -> String { unreachable!() 

}
}

impl Eq for IdentString {}

impl PartialEq for IdentString {
    fn eq(&self, rhs: &Self) -> bool { unreachable!() 

}
}

impl PartialEq<String> for IdentString {
    fn eq(&self, rhs: &String) -> bool { unreachable!() 

}
}

impl PartialEq<&str> for IdentString {
    fn eq(&self, rhs: &&str) -> bool { unreachable!() 

}
}

impl Hash for IdentString {
    fn hash<H: Hasher>(&self, state: &mut H) { unreachable!() 

}
}

impl ToTokens for IdentString {
    fn to_tokens(&self, tokens: &mut TokenStream) { unreachable!() 

}
}

impl fmt::Debug for IdentString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl fmt::Display for IdentString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl FromMeta for IdentString {
    fn from_meta(item: &Meta) -> Result<Self> { unreachable!() 

}
}

#[cfg(test)]
mod tests {
    use syn::parse_quote;

    use super::IdentString;

    #[test]
    fn convert() {
        let i_str = IdentString::new(parse_quote!(t));
        assert_eq!(i_str.as_str(), "t");
    }

    #[test]
    fn map_transform() {
        let i = IdentString::new(parse_quote!(my));
        let after = i.map(|v| format!("var_{}", v));
        assert_eq!(after, "var_my");
        assert_eq!(after, String::from("var_my"));
    }
}
