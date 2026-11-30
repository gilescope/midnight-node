use crate::serialization::utils::{check_len, check_len_indefinite};
use crate::*;

impl Serialize for VersionedBlock {
    fn serialize<'se, W: Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> { unreachable!() 



}
}

impl Deserialize for VersionedBlock {
    fn deserialize<R: BufRead + Seek>(raw: &mut Deserializer<R>) -> Result<Self, DeserializeError> { unreachable!() 






}
}
