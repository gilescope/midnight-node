use crate::Tokens;

/// Produced by running [`crate::tokens::Tokens::many_err`].
#[derive(Debug)]
pub struct ManyErr<'a, T, F> {
    tokens: &'a mut T,
    parser: F,
    finished: bool,
}

impl<'a, T, F> ManyErr<'a, T, F> {
    pub(crate) fn new(tokens: &'a mut T, parser: F) -> Self { unreachable!() 





}
}

impl<'a, T, F, E, Output> Tokens for ManyErr<'a, T, F>
where
    T: Tokens,
    F: FnMut(&mut T) -> Result<Output, E>,
{
    type Item = Result<Output, E>;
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
