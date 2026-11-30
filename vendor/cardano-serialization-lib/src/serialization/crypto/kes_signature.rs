use cbor_event::de::Deserializer;
use cbor_event::se::Serializer;
use crate::{DeserializeError, DeserializeFailure, KESSignature};
use crate::protocol_types::Deserialize;

impl cbor_event::se::Serialize for KESSignature {
    fn serialize<'se, W: std::io::Write>(
        &self,
        serializer: &'se mut Serializer<W>,
    ) -> cbor_event::Result<&'se mut Serializer<W>> { unreachable!() 

}
}

impl Deserialize for KESSignature {
    fn deserialize<R: std::io::BufRead>(
        raw: &mut Deserializer<R>,
    ) -> Result<Self, DeserializeError> { unreachable!() 













}
}