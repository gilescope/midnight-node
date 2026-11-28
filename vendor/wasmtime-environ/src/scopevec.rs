use crate::prelude::*;
use core::cell::RefCell;

/// Small data structure to help extend the lifetime of a slice to a higher
/// scope.
///
/// This is currently used during component translation where translation in
/// general works on a borrowed slice which contains all input modules, but
/// generated adapter modules for components don't live within the original
/// slice but the data structures are much easier if the dynamically generated
/// adapter modules live for the same lifetime as the original input slice. To
/// solve this problem this `ScopeVec` helper is used to move ownership of a
/// `Vec<T>` to a higher scope in the program, then borrowing the slice from
/// that scope.
pub struct ScopeVec<T> {
    data: RefCell<Vec<Box<[T]>>>,
}

impl<T> ScopeVec<T> {
    /// Creates a new blank scope.
    pub fn new() -> ScopeVec<T> { unreachable!() 



}

    /// Transfers ownership of `data` into this scope and then yields the slice
    /// back to the caller.
    ///
    /// The original data will be deallocated when `self` is dropped.
    pub fn push(&self, data: Vec<T>) -> &mut [T] { unreachable!() 



























}

    /// Iterate over items in this `ScopeVec`, consuming ownership.
    pub fn into_iter(self) -> impl ExactSizeIterator<Item = Box<[T]>> {
        self.data.into_inner().into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::ScopeVec;
    use crate::prelude::*;

    #[test]
    fn smoke() {
        let scope = ScopeVec::new();
        let a = scope.push(Vec::new());
        let b = scope.push(vec![1, 2, 3]);
        let c = scope.push(vec![4, 5, 6]);
        assert_eq!(a.len(), 0);
        b[0] = 4;
        c[2] = 5;
        assert_eq!(a, []);
        assert_eq!(b, [4, 2, 3]);
        assert_eq!(c, [4, 5, 5]);
    }
}
