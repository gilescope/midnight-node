use crate::Tokens;

/// Produced by running [`crate::tokens::Tokens::sep_by_all`].
#[derive(Debug)]
pub struct SepByAll<'a, T: Tokens, F, S, Output> {
    tokens: &'a mut T,
    parser: F,
    separator: S,
    next_output: Option<(Output, T::Location)>,
    needs_separator: bool,
}

impl<'a, T: Tokens, F, S, Output> SepByAll<'a, T, F, S, Output> {
    pub(crate) fn new(tokens: &'a mut T, parser: F, separator: S) -> Self { unreachable!() 







}
}

impl<'a, T, F, S, Output> Tokens for SepByAll<'a, T, F, S, Output>
where
    T: Tokens,
    F: FnMut(&mut T) -> Option<Output>,
    S: FnMut(&mut T) -> Option<Output>,
{
    type Item = Output;
    type Location = T::Location;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 












































}
    fn location(&self) -> Self::Location { unreachable!() 

}
    fn set_location(&mut self, location: Self::Location) { unreachable!() 

}
    fn is_at_location(&self, location: &Self::Location) -> bool { unreachable!() 

}
}
