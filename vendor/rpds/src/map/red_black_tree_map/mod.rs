use super::entry::Entry;
use archery::{ArcTK, RcK, SharedPointer, SharedPointerKind};
use core::borrow::Borrow;
use core::cmp::Ordering;
use core::fmt::Display;
use core::hash::{Hash, Hasher};
use core::iter::FromIterator;
use core::marker::PhantomData;
use core::ops::{Index, RangeBounds, RangeFull};

// TODO Use impl trait instead of this when available.
pub type Iter<'a, K, V, P> =
    core::iter::Map<IterPtr<'a, K, V, P>, fn(&'a SharedPointer<Entry<K, V>, P>) -> (&'a K, &'a V)>;
pub type IterKeys<'a, K, V, P> = core::iter::Map<Iter<'a, K, V, P>, fn((&'a K, &V)) -> &'a K>;
pub type IterValues<'a, K, V, P> = core::iter::Map<Iter<'a, K, V, P>, fn((&K, &'a V)) -> &'a V>;
pub type RangeIter<'a, K, V, RB, Q, P> = core::iter::Map<
    RangeIterPtr<'a, K, V, RB, Q, P>,
    fn(&'a SharedPointer<Entry<K, V>, P>) -> (&'a K, &'a V),
>;

/// Creates a [`RedBlackTreeMap`](crate::RedBlackTreeMap) containing the given arguments:
///
/// ```
/// # use rpds::*;
/// #
/// let m = RedBlackTreeMap::new()
///     .insert(1, "one")
///     .insert(2, "two")
///     .insert(3, "three");
///
/// assert_eq!(rbt_map![1 => "one", 2 => "two", 3 => "three"], m);
/// ```
#[macro_export]
macro_rules! rbt_map {
    ($($k:expr => $v:expr),*) => {
        {
            #[allow(unused_mut)]
            let mut m = $crate::RedBlackTreeMap::new();
            $(
                m.insert_mut($k, $v);
            )*
            m
        }
    };
}

/// Creates a [`RedBlackTreeMap`](crate::RedBlackTreeMap) that implements `Sync`, containing the
/// given arguments:
///
/// ```
/// # use rpds::*;
/// #
/// let m = RedBlackTreeMap::new_sync()
///     .insert(1, "one")
///     .insert(2, "two")
///     .insert(3, "three");
///
/// assert_eq!(rbt_map_sync![1 => "one", 2 => "two", 3 => "three"], m);
/// ```
#[macro_export]
macro_rules! rbt_map_sync {
    ($($k:expr => $v:expr),*) => {
        {
            #[allow(unused_mut)]
            let mut m = $crate::RedBlackTreeMap::new_sync();
            $(
                m.insert_mut($k, $v);
            )*
            m
        }
    };
}

/// A persistent map with structural sharing.  This implementation uses a
/// [red-black tree](https://en.wikipedia.org/wiki/Red-Black_tree).
///
/// # Complexity
///
/// Let *n* be the number of elements in the map.
///
/// ## Temporal complexity
///
/// | Operation                  | Average   | Worst case  |
/// |:-------------------------- | ---------:| -----------:|
/// | `new()`                    |      Θ(1) |        Θ(1) |
/// | `insert()`                 | Θ(log(n)) |   Θ(log(n)) |
/// | `remove()`                 | Θ(log(n)) |   Θ(log(n)) |
/// | `get()`                    | Θ(log(n)) |   Θ(log(n)) |
/// | `contains_key()`           | Θ(log(n)) |   Θ(log(n)) |
/// | `size()`                   |      Θ(1) |        Θ(1) |
/// | `clone()`                  |      Θ(1) |        Θ(1) |
/// | iterator creation          | Θ(log(n)) |   Θ(log(n)) |
/// | iterator step              |      Θ(1) |   Θ(log(n)) |
/// | iterator full              |      Θ(n) |        Θ(n) |
///
/// # Implementation details
///
/// This implementation uses a [red-black tree](https://en.wikipedia.org/wiki/Red-Black_tree) as
/// described in "Purely Functional Data Structures" by Chris Okasaki, page 27.  Deletion is
/// implemented according to the paper "Red-Black Trees with Types" by Stefan Kahrs
/// ([reference implementation](https://www.cs.kent.ac.uk/people/staff/smk/redblack/Untyped.hs))
#[derive(Debug)]
pub struct RedBlackTreeMap<K, V, P = RcK>
where
    P: SharedPointerKind,
{
    root: Option<SharedPointer<Node<K, V, P>, P>>,
    size: usize,
}

pub type RedBlackTreeMapSync<K, V> = RedBlackTreeMap<K, V, ArcTK>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Color {
    Red,
    Black,
}

#[derive(Debug)]
struct Node<K, V, P>
where
    P: SharedPointerKind,
{
    entry: SharedPointer<Entry<K, V>, P>,
    color: Color,
    left: Option<SharedPointer<Node<K, V, P>, P>>,
    right: Option<SharedPointer<Node<K, V, P>, P>>,
}

impl<K, V, P> Clone for Node<K, V, P>
where
    P: SharedPointerKind,
{
    fn clone(&self) -> Node<K, V, P> { unreachable!() 






}
}

impl<K, V, P> Node<K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
{
    fn new_red(entry: Entry<K, V>) -> Node<K, V, P> { unreachable!() 

}

    fn new_black(entry: Entry<K, V>) -> Node<K, V, P> { unreachable!() 

}

    fn borrow(node: Option<&SharedPointer<Node<K, V, P>, P>>) -> Option<&Node<K, V, P>> { unreachable!() 

}

    fn left_color(&self) -> Option<Color> { unreachable!() 

}

    fn right_color(&self) -> Option<Color> { unreachable!() 

}

    fn get<Q: ?Sized>(&self, key: &Q) -> Option<&Entry<K, V>>
    where
        K: Borrow<Q>,
        Q: Ord,
    { unreachable!() 





}

    fn first(&self) -> &Entry<K, V> { unreachable!() 




}

    fn last(&self) -> &Entry<K, V> { unreachable!() 




}

    /// Balances an unbalanced node.  This is a function is described in "Purely Functional
    /// Data Structures" by Chris Okasaki, page 27.
    ///
    /// The transformation is done as the figure below shows.
    ///
    /// ```text
    ///                                                                    ╭────────────────────╮
    ///                                                                    │  ┌───┐             │
    ///                                                                    │  │   │ Red node    │
    ///                                                                    │  └───┘             │
    ///            ┏━━━┓                                                   │                    │
    ///            ┃ z ┃                                                   │  ┏━━━┓             │
    ///            ┗━━━┛                                                   │  ┃   ┃ Black node  │
    ///             ╱ ╲                                                    │  ┗━━━┛             │
    ///        ┌───┐   d                                                   ╰────────────────────╯
    ///        │ y │                      Case 1
    ///        └───┘           ╭──────────────────────────────────────────────────╮
    ///         ╱ ╲            ╰────────────────────────────────────────────────╮ │
    ///     ┌───┐  c                                                            │ │
    ///     │ x │                                                               │ │
    ///     └───┘                                                               │ │
    ///      ╱ ╲                                                                │ │
    ///     a   b                                                               │ │
    ///                                                                         │ │
    ///                                                                         │ │
    ///                                                                         │ │
    ///            ┏━━━┓                                                        │ │
    ///            ┃ z ┃                                                        │ │
    ///            ┗━━━┛                                                        │ │
    ///             ╱ ╲                                                         │ │
    ///        ┌───┐   d                  Case 2                                │ │
    ///        │ x │           ╭─────────────────────────────╲                  │ │
    ///        └───┘           ╰────────────────────────────╲ ╲                 ╲ ╱
    ///         ╱ ╲                                          ╲ ╲
    ///        a  ┌───┐                                       ╲ ╲
    ///           │ y │                                        ╲ ╲             ┌───┐
    ///           └───┘                                         ╲ ╲            │ y │
    ///            ╱ ╲                                           ╲  │          └───┘
    ///           b   c                                          ───┘           ╱ ╲
    ///                                                                        ╱   ╲
    ///                                                                   ┏━━━┓     ┏━━━┓
    ///                                                                   ┃ x ┃     ┃ z ┃
    ///            ┏━━━┓                                                  ┗━━━┛     ┗━━━┛
    ///            ┃ x ┃                                         ───┐      ╱ ╲       ╱ ╲
    ///            ┗━━━┛                                         ╱  │     ╱   ╲     ╱   ╲
    ///             ╱ ╲                                         ╱ ╱      a     b   c     d
    ///            a  ┌───┐                                    ╱ ╱
    ///               │ z │                                   ╱ ╱
    ///               └───┘               Case 3             ╱ ╱                ╱ ╲
    ///                ╱ ╲     ╭────────────────────────────╱ ╱                 │ │
    ///            ┌───┐  d    ╰─────────────────────────────╱                  │ │
    ///            │ y │                                                        │ │
    ///            └───┘                                                        │ │
    ///             ╱ ╲                                                         │ │
    ///            b   c                                                        │ │
    ///                                                                         │ │
    ///                                                                         │ │
    ///                                                                         │ │
    ///            ┏━━━┓                                                        │ │
    ///            ┃ x ┃                                                        │ │
    ///            ┗━━━┛                                                        │ │
    ///             ╱ ╲                                                         │ │
    ///            a  ┌───┐               Case 4                                │ │
    ///               │ y │    ╭────────────────────────────────────────────────┘ │
    ///               └───┘    ╰──────────────────────────────────────────────────┘
    ///                ╱ ╲
    ///               b  ┌───┐
    ///                  │ z │
    ///                  └───┘
    ///                   ╱ ╲
    ///                  c   d
    /// ```
    fn balance(&mut self) { unreachable!() 





































































































}

    /// Inserts the entry and returns whether the key is new.
    fn insert(root: &mut Option<SharedPointer<Node<K, V, P>, P>>, key: K, value: V) -> bool { unreachable!() 

























































}

    /// Returns `false` if node has no children to merge.
    fn remove_fuse(
        node: &mut Node<K, V, P>,
        left: Option<SharedPointer<Node<K, V, P>, P>>,
        right: Option<SharedPointer<Node<K, V, P>, P>>,
    ) -> bool { unreachable!() 











































































































}

    fn remove_balance(&mut self) { unreachable!() 














}

    fn remove_balance_left(&mut self) { unreachable!() 
















































}

    fn remove_balance_right(&mut self) { unreachable!() 
















































}

    /// Returns `true` if the key was present.
    ///
    /// If the node becomes empty `*root` will be set to `None`.
    fn remove<Q: ?Sized>(root: &mut Option<SharedPointer<Node<K, V, P>, P>>, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Ord,
    { unreachable!() 

















































































}
}

impl<K, V, P> Node<K, V, P>
where
    K: Ord + Clone,
    V: Clone,
    P: SharedPointerKind,
{
    fn get_mut<Q: ?Sized>(&mut self, key: &Q) -> Option<&mut Entry<K, V>>
    where
        K: Borrow<Q>,
        Q: Ord,
    { unreachable!() 









}
}

impl<K, V> RedBlackTreeMapSync<K, V>
where
    K: Ord,
{
    #[must_use]
    pub fn new_sync() -> RedBlackTreeMapSync<K, V> { unreachable!() 

}
}

impl<K, V> RedBlackTreeMap<K, V>
where
    K: Ord,
{
    #[must_use]
    pub fn new() -> RedBlackTreeMap<K, V> { unreachable!() 

}
}

impl<K, V, P> RedBlackTreeMap<K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
{
    #[must_use]
    pub fn new_with_ptr_kind() -> RedBlackTreeMap<K, V, P> { unreachable!() 

}

    #[must_use]
    pub fn get<Q: ?Sized>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Ord,
    { unreachable!() 

}

    #[must_use]
    pub fn get_key_value<Q: ?Sized>(&self, key: &Q) -> Option<(&K, &V)>
    where
        K: Borrow<Q>,
        Q: Ord,
    { unreachable!() 

}

    #[must_use]
    pub fn first(&self) -> Option<(&K, &V)> { unreachable!() 

}

    #[must_use]
    pub fn last(&self) -> Option<(&K, &V)> { unreachable!() 

}

    #[must_use]
    pub fn insert(&self, key: K, value: V) -> RedBlackTreeMap<K, V, P> { unreachable!() 





}

    pub fn insert_mut(&mut self, key: K, value: V) { unreachable!() 





}

    #[must_use]
    pub fn remove<Q: ?Sized>(&self, key: &Q) -> RedBlackTreeMap<K, V, P>
    where
        K: Borrow<Q>,
        Q: Ord,
    { unreachable!() 








}

    pub fn remove_mut<Q: ?Sized>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Ord,
    { unreachable!() 










}

    #[must_use]
    pub fn contains_key<Q: ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Ord,
    { unreachable!() 

}

    /// Test whether the two maps refer to the same content in memory.
    ///
    /// This would return true if you’re comparing a map to itself,
    /// or if you’re comparing a map to a fresh clone of itself.
    pub fn ptr_eq<PO: SharedPointerKind>(&self, other: &RedBlackTreeMap<K, V, PO>) -> bool { unreachable!() 










}

    #[must_use]
    #[inline]
    pub fn size(&self) -> usize { unreachable!() 

}

    #[must_use]
    #[inline]
    pub fn is_empty(&self) -> bool { unreachable!() 

}

    pub fn iter(&self) -> Iter<'_, K, V, P> { unreachable!() 

}

    #[must_use]
    fn iter_ptr(&self) -> IterPtr<'_, K, V, P> { unreachable!() 

}

    pub fn keys(&self) -> IterKeys<'_, K, V, P> { unreachable!() 

}

    pub fn values(&self) -> IterValues<'_, K, V, P> { unreachable!() 

}

    pub fn range<Q, RB>(&self, range: RB) -> RangeIter<'_, K, V, RB, Q, P>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
        RB: RangeBounds<Q>,
    { unreachable!() 
















}
}

impl<K, V, P> RedBlackTreeMap<K, V, P>
where
    K: Ord + Clone,
    V: Clone,
    P: SharedPointerKind,
{
    pub fn get_mut<Q: ?Sized>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Ord,
    { unreachable!() 





}
}

impl<K, Q: ?Sized, V, P> Index<&Q> for RedBlackTreeMap<K, V, P>
where
    K: Ord + Borrow<Q>,
    Q: Ord,
    P: SharedPointerKind,
{
    type Output = V;

    fn index(&self, key: &Q) -> &V { unreachable!() 

}
}

impl<K, V, P> Clone for RedBlackTreeMap<K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
{
    fn clone(&self) -> RedBlackTreeMap<K, V, P> { unreachable!() 

}
}

impl<K, V, P> Default for RedBlackTreeMap<K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
{
    fn default() -> RedBlackTreeMap<K, V, P> { unreachable!() 

}
}

impl<K, V: PartialEq, P, PO> PartialEq<RedBlackTreeMap<K, V, PO>> for RedBlackTreeMap<K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
    PO: SharedPointerKind,
{
    fn eq(&self, other: &RedBlackTreeMap<K, V, PO>) -> bool { unreachable!() 





}
}

impl<K, V: Eq, P> Eq for RedBlackTreeMap<K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
{
}

impl<K: Ord, V: PartialOrd, P, PO> PartialOrd<RedBlackTreeMap<K, V, PO>>
    for RedBlackTreeMap<K, V, P>
where
    P: SharedPointerKind,
    PO: SharedPointerKind,
{
    fn partial_cmp(&self, other: &RedBlackTreeMap<K, V, PO>) -> Option<Ordering> { unreachable!() 

}
}

impl<K: Ord, V: Ord, P> Ord for RedBlackTreeMap<K, V, P>
where
    P: SharedPointerKind,
{
    fn cmp(&self, other: &RedBlackTreeMap<K, V, P>) -> Ordering { unreachable!() 

}
}

impl<K: Hash, V: Hash, P: SharedPointerKind> Hash for RedBlackTreeMap<K, V, P>
where
    K: Ord,
{
    fn hash<H: Hasher>(&self, state: &mut H) { unreachable!() 








}
}

impl<K, V, P> Display for RedBlackTreeMap<K, V, P>
where
    K: Ord + Display,
    V: Display,
    P: SharedPointerKind,
{
    fn fmt(&self, fmt: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { unreachable!() 















}
}

impl<'a, K, V, P> IntoIterator for &'a RedBlackTreeMap<K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
{
    type Item = (&'a K, &'a V);
    type IntoIter = Iter<'a, K, V, P>;

    fn into_iter(self) -> Iter<'a, K, V, P> { unreachable!() 

}
}

// TODO This can be improved to create a perfectly balanced tree.
impl<K, V, P> FromIterator<(K, V)> for RedBlackTreeMap<K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
{
    fn from_iter<I: IntoIterator<Item = (K, V)>>(into_iter: I) -> RedBlackTreeMap<K, V, P> { unreachable!() 







}
}

mod iter_utils {
    use super::{Entry, Node, RedBlackTreeMap};
    use alloc::vec::Vec;
    use archery::{SharedPointer, SharedPointerKind};
    use core::borrow::Borrow;
    use core::ops::Bound;

    // This is a stack for navigating through the tree. It can be used to go either forwards or
    // backwards: you choose the direction at construction time, and then every call to `advance`
    // goes in that direction.
    #[derive(Debug)]
    pub struct IterStack<'a, K, V, P>
    where
        P: SharedPointerKind,
    {
        // The invariant maintained by `stack` depends on whether we are moving forwards or backwards.
        // In either case, the current node is at the top of the stack. If we are moving forwards, the
        // rest of the stack consists of those ancestors of the current node that contain the current
        // node in their left subtree. In other words, the keys in the stack increase as we go from the
        // top of the stack to the bottom.
        stack: Vec<&'a Node<K, V, P>>,
        backwards: bool,
    }

    impl<'a, K, V, P> IterStack<'a, K, V, P>
    where
        K: Ord,
        P: SharedPointerKind,
    {
        pub fn new<Q>(
            map: &'a RedBlackTreeMap<K, V, P>,
            start_bound: Bound<&Q>,
            end_bound: Bound<&Q>,
            backwards: bool,
        ) -> IterStack<'a, K, V, P>
        where
            K: Borrow<Q>,
            Q: Ord + ?Sized,
        { unreachable!() 











}

        fn clear_if_finished<Q>(&mut self, start_bound: Bound<&Q>, end_bound: Bound<&Q>)
        where
            K: Borrow<Q>,
            Q: Ord + ?Sized,
        { unreachable!() 





















}

        #[inline]
        pub fn current(&self) -> Option<&'a SharedPointer<Entry<K, V>, P>> { unreachable!() 

}

        fn dig<Q>(&mut self)
        where
            K: Borrow<Q>,
            Q: Ord + ?Sized,
        { unreachable!() 









}

        fn dig_towards<Q>(
            &mut self,
            node: &'a Node<K, V, P>,
            start_bound: Bound<&Q>,
            end_bound: Bound<&Q>,
        ) where
            K: Borrow<Q>,
            Q: Ord + ?Sized,
        { unreachable!() 






























}

        pub fn advance<Q>(&mut self, start_bound: Bound<&Q>, end_bound: Bound<&Q>)
        where
            K: Borrow<Q>,
            Q: Ord + ?Sized,
        { unreachable!() 










}
    }

    pub fn lg_floor(size: usize) -> usize { unreachable!() 





}

    pub fn conservative_height(size: usize) -> usize { unreachable!() 

}
}

#[derive(Debug)]
pub struct IterPtr<'a, K, V, P>
where
    P: SharedPointerKind,
{
    range_iter: RangeIterPtr<'a, K, V, RangeFull, K, P>,

    // Number of elements left in the iterator.
    size: usize,
}

impl<K, V, P> IterPtr<'_, K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
{
    fn new(map: &RedBlackTreeMap<K, V, P>) -> IterPtr<'_, K, V, P> { unreachable!() 

}
}

