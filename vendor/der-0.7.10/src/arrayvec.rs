//! Array-backed append-only vector type.
// TODO(tarcieri): use `core` impl of `ArrayVec`
// See: https://github.com/rust-lang/rfcs/pull/2990

use crate::{ErrorKind, Result};

/// Array-backed append-only vector type.
#[derive(Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
pub(crate) struct ArrayVec<T, const N: usize> {
    /// Elements of the set.
    elements: [Option<T>; N],

    /// Last populated element.
    length: usize,
}

impl<T, const N: usize> ArrayVec<T, N> {
    /// Create a new [`ArrayVec`].
    pub fn new() -> Self { unreachable!() 




}

    /// Push an item into this [`ArrayVec`].
    pub fn push(&mut self, item: T) -> Result<()> { unreachable!() 








}

    /// Get an element from this [`ArrayVec`].
    pub fn get(&self, index: usize) -> Option<&T> { unreachable!() 




}

    /// Iterate over the elements in this [`ArrayVec`].
    pub fn iter(&self) -> Iter<'_, T> { unreachable!() 

}

    /// Is this [`ArrayVec`] empty?
    pub fn is_empty(&self) -> bool { unreachable!() 

}

    /// Get the number of elements in this [`ArrayVec`].
    pub fn len(&self) -> usize { unreachable!() 

}

    /// Get the last item from this [`ArrayVec`].
    pub fn last(&self) -> Option<&T> { unreachable!() 

}

    /// Extract the inner array.
    pub fn into_array(self) -> [Option<T>; N] { unreachable!() 

}
}

impl<T, const N: usize> AsRef<[Option<T>]> for ArrayVec<T, N> {
    fn as_ref(&self) -> &[Option<T>] { unreachable!() 

}
}

impl<T, const N: usize> AsMut<[Option<T>]> for ArrayVec<T, N> {
    fn as_mut(&mut self) -> &mut [Option<T>] { unreachable!() 

}
}

impl<T, const N: usize> Default for ArrayVec<T, N> {
    fn default() -> Self { unreachable!() 

}
}

/// Iterator over the elements of an [`ArrayVec`].
#[derive(Clone, Debug)]
pub struct Iter<'a, T> {
    /// Decoder which iterates over the elements of the message.
    elements: &'a [Option<T>],

    /// Position within the iterator.
    position: usize,
}

impl<'a, T> Iter<'a, T> {
    pub(crate) fn new(elements: &'a [Option<T>]) -> Self { unreachable!() 




}
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> { unreachable!() 







}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 


}
}

impl<'a, T> ExactSizeIterator for Iter<'a, T> {}

#[cfg(test)]
mod tests {
    use super::ArrayVec;
    use crate::ErrorKind;

    #[test]
    fn add() {
        let mut vec = ArrayVec::<u8, 3>::new();
        vec.push(1).unwrap();
        vec.push(2).unwrap();
        vec.push(3).unwrap();

        assert_eq!(vec.push(4).err().unwrap(), ErrorKind::Overlength.into());
        assert_eq!(vec.len(), 3);
    }
}
