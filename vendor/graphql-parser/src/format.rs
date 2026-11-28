//! Formatting graphql
use std::default::Default;

use crate::common::Directive;


#[derive(Debug, PartialEq)]
pub(crate) struct Formatter<'a> {
    buf: String,
    style: &'a Style,
    indent: u32,
}

/// A configuration of formatting style
///
/// Currently we only have indentation configured, other things might be
/// added later (such as minification).
#[derive(Debug, PartialEq, Clone)]
pub struct Style {
    indent: u32,
    multiline_arguments: bool,
}

impl Default for Style {
    fn default() -> Style { unreachable!() 




}
}

impl Style {
    /// Change the number of spaces used for indentation
    pub fn indent(&mut self, indent: u32) -> &mut Self { unreachable!() 


}

    /// Set whether to add new lines between arguments
    pub fn multiline_arguments(&mut self, multiline_arguments: bool) -> &mut Self { unreachable!() 


}
}

pub(crate) trait Displayable {
    fn display(&self, f: &mut Formatter);
}

impl<'a> Formatter<'a> {
    pub fn new(style: &Style) -> Formatter { unreachable!() 





}

    pub fn indent(&mut self) { unreachable!() 



}

    pub fn endline(&mut self) { unreachable!() 

}

    pub fn start_argument_block(&mut self, open_char: char) { unreachable!() 




}

    pub fn end_argument_block(&mut self, close_char: char) { unreachable!() 






}

    pub fn start_argument(&mut self) { unreachable!() 




}

    pub fn deliniate_argument(&mut self) { unreachable!() 




}

    pub fn start_block(&mut self) { unreachable!() 



}

    pub fn end_block(&mut self) { unreachable!() 




}

    pub fn margin(&mut self) { unreachable!() 



}

    pub fn write(&mut self, s: &str) { unreachable!() 

}

    pub fn into_string(self) -> String { unreachable!() 

}

    pub fn write_quoted(&mut self, s: &str) { unreachable!() 







































}

    fn inc_indent(&mut self) { unreachable!() 

}

    fn dec_indent(&mut self) { unreachable!() 


}
}

pub(crate) fn format_directives<'a, T>(dirs: &[Directive<'a, T>], f: &mut Formatter) 
    where T: crate::common::Text<'a>,
{ unreachable!() 




}

macro_rules! impl_display {
    ($( $typ: ident, )+) => {
        $(
            impl fmt::Display for $typ {
                fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                    f.write_str(&to_string(self))
                }
            }
        )+
    };

    ('a $($typ: ident, )+) => {
        $(
            impl<'a, T> fmt::Display for $typ<'a, T> 
                where T: Text<'a>,
            {
                fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
                    f.write_str(&to_string(self))
                }
            }
        )+
    };
}
