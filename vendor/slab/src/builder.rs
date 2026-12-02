use crate::{Entry, Slab};

// Building `Slab` from pairs (usize, T).
pub(crate) struct Builder<T> {
    slab: Slab<T>,
    vacant_list_broken: bool,
    first_vacant_index: Option<usize>,
}

impl<T> Builder<T> {
    pub(crate) fn with_capacity(capacity: usize) -> Self { unreachable!() 





}
    pub(crate) fn pair(&mut self, key: usize, value: T) { unreachable!() 
























}

    pub(crate) fn build(self) -> Slab<T> { unreachable!() 
















}
}
