pub struct Entry {
    /// The pointer to the object stored in the registry. This is a type-erased
    /// `Box<T>`.
    pub ptr: *mut (),
    /// The function that can be called on the above pointer to drop the object
    /// and free its allocation.
    pub drop: unsafe fn(*mut ()),
}

#[cfg(feature = "slab")]
mod slab_impl {
    use std::cell::UnsafeCell;

    use super::Entry;

    pub struct Registry(pub slab::Slab<Entry>);

    thread_local!(static REGISTRY: UnsafeCell<Registry> = UnsafeCell::new(Registry(slab::Slab::new())));

    pub use usize as ItemId;

    pub fn insert(entry: Entry) -> ItemId { unreachable!() 

}

    pub fn with<R, F: FnOnce(&Entry) -> R>(item_id: ItemId, f: F) -> R { unreachable!() 

}

    pub fn try_remove(item_id: ItemId) -> Option<Entry> { unreachable!() 

}
}

#[cfg(not(feature = "slab"))]
mod map_impl {
    use std::cell::UnsafeCell;
    use std::num::NonZeroUsize;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::Entry;

    pub struct Registry(pub std::collections::HashMap<NonZeroUsize, Entry>);

    thread_local!(static REGISTRY: UnsafeCell<Registry> = UnsafeCell::new(Registry(Default::default())));

    pub type ItemId = NonZeroUsize;

    fn next_item_id() -> NonZeroUsize { unreachable!() 



}

    pub fn insert(entry: Entry) -> ItemId { unreachable!() 



}

    pub fn with<R, F: FnOnce(&Entry) -> R>(item_id: ItemId, f: F) -> R { unreachable!() 

}

    pub fn try_remove(item_id: ItemId) -> Option<Entry> { unreachable!() 

}
}

#[cfg(feature = "slab")]
pub use self::slab_impl::*;

#[cfg(not(feature = "slab"))]
pub use self::map_impl::*;

impl Drop for Registry {
    fn drop(&mut self) { unreachable!() 





}
}
