use crate::*;
use crate::serialization::utils::is_break_tag;

impl Deserialize for FixedTransactionBodies {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> { unreachable!() 
















}
}
