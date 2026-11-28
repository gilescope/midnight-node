/*
Copyright ⓒ 2017 contributors.
Licensed under the MIT license (see LICENSE or <http://opensource.org
/licenses/MIT>) or the Apache License, Version 2.0 (see LICENSE of
<http://www.apache.org/licenses/LICENSE-2.0>), at your option. All
files in the project carrying such notice may not be copied, modified,
or distributed except according to those terms.
*/
/*!
This crate contains convenience methods for build scripts.

It provides easy access to the information Cargo provides to build scripts, as well as functions for emitting information back to Cargo.

## Compatibility

* `0.1`: Rust 1.13.

## Features

The following [optional features](http://doc.crates.io/manifest.html#the-features-section) are available:

* `nightly`: requires a nightly compiler, and introduces functionality that is *not* subject to normal stability guarantees.

  * `target::features` - target processor features.
  * `target::has_atomic` - target platform atomic types.
*/
#![allow(dead_code, unused_variables)]
pub extern crate semver;

use std::env;
use std::error::Error;
use std::fmt::{self, Display};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/**
Instructs Cargo to display a warning.

`warning!(..)` is shorthand for `build_helper::warning(&format!(..))`.
*/
#[macro_export]
macro_rules! warning {
    ($($args:tt)*) => {
        $crate::warning(format!($($args)*))
    };
}

/**
Reads and unwraps an environment variable.

This should only be used on variables which are *guaranteed* to be defined by Cargo.
*/
macro_rules! env_var {
    ($name:expr) => {
        ::std::env::var($name)
            .expect(concat!($name, " environment variable is not set"))
    };
}

/**
Reads and unwraps an environment variable as an `OsString`.

This should only be used on variables which are *guaranteed* to be defined by Cargo.
*/
macro_rules! env_var_os {
    ($name:expr) => {
        ::std::env::var_os($name)
            .expect(concat!($name, " environment variable is not set"))
    };
}

/**
Reads, unwraps, and parses an environment variable.

This should only be used on variables which are *guaranteed* to be defined by Cargo.
*/
macro_rules! parse_env_var {
    (try: $name:expr, $ty_desc:expr) => {
        {
            ::std::env::var($name)
                .ok()
                .map(|v| v.parse()
                    .expect(&format!(concat!($name, " {:?} is not a valid ", $ty_desc), v))
                )
        }
    };

    ($name:expr, $ty_desc:expr) => {
        {
            let v = env_var!($name);
            v.parse()
                .expect(&format!(concat!($name, " {:?} is not a valid ", $ty_desc), v))
        }
    };
}

/**
Error type indicating a string parse failed due to invalid input.
*/
#[derive(Clone, Eq, PartialEq, Debug)]
pub struct InvalidInput(String);

impl InvalidInput {
    /**
    Returns the input which caused the error.
    */
    pub fn input(&self) -> &str { unreachable!() 

}
}

impl Display for InvalidInput {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

}
}

impl Error for InvalidInput {
    fn description(&self) -> &str { unreachable!() 

}
}

/**
Represents an atomic type supported by a target.
*/
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Atomic {
    /// Integers with the given number of `bits` are atomic.
    Integer { bits: u8 },

    /// Pointers are atomic.
    Pointer,
}

impl Display for Atomic {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { unreachable!() 




}
}

impl FromStr for Atomic {
    type Err = InvalidInput;

    fn from_str(s: &str) -> Result<Self, Self::Err> { unreachable!() 







}
}

/**
Represents the target platform's endianness.
*/
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Endianness {
    Big,
    Little,
}

impl Display for Endianness {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { unreachable!() 




}
}

impl FromStr for Endianness {
    type Err = InvalidInput;

    fn from_str(s: &str) -> Result<Self, Self::Err> { unreachable!() 





}
}

/**
Library linkage kind.
*/
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum LibKind {
    /// Link a static library.
    Static,

    /// Link a dynamic library.
    DyLib,

    /// Link an Objective-C framework.
    Framework,
}

impl Display for LibKind {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { unreachable!() 





}
}

impl FromStr for LibKind {
    type Err = InvalidInput;

