use std::ffi::CStr;
use std::fmt::Display;
use std::fmt::Formatter;
use std::io::Error;
use std::io::ErrorKind;
use std::str;

pub use lz4_sys::*;

#[derive(Debug)]
pub struct LZ4Error(String);

impl Display for LZ4Error {
    fn fmt(&self, f: &mut Formatter) -> Result<(), ::std::fmt::Error> { unreachable!() 

}
}

impl ::std::error::Error for LZ4Error {
    fn description(&self) -> &str { unreachable!() 

}

    fn cause(&self) -> Option<&dyn (::std::error::Error)> { unreachable!() 

}
}

pub fn check_error(code: LZ4FErrorCode) -> Result<usize, Error> { unreachable!() 














}

pub fn version() -> i32 { unreachable!() 

}

#[test]
fn test_version_number() {
    version();
}
