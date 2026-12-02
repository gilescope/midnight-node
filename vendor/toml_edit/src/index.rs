use std::ops;

use crate::DocumentMut;
use crate::key::Key;
use crate::{InlineTable, Item, Table, Value, value};

// copied from
// https://github.com/serde-rs/json/blob/master/src/value/index.rs

pub trait Index: crate::private::Sealed {
    #[doc(hidden)]
    fn index<'v>(&self, val: &'v Item) -> Option<&'v Item>;
    #[doc(hidden)]
    fn index_mut<'v>(&self, val: &'v mut Item) -> Option<&'v mut Item>;
}

impl Index for usize {
    fn index<'v>(&self, v: &'v Item) -> Option<&'v Item> { unreachable!() 





}
    fn index_mut<'v>(&self, v: &'v mut Item) -> Option<&'v mut Item> { unreachable!() 





}
}

impl Index for str {
    fn index<'v>(&self, v: &'v Item) -> Option<&'v Item> {
        match *v {
            Item::Table(ref t) => t.get(self),
            Item::Value(ref v) => v
                .as_inline_table()
                .and_then(|t| t.items.get(self))
                .and_then(|value| if !value.is_none() { Some(value) } else { None }),
            _ => None,
        }
    }
    fn index_mut<'v>(&self, v: &'v mut Item) -> Option<&'v mut Item> { unreachable!() 












}
}

impl Index for String {
    fn index<'v>(&self, v: &'v Item) -> Option<&'v Item> { unreachable!() 

}
    fn index_mut<'v>(&self, v: &'v mut Item) -> Option<&'v mut Item> { unreachable!() 

}
}

impl<T: ?Sized> Index for &T
where
    T: Index,
{
    fn index<'v>(&self, v: &'v Item) -> Option<&'v Item> {
        (**self).index(v)
    }
    fn index_mut<'v>(&self, v: &'v mut Item) -> Option<&'v mut Item> { unreachable!() 

}
}

impl<I> ops::Index<I> for Item
where
    I: Index,
{
    type Output = Self;

    fn index(&self, index: I) -> &Self { unreachable!() 

}
}

impl<I> ops::IndexMut<I> for Item
where
    I: Index,
{
    fn index_mut(&mut self, index: I) -> &mut Self { unreachable!() 

}
}

impl<'s> ops::Index<&'s str> for Table {
    type Output = Item;

    fn index(&self, key: &'s str) -> &Item { unreachable!() 

}
}

impl<'s> ops::IndexMut<&'s str> for Table {
    fn index_mut(&mut self, key: &'s str) -> &mut Item { unreachable!() 

}
}

impl<'s> ops::Index<&'s str> for InlineTable {
    type Output = Value;

    fn index(&self, key: &'s str) -> &Value { unreachable!() 

}
}

impl<'s> ops::IndexMut<&'s str> for InlineTable {
    fn index_mut(&mut self, key: &'s str) -> &mut Value { unreachable!() 

}
}

impl<'s> ops::Index<&'s str> for DocumentMut {
    type Output = Item;

    fn index(&self, key: &'s str) -> &Item { unreachable!() 

}
}

impl<'s> ops::IndexMut<&'s str> for DocumentMut {
    fn index_mut(&mut self, key: &'s str) -> &mut Item { unreachable!() 

}
}
