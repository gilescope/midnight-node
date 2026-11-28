// Copyright 2016 Jeffrey Burdges and David Stainton

//! Error reporting for Lioness wide block cipher.

use std::error::Error;
use std::fmt;


#[derive(Debug)]
pub enum LionessError {
    BlockSizeError,
}

impl fmt::Display for LionessError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { unreachable!() 




}
}


impl Error for LionessError {
    fn description(&self) -> &str { unreachable!() 

}

    fn cause(&self) -> Option<&Error> { unreachable!() 




}
}



