use crate::collections::{BTreeMap, VecDeque};
use crate::{vec::Vec, MMRStoreReadOps, MMRStoreWriteOps, Result, MMR};
use core::cell::RefCell;

#[derive(Clone)]
pub struct MemStore<T>(RefCell<BTreeMap<u64, T>>);

impl<T> Default for MemStore<T> {
    fn default() -> Self { unreachable!() 

}
}

impl<T> MemStore<T> {
    fn new() -> Self { unreachable!() 

}
}

impl<T: Clone> MMRStoreReadOps<T> for &MemStore<T> {
    fn get_elem(&self, pos: u64) -> Result<Option<T>> { unreachable!() 

}
}

impl<T> MMRStoreWriteOps<T> for &MemStore<T> {
    fn append(&mut self, pos: u64, elems: Vec<T>) -> Result<()> { unreachable!() 





}
}

pub type MemMMR<'a, T, M> = MMR<T, M, &'a MemStore<T>>;

pub trait VeqDequeExt<T: Ord> {
    fn insert_sorted(&mut self, value: T);
}

impl<T: Ord> VeqDequeExt<T> for VecDeque<T> {
    fn insert_sorted(&mut self, value: T) {
        match self.binary_search(&value) {
            Ok(_pos) => {
                // element already in vector @ `pos`
            }
            Err(pos) => self.insert(pos, value),
        }
    }
}