impl<'a, K, V, P> Iterator for IterPtr<'a, K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
{
    type Item = &'a SharedPointer<Entry<K, V>, P>;

    fn next(&mut self) -> Option<&'a SharedPointer<Entry<K, V>, P>> { unreachable!() 






}

    fn size_hint(&self) -> (usize, Option<usize>) { unreachable!() 

}
}

impl<'a, K, V, P> DoubleEndedIterator for IterPtr<'a, K, V, P>
where
    K: Ord,
    P: SharedPointerKind,
{
    fn next_back(&mut self) -> Option<&'a SharedPointer<Entry<K, V>, P>> { unreachable!() 






}
}

impl<K: Ord, V, P> ExactSizeIterator for IterPtr<'_, K, V, P> where P: SharedPointerKind {}

#[derive(Debug)]
pub struct RangeIterPtr<'a, K, V, RB, Q: ?Sized, P>
where
    P: SharedPointerKind,
{
    map: &'a RedBlackTreeMap<K, V, P>,

    stack_forward: Option<iter_utils::IterStack<'a, K, V, P>>,
    stack_backward: Option<iter_utils::IterStack<'a, K, V, P>>,

    range: RB,
    _q: PhantomData<Q>,
}

impl<'a, K, V, Q, RB, P> RangeIterPtr<'a, K, V, RB, Q, P>
where
    K: Ord + Borrow<Q>,
    Q: Ord + ?Sized,
    RB: RangeBounds<Q>,
    P: SharedPointerKind,
{
    fn new(map: &'a RedBlackTreeMap<K, V, P>, range: RB) -> RangeIterPtr<'a, K, V, RB, Q, P> { unreachable!() 

}

    fn init_if_needed(&mut self, backwards: bool) { unreachable!() 













}

    fn is_remaining_range_empty(&self) -> bool { unreachable!() 









}

    fn current_forward(&self) -> Option<&'a SharedPointer<Entry<K, V>, P>> { unreachable!() 




}

    fn advance_forward(&mut self) { unreachable!() 




}

    fn current_backward(&self) -> Option<&'a SharedPointer<Entry<K, V>, P>> { unreachable!() 




}

    fn advance_backward(&mut self) { unreachable!() 




}
}

