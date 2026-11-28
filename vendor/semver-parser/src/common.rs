use version::Identifier;
use recognize::{Recognize, Alt, OneOrMore, Inclusive, OneByte};
use std::str::from_utf8;

// by the time we get here, we know that it's all valid characters, so this doesn't need to return
// a result or anything
fn parse_meta(s: &str) -> Vec<Identifier> { unreachable!() 

















}

// parse optional metadata (preceded by the prefix character)
pub fn parse_optional_meta(s: &[u8], prefix_char: u8)-> Result<(Vec<Identifier>, usize), String> { unreachable!() 











}

pub fn is_alpha_numeric(s: &str) -> bool { unreachable!() 







}

// Note: could plumb overflow error up to return value as Result
pub fn numeric_identifier(s: &[u8]) -> Option<(u64, usize)> { unreachable!() 





}

pub fn letters_numbers_dash_dot(s: &[u8]) -> Option<usize> { unreachable!() 




}
