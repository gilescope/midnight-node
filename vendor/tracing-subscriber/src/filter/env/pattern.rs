//! Field-value patterns on `regex-lite`.
//!
//! Stands in for the `matchers` crate, which compiled each pattern to a dense DFA through
//! `regex-automata` so it could be fed `fmt::Debug` output without allocating. Here the value is
//! formatted first and matched as a string: slower, and only ever on spans or events that a
//! field filter names. `matchers` semantics are kept: a match may start anywhere but has to end
//! at the end of the input.

use std::{fmt, str::FromStr};

pub(crate) type BuildError = regex::Error;

#[derive(Debug, Clone)]
pub(crate) struct Pattern(regex::Regex);

impl FromStr for Pattern {
    type Err = BuildError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        regex::Regex::new(&format!(r"(?:{s})\z")).map(Pattern)
    }
}

impl Pattern {
    pub(crate) fn matches(&self, s: &impl AsRef<str>) -> bool {
        self.0.is_match(s.as_ref())
    }

    pub(crate) fn debug_matches(&self, d: &impl fmt::Debug) -> bool {
        self.0.is_match(&format!("{d:?}"))
    }
}
