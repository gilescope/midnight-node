use version::Identifier;
use recognize::{Recognize, Alt, OneOrMore, Inclusive, OneByte};
use std::str::from_utf8;

// by the time we get here, we know that it's all valid characters, so this doesn't need to return
// a result or anything




















// parse optional metadata (preceded by the prefix character)
























// Note: could plumb overflow error up to return value as Result
pub fn numeric_identifier(s: &[u8]) -> Option<(u64, usize)> { unreachable!() 





}

pub fn letters_numbers_dash_dot(s: &[u8]) -> Option<usize> { unreachable!() 




}
