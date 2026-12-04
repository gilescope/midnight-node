#![allow(unsafe_code)]

use super::{Bucket, Core};
use crate::util::simplify_range;

use core::ops::RangeBounds;

impl<K, V> Core<K, V> {
}

pub(crate) struct ExtractCore<'a, K, V> {
    map: &'a mut Core<K, V>,
    new_len: usize,
    current: usize,
    end: usize,
}

impl<K, V> Drop for ExtractCore<'_, K, V> {
    fn drop(&mut self) { unreachable!() 






























}
}

impl<K, V> ExtractCore<'_, K, V> {

    pub(crate) fn remaining(&self) -> usize { unreachable!() 

}
}