    fn from_str(s: &str) -> Result<Self, Self::Err> { unreachable!() 






}
}

/**
A build profile.
*/
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Profile {
    Debug,
    Release,
}

impl Display for Profile {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { unreachable!() 




}
}

impl FromStr for Profile {
    type Err = InvalidInput;

    fn from_str(s: &str) -> Result<Self, Self::Err> { unreachable!() 





}
}

/**
Library search path kind.
*/
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum SearchKind {
    Dependency,
    Crate,
    Native,
    Framework,
    All,
}

impl Display for SearchKind {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { unreachable!() 







}
}

impl FromStr for SearchKind {
    type Err = InvalidInput;

    fn from_str(s: &str) -> Result<Self, Self::Err> { unreachable!() 








}
}

/**
Platform triple.
*/
#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Triple {
    triple: String,
    arch: Range<usize>,
    env: Option<Range<usize>>,
    family: Range<usize>,
    os: Range<usize>,
}

impl Triple {
    /// Create a `Triple` from its string representation.
    pub fn new(triple: String) -> Triple { unreachable!() 

























}

    /// Get triple as a string.
    pub fn as_str(&self) -> &str { unreachable!() 

}

    /**
    Platform processor architecture.

    Values include `"i686"`, `"x86_64"`, `"arm"`, *etc.*
    */
    pub fn arch(&self) -> &str { unreachable!() 

}

    /**
    Platform toolchain environment.

    Values include `"gnu"`, `"msvc"`, `"musl"`, `"android"` *etc.*  Value is `None` if the platform doesn't specify an environment.
    */
    pub fn env(&self) -> Option<&str> { unreachable!() 


}

    /**
    Platform machine family.

    Values include `"apple"`, `"pc"`, `"unknown"`, *etc.*

    <!-- Definitive proof that Apples aren't PCs.  *mic drop* -->
    */
    pub fn family(&self) -> &str { unreachable!() 

}

    /**
    Platform operating system.

    Values include `"linux"`, `"windows"`, `"ios"`, *etc.*
    */
    pub fn os(&self) -> &str { unreachable!() 

}
}

impl Display for Triple {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result { unreachable!() 

}
}

impl FromStr for Triple {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> { unreachable!() 

}
}

/**
Functions for locating toolchain binaries.
*/
pub mod bin {
    use std::env;
    use std::path::PathBuf;

    /// Path to Cargo binary.
    pub fn cargo() -> PathBuf { unreachable!() 



}

    /// Path to `rustc` as selected by Cargo.
    pub fn rustc() -> PathBuf { unreachable!() 

}

    /// Path to `rustdoc` as selected by Cargo.
    pub fn rustdoc() -> PathBuf { unreachable!() 

}
}

/**
Information related to the Cargo package environment.
*/
pub mod cargo {
    /**
    Package features.
    */
    pub mod features {
        use std::ascii::AsciiExt;
        use std::env;

        /**
        Iterator over enabled features.
        */
        pub struct Iter {
            iter: env::Vars,
        }

        impl Iterator for Iter {
            type Item = String;

            fn next(&mut self) -> Option<Self::Item> { unreachable!() 






}
        }

        /**
        Return an iterator over all enabled Cargo features.

        # Note

        Due to the name mangling used by Cargo, features are returned as all lower case, with hypens instead of underscores.
        */
        pub fn all() -> Iter { unreachable!() 



}

        /// Determine if a specific feature is enabled.
        pub fn enabled(name: &str) -> bool { unreachable!() 


}

        fn canon_feature_name(name: &str) -> String { unreachable!() 







}

        fn env_feature_name(name: &str) -> String { unreachable!() 







}
    }

    /**
    Information related to the package manifest.
    */
    pub mod manifest {
        use std::env;
        use std::path::PathBuf;

        /// Path to the directory in which the manifest is stored.
        pub fn dir() -> PathBuf { unreachable!() 

}

        /// The `package.links` field, if set.
        pub fn links() -> Option<String> { unreachable!() 

}
    }

    /**
    Information related to the package.
    */
    pub mod pkg {
        use semver::Version;

