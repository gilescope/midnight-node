use core::hash::{BuildHasher as _, Hash};

#[doc(hidden)]
pub fn hash<V: Hash>(value: &V) -> usize { unreachable!() 

}
