use core::hash::{BuildHasher, Hasher};
use siphasher::sip::SipHasher13;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct CloneBuildHasher<H: Hasher + Clone> {
    hasher: H,
}

impl<H: Hasher + Clone> CloneBuildHasher<H> {
    #[allow(dead_code)]
    fn new(hasher: H) -> Self { unreachable!() 

}
}

impl<H: Hasher + Clone> BuildHasher for CloneBuildHasher<H> {
    type Hasher = H;
    #[inline]
    fn build_hasher(&self) -> Self::Hasher { unreachable!() 

}
}

/// The default hasher for `BloomFilter`.
///
/// `DefaultHasher` has a faster `build_hasher` than `std::collections::hash_map::RandomState` or `SipHasher13`.
/// This is important because `build_hasher` is called once for every actual hash.
pub type DefaultHasher = CloneBuildHasher<RandomDefaultHasher>;

impl DefaultHasher {
    pub fn seeded(seed: &[u8; 16]) -> Self { unreachable!() 



}
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RandomDefaultHasher(SipHasher13);

impl RandomDefaultHasher {
    #[inline]
    pub fn seeded(seed: &[u8; 16]) -> Self { unreachable!() 

}
}

impl Default for RandomDefaultHasher {
    #[inline]
    fn default() -> Self { unreachable!() 





















}
}

impl Hasher for RandomDefaultHasher {
    #[inline]
    fn finish(&self) -> u64 { unreachable!() 

}
    #[inline]
    fn write(&mut self, bytes: &[u8]) { unreachable!() 

}
    #[inline]
    fn write_u8(&mut self, i: u8) { unreachable!() 

}
    #[inline]
    fn write_u16(&mut self, i: u16) { unreachable!() 

}
    #[inline]
    fn write_u32(&mut self, i: u32) { unreachable!() 

}
    #[inline]
    fn write_u64(&mut self, i: u64) { unreachable!() 

}
    #[inline]
    fn write_u128(&mut self, i: u128) { unreachable!() 

}
    #[inline]
    fn write_usize(&mut self, i: usize) { unreachable!() 

}
    #[inline]
    fn write_i8(&mut self, i: i8) { unreachable!() 

}
    #[inline]
    fn write_i16(&mut self, i: i16) { unreachable!() 

}
    #[inline]
    fn write_i32(&mut self, i: i32) { unreachable!() 

}
    #[inline]
    fn write_i64(&mut self, i: i64) { unreachable!() 

}
    #[inline]
    fn write_i128(&mut self, i: i128) { unreachable!() 

}
    #[inline]
    fn write_isize(&mut self, i: isize) { unreachable!() 

}
}

#[cfg(test)]
mod test {
    use crate::hasher::RandomDefaultHasher;
    use core::hash::Hasher;
    use siphasher::sip::SipHasher13;

    fn hash_all(mut x: impl Hasher) -> u64 {
        x.write(&[1; 16]);
        x.write_u8(1);
        x.write_u16(1);
        x.write_u32(1);
        x.write_u64(1);
        x.write_u128(1);
        x.write_usize(1);
        x.write_i8(1);
        x.write_i16(1);
        x.write_i32(1);
        x.write_i64(1);
        x.write_i128(1);
        x.write_isize(1);
        x.finish()
    }

    #[test]
    fn test_hasher() {
        let h1 = RandomDefaultHasher::seeded(&[0; 16]);
        let h2 = SipHasher13::new_with_key(&[0; 16]);
        assert_eq!(hash_all(h1), hash_all(h2),);
    }

    #[test]
    fn test_random_default_hasher() {
        // two different instances of RandomDefaultHasher should have different seeds
        let h1 = RandomDefaultHasher::default();
        let h2 = RandomDefaultHasher::default();
        assert_ne!(h1.finish(), h2.finish());

        // same seed value should result in the same hash
        let h3 = RandomDefaultHasher::seeded(&[0; 16]);
        let h4 = RandomDefaultHasher::seeded(&[0; 16]);
        assert_eq!(h3.finish(), h4.finish());

        // different seed value should result in different hash
        let h5 = RandomDefaultHasher::seeded(&[1; 16]);
        let h6 = RandomDefaultHasher::seeded(&[2; 16]);
        assert_ne!(h5.finish(), h6.finish());
    }
}

#[derive(Clone, Copy)]
pub(crate) struct DoubleHasher {
    h1: u64,
    h2: u64,
}

impl DoubleHasher {
    /// The first two hashes of the value, h1 and h2.
    ///
    /// Subsequent hashes, h, are efficiently derived from these two using `next_hash`.
    ///
    /// This strategy is a modified version of <https://www.eecs.harvard.edu/~michaelm/postscripts/rsa2008.pdf>.
    #[inline]
    pub(crate) fn new(h1: u64) -> Self { unreachable!() 



}

    /// "Double hashing" produces a new hash efficiently from two orignal hashes.
    ///
    /// Modified from <https://www.eecs.harvard.edu/~michaelm/postscripts/rsa2008.pdf>.
    #[inline]
    pub(crate) fn next(&mut self) -> u64 { unreachable!() 


}
}
