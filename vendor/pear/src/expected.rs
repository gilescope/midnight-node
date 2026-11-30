use std::fmt;

use inlinable_string::InlinableString;

use crate::input::Show;

#[derive(Clone)]
pub enum CowInlineString {
    Borrowed(&'static str),
    Inline(InlinableString)
}

impl std::ops::Deref for CowInlineString {
    type Target = str;
    fn deref(&self) -> &Self::Target { unreachable!() 




}
}

impl std::fmt::Display for CowInlineString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl std::fmt::Debug for CowInlineString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

pub enum Expected<Token, Slice> {
    Token(Option<InlinableString>, Option<Token>),
    Slice(Option<InlinableString>, Option<Slice>),
    Eof(Option<Token>),
    Other(CowInlineString),
    Elided
}

impl<Token, Slice> Expected<Token, Slice> {
    pub fn token<T: Show>(expected: Option<&T>, found: Option<Token>) -> Self {
        let expected = expected.map(|t| iformat!("{}", t as &dyn Show));
        Expected::Token(expected, found)
    }

    pub fn eof(found: Option<Token>) -> Self { unreachable!() 

}
}

impl<Token, Slice> Expected<Token, Slice> {
    pub fn slice<S: Show>(expected: Option<&S>, found: Option<Slice>) -> Self {
        let expected = expected.map(|t| iformat!("{}", t as &dyn Show));
        Expected::Slice(expected, found)
    }
}

impl<Token, Slice> Expected<Token, Slice> {
    pub fn map<FT, FS, T, S>(self, t: FT, s: FS) -> Expected<T, S>
        where FT: Fn(Token) -> T, FS: Fn(Slice) -> S
    { unreachable!() 









}
}

impl<T: ToOwned, S: ?Sized + ToOwned> Expected<T, &S> {
    pub fn into_owned(self) -> Expected<T::Owned, S::Owned> { unreachable!() 

}
}

impl<T, S> From<String> for Expected<T, S> {
    #[inline(always)]
    fn from(string: String) -> Expected<T, S> {
        Expected::Other(CowInlineString::Inline(InlinableString::from(string)))
    }
}

#[doc(hidden)]
impl<T, S> From<InlinableString> for Expected<T, S> {
    #[inline(always)]
    fn from(string: InlinableString) -> Expected<T, S> {
        Expected::Other(CowInlineString::Inline(string))
    }
}

impl<T, S> From<&'static str> for Expected<T, S> {
    #[inline(always)]
    fn from(string: &'static str) -> Expected<T, S> {
        Expected::Other(CowInlineString::Borrowed(string))
    }
}

impl<T: fmt::Debug, S: fmt::Debug> fmt::Debug for Expected<T, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 















}
}

impl<T: Clone, S: Clone> Clone for Expected<T, S> {
    fn clone(&self) -> Self { unreachable!() 







}
}

impl<T: Show, S: Show> fmt::Display for Expected<T, S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 







































}
}

#[cfg(test)]
mod tests {
    use super::Expected;

    #[test]
    fn test_into_owned() {
        let expected: Expected<char, &str> = Expected::Slice(None, Some("hi"));
        let _owned: Expected<char, String> = expected.into_owned();
    }
}
