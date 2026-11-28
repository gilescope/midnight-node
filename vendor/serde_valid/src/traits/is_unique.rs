use itertools::Itertools;

pub trait IsUnique {
    fn is_unique(&self) -> bool;
}

impl<T> IsUnique for [T]
where
    T: std::cmp::Eq + std::hash::Hash,
{
    fn is_unique(&self) -> bool { unreachable!() 









}
}
