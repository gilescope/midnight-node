use std::iter::{Extend, IntoIterator};

#[derive(Debug, Default)]
pub struct AnyQueryResult {
    #[doc(hidden)]
    pub rows_affected: u64,
    #[doc(hidden)]
    pub last_insert_id: Option<i64>,
}

impl AnyQueryResult {

}

impl Extend<AnyQueryResult> for AnyQueryResult {
    fn extend<T: IntoIterator<Item = AnyQueryResult>>(&mut self, iter: T) { unreachable!() 




}
}
