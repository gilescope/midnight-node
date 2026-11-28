//! Utilities for `str` input

use super::{Parse, ParseElem, ParseLiteral, ParseSlice, RuleResult};
use std::fmt::Display;

/// Line and column within a string
#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub struct LineCol {
    /// Line (1-indexed)
    pub line: usize,

    /// Column (1-indexed)
    pub column: usize,

    /// Byte offset from start of string (0-indexed)
    pub offset: usize,
}

impl Display for LineCol {
    fn fmt(&self, fmt: &mut ::std::fmt::Formatter) -> ::std::result::Result<(), ::std::fmt::Error> { unreachable!() 

}
}

impl Parse for str {
    type PositionRepr = LineCol;
    #[inline]
    fn start(&self) -> usize { unreachable!() 

}

    #[inline]
    fn is_eof(&self, pos: usize) -> bool { unreachable!() 

}

    fn position_repr(&self, pos: usize) -> LineCol { unreachable!() 








}
}

impl<'input> ParseElem<'input> for str {
    type Element = char;

    #[inline]
    fn parse_elem(&'input self, pos: usize) -> RuleResult<char> { unreachable!() 




}
}

impl ParseLiteral for str {
    #[inline]
    fn parse_string_literal(&self, pos: usize, literal: &str) -> RuleResult<()> { unreachable!() 






}
}

impl<'input> ParseSlice<'input> for str {
    type Slice = &'input str;
    #[inline]
    fn parse_slice(&'input self, p1: usize, p2: usize) -> &'input str { unreachable!() 

}
}
