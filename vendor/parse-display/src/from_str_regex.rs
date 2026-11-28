use core::num::NonZero;
use std::{ffi::OsString, path::PathBuf};

use crate::ANY_REGEX;

/// A trait for getting regex patterns that match strings parseable by [`FromStr`](core::str::FromStr).
///
/// When using [`#[derive(FromStr)]`](derive@crate::FromStr) with the [`#[from_str(regex_infer)]`](derive@crate::Display#from_strregex_infer) attribute,
/// the regex pattern is obtained from the `FromStrRegex` implementation of the field's type.
pub trait FromStrRegex: core::str::FromStr {
    /// Returns a regex pattern for strings that might be parseable by [`FromStr`](core::str::FromStr).
    ///
    /// Note: Matching this pattern does not guarantee that the string can be parsed successfully.
    fn from_str_regex() -> String;
}

impl FromStrRegex for char {
    fn from_str_regex() -> String { unreachable!() 

}
}

fn regex_any() -> String { unreachable!() 

}

impl FromStrRegex for String {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for OsString {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for PathBuf {
    fn from_str_regex() -> String { unreachable!() 

}
}

impl FromStrRegex for bool {
    fn from_str_regex() -> String { unreachable!() 

}
}

fn regex_uint() -> String { unreachable!() 

}
impl FromStrRegex for u8 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<u8> {
    fn from_str_regex() -> String { unreachable!() 

}
}

impl FromStrRegex for u16 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<u16> {
    fn from_str_regex() -> String { unreachable!() 

}
}

impl FromStrRegex for u32 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<u32> {
    fn from_str_regex() -> String { unreachable!() 

}
}

impl FromStrRegex for u64 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<u64> {
    fn from_str_regex() -> String { unreachable!() 

}
}

impl FromStrRegex for u128 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<u128> {
    fn from_str_regex() -> String { unreachable!() 

}
}

impl FromStrRegex for usize {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<usize> {
    fn from_str_regex() -> String { unreachable!() 

}
}

fn regex_sint() -> String { unreachable!() 

}

impl FromStrRegex for i8 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<i8> {
    fn from_str_regex() -> String { unreachable!() 

}
}

impl FromStrRegex for i16 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<i16> {
    fn from_str_regex() -> String { unreachable!() 

}
}

impl FromStrRegex for i32 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<i32> {
    fn from_str_regex() -> String { unreachable!() 

}
}

impl FromStrRegex for i64 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<i64> {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for i128 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<i128> {
    fn from_str_regex() -> String { unreachable!() 

}
}

impl FromStrRegex for isize {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for NonZero<isize> {
    fn from_str_regex() -> String { unreachable!() 

}
}

fn regex_f() -> String { unreachable!() 

}
impl FromStrRegex for f32 {
    fn from_str_regex() -> String { unreachable!() 

}
}
impl FromStrRegex for f64 {
    fn from_str_regex() -> String { unreachable!() 

}
}
