use percent_encoding::{AsciiSet, NON_ALPHANUMERIC};
use std::borrow::Cow;

pub const QS_ENCODE_SET: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b' ')
    .remove(b'*')
    .remove(b'-')
    .remove(b'.')
    .remove(b'_');

pub fn replace_space(input: &str) -> Cow<str> { unreachable!() 













}
