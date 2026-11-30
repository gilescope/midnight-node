use crate::*;
use crate::serialization::utils::{deserilized_with_orig_bytes};

impl Deserialize for FixedTransactionBody {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> { unreachable!() 










}
}
