use std::iter::{Extend, IntoIterator};

#[derive(Debug, Default)]
pub struct AnyQueryResult {
    #[doc(hidden)]
    pub rows_affected: u64,
    #[doc(hidden)]
    pub last_insert_id: Option<i64>,
}

impl AnyQueryResult {
    pub fn rows_affected(&self) -> u64 { unreachable!() 

}

    pub fn last_insert_id(&self) -> Option<i64> { unreachable!() 

}
}

impl Extend<AnyQueryResult> for AnyQueryResult {
    fn extend<T: IntoIterator<Item = AnyQueryResult>>(&mut self, iter: T) { unreachable!() 




}
}
