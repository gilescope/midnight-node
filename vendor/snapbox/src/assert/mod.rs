mod action;
mod error;

#[cfg(feature = "color")]
use anstream::panic;
#[cfg(feature = "color")]
use anstream::stderr;
#[cfg(not(feature = "color"))]
use std::io::stderr;

use crate::IntoData;
use crate::filter::{Filter as _, FilterNewlines, FilterPaths, NormalizeToExpected};

pub use action::Action;
pub use action::DEFAULT_ACTION_ENV;
pub use error::Error;
pub use error::Result;

/// Snapshot assertion against a file's contents
///
/// Useful for one-off assertions with the snapshot stored in a file
///
/// # Examples
///
/// ```rust,no_run
/// # use snapbox::Assert;
/// # use snapbox::file;
/// let actual = "something";
/// Assert::new().eq(actual, file!["output.txt"]);
/// ```
#[derive(Clone, Debug)]
pub struct Assert {
    pub(crate) action: Action,
    action_var: Option<String>,
    normalize_paths: bool,
    substitutions: crate::Redactions,
    pub(crate) palette: crate::report::Palette,
}

/// # Assertions
impl Assert {
    pub fn new() -> Self {
        Default::default()
    }

    /// Check if a value is the same as an expected value
    ///
    /// By default [`filters`][crate::filter] are applied, including:
    /// - `...` is a line-wildcard when on a line by itself
    /// - `[..]` is a character-wildcard when inside a line
    /// - `[EXE]` matches `.exe` on Windows
    /// - `"{...}"` is a JSON value wildcard
    /// - `"...": "{...}"` is a JSON key-value wildcard
    /// - `\` to `/`
    /// - Newlines
    ///
    /// To limit this to newline normalization for text, call [`Data::raw`][crate::Data::raw] on `expected`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use snapbox::Assert;
    /// let actual = "something";
    /// let expected = "so[..]g";
    /// Assert::new().eq(actual, expected);
    /// ```
    ///
    /// Can combine this with [`file!`][crate::file]
    /// ```rust,no_run
    /// # use snapbox::Assert;
    /// # use snapbox::file;
    /// let actual = "something";
    /// Assert::new().eq(actual, file!["output.txt"]);
    /// ```
    #[track_caller]
    pub fn eq(&self, actual: impl IntoData, expected: impl IntoData) { unreachable!() 





}

    #[track_caller]
    #[deprecated(since = "0.6.0", note = "Replaced with `Assert::eq`")]
    pub fn eq_(&self, actual: impl IntoData, expected: impl IntoData) { unreachable!() 

}

    pub fn try_eq(
        &self,
        actual_name: Option<&dyn std::fmt::Display>,
        actual: crate::Data,
        expected: crate::Data,
    ) -> Result<()> { unreachable!() 













}

    pub fn normalize(
        &self,
        mut actual: crate::Data,
        mut expected: crate::Data,
    ) -> (crate::Data, crate::Data) { unreachable!() 

























}

    fn do_action(
        &self,
        actual_name: Option<&dyn std::fmt::Display>,
        actual: crate::Data,
        expected: crate::Data,
    ) -> Result<()> { unreachable!() 











































}

    fn try_verify(
        &self,
        actual_name: Option<&dyn std::fmt::Display>,
        actual: &crate::Data,
        expected: &crate::Data,
    ) -> Result<()> { unreachable!() 















}
}

/// # Directory Assertions
#[cfg(feature = "dir")]
impl Assert {
    #[track_caller]
    pub fn subset_eq(
        &self,
        expected_root: impl Into<std::path::PathBuf>,
        actual_root: impl Into<std::path::PathBuf>,
    ) { unreachable!() 



}

    #[track_caller]
    fn subset_eq_inner(&self, expected_root: std::path::PathBuf, actual_root: std::path::PathBuf) { unreachable!() 










}

    #[track_caller]
    pub fn subset_matches(
        &self,
        pattern_root: impl Into<std::path::PathBuf>,
        actual_root: impl Into<std::path::PathBuf>,
    ) { unreachable!() 



}

    #[track_caller]
    fn subset_matches_inner(
        &self,
        expected_root: std::path::PathBuf,
        actual_root: std::path::PathBuf,
    ) { unreachable!() 















}

    #[track_caller]
    fn verify(
        &self,
        mut checks: Vec<Result<(std::path::PathBuf, std::path::PathBuf), crate::dir::PathDiff>>,
    ) { unreachable!() 





























































































}
}

/// # Customize Behavior
impl Assert {
    /// Override the color palette
    pub fn palette(mut self, palette: crate::report::Palette) -> Self { unreachable!() 


}

    /// Read the failure action from an environment variable
    pub fn action_env(mut self, var_name: &str) -> Self {
        let action = Action::with_env_var(var_name);
        self.action = action.unwrap_or(self.action);
        self.action_var = Some(var_name.to_owned());
        self
    }

    /// Override the failure action
    pub fn action(mut self, action: Action) -> Self { unreachable!() 



}

    /// Override the default [`Redactions`][crate::Redactions]
    pub fn redact_with(mut self, substitutions: crate::Redactions) -> Self {
        self.substitutions = substitutions;
        self
    }

    /// Override the default [`Redactions`][crate::Redactions]
    #[deprecated(since = "0.6.2", note = "Replaced with `Assert::redact_with`")]
    pub fn substitutions(self, substitutions: crate::Redactions) -> Self { unreachable!() 

}

    /// Specify whether text should have path separators normalized
    ///
    /// The default is normalized
    pub fn normalize_paths(mut self, yes: bool) -> Self { unreachable!() 


}
}

impl Assert {
    pub fn selected_action(&self) -> Action { unreachable!() 

}

    pub fn redactions(&self) -> &crate::Redactions { unreachable!() 

}
}

impl Default for Assert {
    fn default() -> Self {
        Self {
            action: Default::default(),
            action_var: Default::default(),
            normalize_paths: true,
            substitutions: Default::default(),
            palette: crate::report::Palette::color(),
        }
        .redact_with(crate::Redactions::with_exe())
    }
}
