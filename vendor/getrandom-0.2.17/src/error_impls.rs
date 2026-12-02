extern crate std;

use crate::Error;
use std::io;

impl From<Error> for io::Error {
    fn from(err: Error) -> Self { unreachable!() 




}
}

impl std::error::Error for Error {}
