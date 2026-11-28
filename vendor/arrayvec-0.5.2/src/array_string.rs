use std::borrow::Borrow;
use std::cmp;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ptr;
use std::ops::{Deref, DerefMut};
use std::str;
use std::str::FromStr;
use std::str::Utf8Error;
use std::slice;

use crate::array::Array;
use crate::array::Index;
use crate::CapacityError;
use crate::char::encode_utf8;

#[cfg(feature="serde")]
use serde::{Serialize, Deserialize, Serializer, Deserializer};

use super::MaybeUninit as MaybeUninitCopy;

/// A string with a fixed capacity.
///
/// The `ArrayString` is a string backed by a fixed size array. It keeps track
/// of its length.
///
/// The string is a contiguous value that you can store directly on the stack
/// if needed.
#[derive(Copy)]
pub struct ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    xs: MaybeUninitCopy<A>,
    len: A::Index,
}

impl<A> Default for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    /// Return an empty `ArrayString`
    fn default() -> ArrayString<A> { unreachable!() 

}
}

impl<A> ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    /// Create a new empty `ArrayString`.
    ///
    /// Capacity is inferred from the type parameter.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    ///
    /// let mut string = ArrayString::<[_; 16]>::new();
    /// string.push_str("foo");
    /// assert_eq!(&string[..], "foo");
    /// assert_eq!(string.capacity(), 16);
    /// ```
    #[cfg(not(feature="unstable-const-fn"))]
    pub fn new() -> ArrayString<A> {
        unsafe {
            ArrayString {
                xs: MaybeUninitCopy::uninitialized(),
                len: Index::ZERO,
            }
        }
    }

    #[cfg(feature="unstable-const-fn")]
    pub const fn new() -> ArrayString<A> {
        unsafe {
            ArrayString {
                xs: MaybeUninitCopy::uninitialized(),
                len: Index::ZERO,
            }
        }
    }

    /// Return the length of the string.
    #[inline]
    pub fn len(&self) -> usize { self.len.to_usize() }

    /// Returns whether the string is empty.
    #[inline]
    pub fn is_empty(&self) -> bool { self.len() == 0 }

    /// Create a new `ArrayString` from a `str`.
    ///
    /// Capacity is inferred from the type parameter.
    ///
    /// **Errors** if the backing array is not large enough to fit the string.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    ///
    /// let mut string = ArrayString::<[_; 3]>::from("foo").unwrap();
    /// assert_eq!(&string[..], "foo");
    /// assert_eq!(string.len(), 3);
    /// assert_eq!(string.capacity(), 3);
    /// ```
    pub fn from(s: &str) -> Result<Self, CapacityError<&str>> { unreachable!() 



}

    /// Create a new `ArrayString` from a byte string literal.
    ///
    /// **Errors** if the byte string literal is not valid UTF-8.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    ///
    /// let string = ArrayString::from_byte_string(b"hello world").unwrap();
    /// ```
    pub fn from_byte_string(b: &A) -> Result<Self, Utf8Error> { unreachable!() 






}

    /// Return the capacity of the `ArrayString`.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    ///
    /// let string = ArrayString::<[_; 3]>::new();
    /// assert_eq!(string.capacity(), 3);
    /// ```
    #[inline(always)]
    pub fn capacity(&self) -> usize { A::CAPACITY }

    /// Return if the `ArrayString` is completely filled.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    ///
    /// let mut string = ArrayString::<[_; 1]>::new();
    /// assert!(!string.is_full());
    /// string.push_str("A");
    /// assert!(string.is_full());
    /// ```
    pub fn is_full(&self) -> bool { self.len() == self.capacity() }

    /// Adds the given char to the end of the string.
    ///
    /// ***Panics*** if the backing array is not large enough to fit the additional char.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    ///
    /// let mut string = ArrayString::<[_; 2]>::new();
    ///
    /// string.push('a');
    /// string.push('b');
    ///
    /// assert_eq!(&string[..], "ab");
    /// ```
    pub fn push(&mut self, c: char) { unreachable!() 

}

    /// Adds the given char to the end of the string.
    ///
    /// Returns `Ok` if the push succeeds.
    ///
    /// **Errors** if the backing array is not large enough to fit the additional char.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    ///
    /// let mut string = ArrayString::<[_; 2]>::new();
    ///
    /// string.try_push('a').unwrap();
    /// string.try_push('b').unwrap();
    /// let overflow = string.try_push('c');
    ///
    /// assert_eq!(&string[..], "ab");
    /// assert_eq!(overflow.unwrap_err().element(), 'c');
    /// ```
    pub fn try_push(&mut self, c: char) -> Result<(), CapacityError<char>> { unreachable!() 












}

    /// Adds the given string slice to the end of the string.
    ///
    /// ***Panics*** if the backing array is not large enough to fit the string.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    ///
    /// let mut string = ArrayString::<[_; 2]>::new();
    ///
    /// string.push_str("a");
    /// string.push_str("d");
    ///
    /// assert_eq!(&string[..], "ad");
    /// ```
    pub fn push_str(&mut self, s: &str) { unreachable!() 

}

    /// Adds the given string slice to the end of the string.
    ///
    /// Returns `Ok` if the push succeeds.
    ///
    /// **Errors** if the backing array is not large enough to fit the string.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    ///
    /// let mut string = ArrayString::<[_; 2]>::new();
    ///
    /// string.try_push_str("a").unwrap();
    /// let overflow1 = string.try_push_str("bc");
    /// string.try_push_str("d").unwrap();
    /// let overflow2 = string.try_push_str("ef");
    ///
    /// assert_eq!(&string[..], "ad");
    /// assert_eq!(overflow1.unwrap_err().element(), "bc");
    /// assert_eq!(overflow2.unwrap_err().element(), "ef");
    /// ```
    pub fn try_push_str<'a>(&mut self, s: &'a str) -> Result<(), CapacityError<&'a str>> {
        if s.len() > self.capacity() - self.len() {
            return Err(CapacityError::new(s));
        }
        unsafe {
            let dst = self.xs.ptr_mut().add(self.len());
            let src = s.as_ptr();
            ptr::copy_nonoverlapping(src, dst, s.len());
            let newl = self.len() + s.len();
            self.set_len(newl);
        }
        Ok(())
    }

    /// Removes the last character from the string and returns it.
    ///
    /// Returns `None` if this `ArrayString` is empty.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    /// 
    /// let mut s = ArrayString::<[_; 3]>::from("foo").unwrap();
    ///
    /// assert_eq!(s.pop(), Some('o'));
    /// assert_eq!(s.pop(), Some('o'));
    /// assert_eq!(s.pop(), Some('f'));
    ///
    /// assert_eq!(s.pop(), None);
    /// ```
    pub fn pop(&mut self) -> Option<char> { unreachable!() 









}

    /// Shortens this `ArrayString` to the specified length.
    ///
    /// If `new_len` is greater than the string’s current length, this has no
    /// effect.
    ///
    /// ***Panics*** if `new_len` does not lie on a `char` boundary.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    ///
    /// let mut string = ArrayString::<[_; 6]>::from("foobar").unwrap();
    /// string.truncate(3);
    /// assert_eq!(&string[..], "foo");
    /// string.truncate(4);
    /// assert_eq!(&string[..], "foo");
    /// ```
    pub fn truncate(&mut self, new_len: usize) { unreachable!() 










}

    /// Removes a `char` from this `ArrayString` at a byte position and returns it.
    ///
    /// This is an `O(n)` operation, as it requires copying every element in the
    /// array.
    ///
    /// ***Panics*** if `idx` is larger than or equal to the `ArrayString`’s length,
    /// or if it does not lie on a `char` boundary.
    ///
    /// ```
    /// use arrayvec::ArrayString;
    /// 
    /// let mut s = ArrayString::<[_; 3]>::from("foo").unwrap();
    ///
    /// assert_eq!(s.remove(0), 'f');
    /// assert_eq!(s.remove(1), 'o');
    /// assert_eq!(s.remove(0), 'o');
    /// ```
    pub fn remove(&mut self, idx: usize) -> char { unreachable!() 














}

    /// Make the string empty.
    pub fn clear(&mut self) { unreachable!() 



}

    /// Set the strings’s length.
    ///
    /// This function is `unsafe` because it changes the notion of the
    /// number of “valid” bytes in the string. Use with care.
    ///
    /// This method uses *debug assertions* to check the validity of `length`
    /// and may use other debug assertions.
    pub unsafe fn set_len(&mut self, length: usize) {
        debug_assert!(length <= self.capacity());
        self.len = Index::from(length);
    }

    /// Return a string slice of the whole `ArrayString`.
    pub fn as_str(&self) -> &str { unreachable!() 

}
}