impl<'a, K, V, RB, Q, P> Iterator for RangeIterPtr<'a, K, V, RB, Q, P>
where
    K: Ord + Borrow<Q>,
    Q: Ord + ?Sized,
    RB: RangeBounds<Q>,
    P: SharedPointerKind,
{
    type Item = &'a SharedPointer<Entry<K, V>, P>;

    fn next(&mut self) -> Option<Self::Item> { unreachable!() 







}
}

impl<'a, K, V, RB, Q, P> DoubleEndedIterator for RangeIterPtr<'a, K, V, RB, Q, P>
where
    K: Ord + Borrow<Q>,
    Q: Ord + ?Sized,
    RB: RangeBounds<Q>,
    P: SharedPointerKind,
{
    fn next_back(&mut self) -> Option<&'a SharedPointer<Entry<K, V>, P>> { unreachable!() 







}
}

#[cfg(feature = "serde")]
pub mod serde {
    use super::*;
    use ::serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
    use ::serde::ser::{Serialize, Serializer};
    use core::fmt;
    use core::marker::PhantomData;

    impl<K, V, P> Serialize for RedBlackTreeMap<K, V, P>
    where
        K: Ord + Serialize,
        V: Serialize,
        P: SharedPointerKind,
    {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> { unreachable!() 

}
    }

    impl<'de, K, V, P> Deserialize<'de> for RedBlackTreeMap<K, V, P>
    where
        K: Ord + Deserialize<'de>,
        V: Deserialize<'de>,
        P: SharedPointerKind,
    {
        fn deserialize<D: Deserializer<'de>>(
            deserializer: D,
        ) -> Result<RedBlackTreeMap<K, V, P>, D::Error> { unreachable!() 




}
    }

    struct RedBlackTreeMapVisitor<K, V, P>
    where
        P: SharedPointerKind,
    {
        _phantom_entry: PhantomData<(K, V)>,
        _phantom_p: PhantomData<P>,
    }

    impl<'de, K, V, P> Visitor<'de> for RedBlackTreeMapVisitor<K, V, P>
    where
        K: Ord + Deserialize<'de>,
        V: Deserialize<'de>,
        P: SharedPointerKind,
    {
        type Value = RedBlackTreeMap<K, V, P>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result { unreachable!() 

}

        fn visit_map<A>(self, mut map: A) -> Result<RedBlackTreeMap<K, V, P>, A::Error>
        where
            A: MapAccess<'de>,
        { unreachable!() 







}
    }
}

#[cfg(test)]
mod test;