        /// A list of authors.
        pub fn authors() -> Vec<String> { unreachable!() 




}

        /// The package description.
        pub fn description() -> Option<String> { unreachable!() 






}

        /// URL to the package's homepage.
        pub fn homepage() -> Option<String> { unreachable!() 






}

        /// Name of the package.
        pub fn name() -> String { unreachable!() 

}

        /// Version of the package.
        pub fn version() -> Version { unreachable!() 

}
    }
}

/**
Inter-dependency metadata.
*/
pub mod metadata {
    use std::env;

    /// Emit a metadata field for dependents of this package.
    pub fn emit_raw(key: &str, value: &str) { unreachable!() 

}

    /// Read a metadata field from the specified dependency of this package.
    pub fn get_raw(dep: &str, key: &str) -> Option<String> { unreachable!() 


}
}

/**
Functions for communicating with `rustc`.
*/
pub mod rustc {
    use std::path::Path;
    use ::{LibKind, SearchKind};

    /// Link a library into the output.
    pub fn link_lib<P: AsRef<Path>>(link_kind: Option<LibKind>, name: P) { unreachable!() 




}

    /// Add a search directory.
    pub fn link_search<P: AsRef<Path>>(link_kind: Option<SearchKind>, path: P) { unreachable!() 




}

    /**
    Pass a flag to `rustc`.

    # Note

    Cargo restricts the set of permissable flags.  See the [Cargo documentation on build script outputs](http://doc.crates.io/build-script.html#outputs-of-the-build-script) for more details.
    */
    pub fn flags(flags: &str) { unreachable!() 

}

    /// Define a conditional compilation flag.
    pub fn cfg(cfg: &str) { unreachable!() 

}
}

/**
Target platform information.
*/
pub mod target {
    use super::*;

    /**
    Platform endianness.

    **Requires**: Rust 1.14.
    */
    pub fn endian() -> Option<Endianness> { unreachable!() 

}

    /**
    Platform processor features.

    A list of features can be obtained using `rustc --print target-features`.

    **Requires**: Rust nightly.
    */
    #[cfg(feature = "nightly")]
    pub fn features() -> Option<Vec<String>> { unreachable!() 



}

    /**
    List of types which are atomic on this platform.

    **Requires**: Rust nightly.
    */
    #[cfg(feature = "nightly")]
    pub fn has_atomic() -> Option<Vec<Atomic>> { unreachable!() 









}

    /**
    Width, in bits, of a pointer on this platform.

    **Requires**: Rust 1.14.
    */
    pub fn pointer_width() -> Option<u8> { unreachable!() 

}

    /**
    Platform triple.

    A list of target triples can be obtained using `rustc --print target-list`.
    */
    pub fn triple() -> Triple { unreachable!() 

}
}

/// Is this a debug build?
pub fn debug() -> bool { unreachable!() 

}

/// Host platform triple.
pub fn host() -> Triple { unreachable!() 

}

/// Number of top-level parallel jobs.
pub fn num_jobs() -> u32 { unreachable!() 

}

/// Optimisation level.
pub fn opt_level() -> u32 { unreachable!() 

}

/// Output directory for build script outputs.
pub fn out_dir() -> PathBuf {
    env_var_os!("OUT_DIR").into()
}

/// Build profile.
pub fn profile() -> Profile { unreachable!() 






}

/// Specify a file or directory which, if changed, should trigger a rebuild.
pub fn rerun_if_changed<P: AsRef<Path>>(path: P) {
    println!("cargo:rerun-if-changed={}", path.as_ref().display());
}

/**
Instructs Cargo to display a warning.

`warning!(..)` is shorthand for `build_helper::warning(&format!(..))`.
*/
pub fn warning<S: AsRef<str>>(msg: S) {
    println!("cargo:warning={}", msg.as_ref());
}

/// Is this build targeting a UNIX platform?
pub fn unix() -> bool { unreachable!() 

}

/// Is this build targetting Microsoft Windows?
pub fn windows() -> bool { unreachable!() 

}

/// Offset of slice within a base string.
fn subslice_offset(base: &str, inner: &str) -> usize { unreachable!() 







}