impl<A> Deref for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    type Target = str;
    #[inline]
    fn deref(&self) -> &str {
        unsafe {
            let sl = slice::from_raw_parts(self.xs.ptr(), self.len.to_usize());
            str::from_utf8_unchecked(sl)
        }
    }
}

impl<A> DerefMut for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    #[inline]
    fn deref_mut(&mut self) -> &mut str { unreachable!() 




}
}

impl<A> PartialEq for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn eq(&self, rhs: &Self) -> bool { unreachable!() 

}
}

impl<A> PartialEq<str> for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn eq(&self, rhs: &str) -> bool { unreachable!() 

}
}

impl<A> PartialEq<ArrayString<A>> for str
    where A: Array<Item=u8> + Copy
{
    fn eq(&self, rhs: &ArrayString<A>) -> bool { unreachable!() 

}
}

impl<A> Eq for ArrayString<A> 
    where A: Array<Item=u8> + Copy
{ }

impl<A> Hash for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn hash<H: Hasher>(&self, h: &mut H) { unreachable!() 

}
}

impl<A> Borrow<str> for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn borrow(&self) -> &str { self }
}

impl<A> AsRef<str> for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn as_ref(&self) -> &str { self }
}

impl<A> fmt::Debug for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { (**self).fmt(f) }
}

