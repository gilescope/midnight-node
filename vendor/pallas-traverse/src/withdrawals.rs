use pallas_primitives::alonzo;

use crate::MultiEraWithdrawals;

impl MultiEraWithdrawals<'_> {
    pub fn as_alonzo(&self) -> Option<&alonzo::Withdrawals> { unreachable!() 




}

    pub fn is_empty(&self) -> bool { unreachable!() 




}

    pub fn collect<'a, T>(&'a self) -> T
    where
        T: FromIterator<(&'a [u8], u64)>,
    { unreachable!() 








}
}
