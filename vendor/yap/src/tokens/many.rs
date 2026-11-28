use crate::Tokens;

/// Produced by running [`crate::tokens::Tokens::many`].
#[derive(Debug)]
pub struct Many<'a, T, F> {
    tokens: &'a mut T,
    parser: F,
}

impl<'a, T, F> Many<'a, T, F> {
    pub(crate) fn new(tokens: &'a mut T, parser: F) -> Self { unreachable!() 

}
}

impl<'a, T, F, Output> Tokens for Many<'a, T, F>
where
    T: Tokens,
    F: FnMut(&mut T) -> Option<Output>,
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