impl<A> fmt::Display for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { (**self).fmt(f) }
}

/// `Write` appends written data to the end of the string.
impl<A> fmt::Write for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn write_char(&mut self, c: char) -> fmt::Result { unreachable!() 

}

    fn write_str(&mut self, s: &str) -> fmt::Result { unreachable!() 

}
}

impl<A> Clone for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn clone(&self) -> ArrayString<A> {
        *self
    }
    fn clone_from(&mut self, rhs: &Self) { unreachable!() 



}
}

impl<A> PartialOrd for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn partial_cmp(&self, rhs: &Self) -> Option<cmp::Ordering> { unreachable!() 

}
    fn lt(&self, rhs: &Self) -> bool { **self < **rhs }
    fn le(&self, rhs: &Self) -> bool { **self <= **rhs }
    fn gt(&self, rhs: &Self) -> bool { **self > **rhs }
    fn ge(&self, rhs: &Self) -> bool { **self >= **rhs }
}

impl<A> PartialOrd<str> for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn partial_cmp(&self, rhs: &str) -> Option<cmp::Ordering> { unreachable!() 

}
    fn lt(&self, rhs: &str) -> bool { &**self < rhs }
    fn le(&self, rhs: &str) -> bool { &**self <= rhs }
    fn gt(&self, rhs: &str) -> bool { &**self > rhs }
    fn ge(&self, rhs: &str) -> bool { &**self >= rhs }
}

impl<A> PartialOrd<ArrayString<A>> for str
    where A: Array<Item=u8> + Copy
{
    fn partial_cmp(&self, rhs: &ArrayString<A>) -> Option<cmp::Ordering> { unreachable!() 

}
    fn lt(&self, rhs: &ArrayString<A>) -> bool { self < &**rhs }
    fn le(&self, rhs: &ArrayString<A>) -> bool { self <= &**rhs }
    fn gt(&self, rhs: &ArrayString<A>) -> bool { self > &**rhs }
    fn ge(&self, rhs: &ArrayString<A>) -> bool { self >= &**rhs }
}

impl<A> Ord for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn cmp(&self, rhs: &Self) -> cmp::Ordering { unreachable!() 

}
}

impl<A> FromStr for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    type Err = CapacityError;

    fn from_str(s: &str) -> Result<Self, Self::Err> { unreachable!() 

}
}

#[cfg(feature="serde")]
/// Requires crate feature `"serde"`
impl<A> Serialize for ArrayString<A>
    where A: Array<Item=u8> + Copy
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where S: Serializer
    { unreachable!() 

}
}

#[cfg(feature="serde")]
/// Requires crate feature `"serde"`
impl<'de, A> Deserialize<'de> for ArrayString<A> 
    where A: Array<Item=u8> + Copy
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where D: Deserializer<'de>
    { unreachable!() 




























}
}
