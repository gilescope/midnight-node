// Copyright 2013 The Rust Project Developers. See the COPYRIGHT
// file at the top-level directory of this distribution and at
// <https://github.com/rust-lang/rust/blob/HEAD/COPYRIGHT>.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// https://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or https://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

use std::cmp;
use std::io;
use std::io::prelude::*;
use std::mem;

pub struct BufReader<R> {
    inner: R,
    buf: Box<[u8]>,
    pos: usize,
    cap: usize,
}

impl<R> ::std::fmt::Debug for BufReader<R>
where
    R: ::std::fmt::Debug,
{
    fn fmt(&self, fmt: &mut ::std::fmt::Formatter) -> Result<(), ::std::fmt::Error> { unreachable!() 







}
}

impl<R: Read> BufReader<R> {
    pub fn new(inner: R) -> BufReader<R> { unreachable!() 

}

    pub fn with_buf(buf: Vec<u8>, inner: R) -> BufReader<R> { unreachable!() 






}
}

impl<R> BufReader<R> {
    pub fn get_ref(&self) -> &R { unreachable!() 

}

    pub fn get_mut(&mut self) -> &mut R { unreachable!() 

}

    pub fn into_inner(self) -> R { unreachable!() 

}

    pub fn reset(&mut self, inner: R) -> R { unreachable!() 



}
}

impl<R: Read> Read for BufReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> { unreachable!() 












}
}

impl<R: Read> BufRead for BufReader<R> {
    fn fill_buf(&mut self) -> io::Result<&[u8]> { unreachable!() 







}

    fn consume(&mut self, amt: usize) { unreachable!() 

}
}
