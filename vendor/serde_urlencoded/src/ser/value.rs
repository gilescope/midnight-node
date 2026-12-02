use crate::ser::part::{PartSerializer, Sink};
use crate::ser::Error;
use form_urlencoded::Serializer as UrlEncodedSerializer;
use form_urlencoded::Target as UrlEncodedTarget;
use serde::ser::Serialize;
use std::str;

pub struct ValueSink<'input, 'key, 'target, Target>
where
    Target: UrlEncodedTarget,
{
    urlencoder: &'target mut UrlEncodedSerializer<'input, Target>,
    key: &'key str,
}

impl<'input, 'key, 'target, Target> ValueSink<'input, 'key, 'target, Target>
where
    Target: 'target + UrlEncodedTarget,
{
    pub fn new(
        urlencoder: &'target mut UrlEncodedSerializer<'input, Target>,
        key: &'key str,
    ) -> Self { unreachable!() 

}
}

impl<'input, 'key, 'target, Target> Sink
    for ValueSink<'input, 'key, 'target, Target>
where
    Target: 'target + UrlEncodedTarget,
{
    type Ok = ();

    fn serialize_str(self, value: &str) -> Result<(), Error> { unreachable!() 


}

    fn serialize_static_str(self, value: &'static str) -> Result<(), Error> { unreachable!() 

}

    fn serialize_string(self, value: String) -> Result<(), Error> { unreachable!() 

}

    fn serialize_none(self) -> Result<Self::Ok, Error> { unreachable!() 

}

    fn serialize_some<T: ?Sized + Serialize>(
        self,
        value: &T,
    ) -> Result<Self::Ok, Error> { unreachable!() 

}

    fn unsupported(self) -> Error { unreachable!() 

}
}
