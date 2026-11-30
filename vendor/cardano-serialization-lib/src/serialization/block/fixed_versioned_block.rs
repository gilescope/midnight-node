use crate::serialization::utils::{check_len, check_len_indefinite};
use crate::*;

impl Deserialize for FixedVersionedBlock {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> { unreachable!() 









}
}
