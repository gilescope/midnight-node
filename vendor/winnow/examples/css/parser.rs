use winnow::combinator::seq;
use winnow::prelude::*;
use winnow::token::take_while;
use winnow::Result;

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Color {
    pub(crate) red: u8,
    pub(crate) green: u8,
    pub(crate) blue: u8,
}

impl std::str::FromStr for Color {
    // The error must be owned
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> { unreachable!() 

}
}

pub(crate) fn hex_color(input: &mut &str) -> Result<Color> { unreachable!() 







}

fn hex_primary(input: &mut &str) -> Result<u8> { unreachable!() 



}
