#![allow(unsafe_code)]

use super::{Bucket, Core};
use crate::util::simplify_range;

use core::ops::RangeBounds;

impl<K, V> Core<K, V> {
    #[track_caller]
    pub(crate) fn extract<R>(&mut self, range: R) -> ExtractCore<'_, K, V>
    where
        R: RangeBounds<usize>,
    { unreachable!() 














}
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
    pub(crate) fn extract_if<F>(&mut self, mut pred: F) -> Option<Bucket<K, V>>
    where
        F: FnMut(&mut Bucket<K, V>) -> bool,
    { unreachable!() 

























}

    pub(crate) fn remaining(&self) -> usize { unreachable!() 

}
}
