use core::fmt::{self, Debug, Display};

use std::error::Error as StdError;

use crate::{Diagnostic, LabeledSpan, Report, SourceCode};

use crate as miette;

#[repr(transparent)]
pub(crate) struct DisplayError<M>(pub(crate) M);

#[repr(transparent)]
pub(crate) struct MessageError<M>(pub(crate) M);

pub(crate) struct NoneError;

impl<M> Debug for DisplayError<M>
where
    M: Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl<M> Display for DisplayError<M>
where
    M: Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl<M> StdError for DisplayError<M> where M: Display + 'static {}
impl<M> Diagnostic for DisplayError<M> where M: Display + 'static {}

impl<M> Debug for MessageError<M>
where
    M: Display + Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl<M> Display for MessageError<M>
where
    M: Display + Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl<M> StdError for MessageError<M> where M: Display + Debug + 'static {}
impl<M> Diagnostic for MessageError<M> where M: Display + Debug + 'static {}

impl Debug for NoneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl Display for NoneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl StdError for NoneError {}
impl Diagnostic for NoneError {}

#[repr(transparent)]
pub(crate) struct BoxedError(pub(crate) Box<dyn Diagnostic + Send + Sync>);

impl Diagnostic for BoxedError {
    fn code<'a>(&'a self) -> Option<Box<dyn Display + 'a>> { unreachable!() 

}

    fn severity(&self) -> Option<miette::Severity> { unreachable!() 

}

    fn help<'a>(&'a self) -> Option<Box<dyn Display + 'a>> { unreachable!() 

}

    fn url<'a>(&'a self) -> Option<Box<dyn Display + 'a>> { unreachable!() 

}

    fn labels<'a>(&'a self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + 'a>> { unreachable!() 

}

    fn source_code(&self) -> Option<&dyn miette::SourceCode> { unreachable!() 

}

    fn related<'a>(&'a self) -> Option<Box<dyn Iterator<Item = &'a dyn Diagnostic> + 'a>> { unreachable!() 

}

    fn diagnostic_source(&self) -> Option<&dyn Diagnostic> { unreachable!() 

}
}

impl Debug for BoxedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl Display for BoxedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl StdError for BoxedError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> { unreachable!() 

}

    fn description(&self) -> &str { unreachable!() 


}

    fn cause(&self) -> Option<&dyn StdError> { unreachable!() 


}
}

pub(crate) struct WithSourceCode<E, C> {
    pub(crate) error: E,
    pub(crate) source_code: C,
}

impl<E: Diagnostic, C: SourceCode> Diagnostic for WithSourceCode<E, C> {
    fn code<'a>(&'a self) -> Option<Box<dyn Display + 'a>> { unreachable!() 

}

    fn severity(&self) -> Option<miette::Severity> { unreachable!() 

}

    fn help<'a>(&'a self) -> Option<Box<dyn Display + 'a>> { unreachable!() 

}

    fn url<'a>(&'a self) -> Option<Box<dyn Display + 'a>> { unreachable!() 

}

    fn labels<'a>(&'a self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + 'a>> { unreachable!() 

}

    fn source_code(&self) -> Option<&dyn miette::SourceCode> { unreachable!() 

}

    fn related<'a>(&'a self) -> Option<Box<dyn Iterator<Item = &'a dyn Diagnostic> + 'a>> { unreachable!() 

}

    fn diagnostic_source(&self) -> Option<&dyn Diagnostic> { unreachable!() 

}
}

impl<C: SourceCode> Diagnostic for WithSourceCode<Report, C> {
    fn code<'a>(&'a self) -> Option<Box<dyn Display + 'a>> { unreachable!() 

}

    fn severity(&self) -> Option<miette::Severity> { unreachable!() 

}

    fn help<'a>(&'a self) -> Option<Box<dyn Display + 'a>> { unreachable!() 

}

    fn url<'a>(&'a self) -> Option<Box<dyn Display + 'a>> { unreachable!() 

}

    fn labels<'a>(&'a self) -> Option<Box<dyn Iterator<Item = LabeledSpan> + 'a>> { unreachable!() 

}

    fn source_code(&self) -> Option<&dyn miette::SourceCode> { unreachable!() 

}

    fn related<'a>(&'a self) -> Option<Box<dyn Iterator<Item = &'a dyn Diagnostic> + 'a>> { unreachable!() 

}

    fn diagnostic_source(&self) -> Option<&dyn Diagnostic> { unreachable!() 

}
}

impl<E: Debug, C> Debug for WithSourceCode<E, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl<E: Display, C> Display for WithSourceCode<E, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}
}

impl<E: StdError, C> StdError for WithSourceCode<E, C> {
    fn source(&self) -> Option<&(dyn StdError + 'static)> { unreachable!() 

}
}

impl<C> StdError for WithSourceCode<Report, C> {
    fn source(&self) -> Option<&(dyn StdError + 'static)> { unreachable!() 

}
}
