use pallas_crypto::hash::Hash;
use pallas_primitives::alonzo;

use crate::MultiEraSigners;

impl Default for MultiEraSigners<'_> {
    fn default() -> Self { unreachable!() 

}
}

impl MultiEraSigners<'_> {
    pub fn as_alonzo(&self) -> Option<&alonzo::RequiredSigners> { unreachable!() 




}

    pub fn is_empty(&self) -> bool { unreachable!() 




}

    pub fn collect<'a, T>(&'a self) -> T
    where
        T: FromIterator<&'a Hash<28>>,
    { unreachable!() 





}
}
