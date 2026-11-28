use syn::Field;

use crate::Result;

/// Creates an instance by parsing an individual field and its attributes.
pub trait FromField: Sized {
    fn from_field(field: &Field) -> Result<Self>;
}

impl FromField for () {
    fn from_field(_: &Field) -> Result<Self> { unreachable!() 

}
}

impl FromField for Field {
    fn from_field(field: &Field) -> Result<Self> { unreachable!() 

}
}

impl FromField for syn::Type {
    fn from_field(field: &Field) -> Result<Self> { unreachable!() 

}
}

impl FromField for syn::Visibility {
    fn from_field(field: &Field) -> Result<Self> { unreachable!() 

}
}

impl FromField for Vec<syn::Attribute> {
    fn from_field(field: &Field) -> Result<Self> { unreachable!() 

}
}
