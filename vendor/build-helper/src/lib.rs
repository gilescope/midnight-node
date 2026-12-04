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
    
    use std::path::PathBuf;



}

/**
Information related to the Cargo package environment.
*/
pub mod cargo {
    /**
    Package features.
    */
    pub mod features {
        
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



    }

    /**
    Information related to the package manifest.
    */
    pub mod manifest {
        
        use std::path::PathBuf;


    }

    /**
    Information related to the package.
    */
    pub mod pkg {
        use semver::Version;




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
    


}

/**
Functions for communicating with `rustc`.
*/
pub mod rustc {
    use std::path::Path;
    use ::{LibKind, SearchKind};




}

/**
Target platform information.
*/
pub mod target {
    use super::*;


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


}

/// Is this a debug build?
pub fn debug() -> bool { unreachable!() 

}




/// Output directory for build script outputs.
pub fn out_dir() -> PathBuf {
    env_var_os!("OUT_DIR").into()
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



