use crate::Tokens;

/// Produced by running [`crate::tokens::Tokens::slice`].
pub struct Slice<'a, T: Tokens> {
    tokens: &'a mut T,
    original: T::Location,
    from: T::Location,
    to: T::Location,
}

impl<'a, T: Tokens> Slice<'a, T> {
    pub(crate) fn new(
        tokens: &'a mut T,
        current: T::Location,
        from: T::Location,
        to: T::Location,
    ) -> Slice<'a, T> { unreachable!() 









}
}

// We can also treat this slice of tokens as tokens, too:
impl<'a, T: Tokens> Tokens for Slice<'a, T> {
    type Item = T::Item;
    type Location = T::Location;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 





}
    fn location(&self) -> Self::Location { unreachable!() 

}
    fn set_location(&mut self, location: Self::Location) { unreachable!() 

}
    fn is_at_location(&self, location: &Self::Location) -> bool { unreachable!() 

}

    // Allow toks.slice(..).parse(..) to be optimised.
    fn parse<Out, Buf>(&mut self) -> Result<Out, <Out as core::str::FromStr>::Err>
    where
        Out: core::str::FromStr,
        Buf: FromIterator<Self::Item> + core::ops::Deref<Target = str>,
    { unreachable!() 









}
}

impl<'a, T: Tokens> Drop for Slice<'a, T> {
    fn drop(&mut self) { unreachable!() 



}
}

#[cfg(test)]
mod test {
    use crate::{IntoTokens, Tokens};

    #[test]
    fn test_parse_success() {
        let mut toks = "345abc".into_tokens();

        // get locations for testing:
        let from = toks.location();
        toks.take_while(|t| t.is_numeric()).consume();
        let to = toks.location();

        // Advance 1 beyond the slice end:
        toks.take(1).consume();

        let mut s = toks.slice(from, to);
        let n = s.parse::<u16, String>().unwrap();
        assert_eq!(n, 345);
        assert_eq!(s.collect::<String>(), "");

        // We should be where we were originally (1 after slice)
        drop(s);
        assert_eq!(toks.collect::<String>(), "bc");
    }

    #[test]
    fn test_parse_failure() {
        let mut toks = "345abc".into_tokens();

        // get locations for testing:
        let from = toks.location();
        toks.take_while(|t| t.is_numeric()).consume();
        let to = toks.location();

        // Advance 1 beyond the slice end:
        toks.take(1).consume();

        // Try the slice:
        let mut s = toks.slice(from, to);
        s.parse::<u8, String>().unwrap_err();
        assert_eq!(s.collect::<String>(), "345");

        // We should be where we were originally (1 after slice)
        drop(s);
        assert_eq!(toks.collect::<String>(), "bc");
    }
}
