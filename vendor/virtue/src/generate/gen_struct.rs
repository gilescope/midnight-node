use super::{
    AttributeContainer, Field, FieldBuilder, Impl, ImplFor, Parent, Path, StreamBuilder,
    StringOrIdent,
};
use crate::parse::{Generic, Generics, Visibility};
use crate::prelude::{Ident, TokenStream};
use crate::Result;

/// Builder to generate a struct.
/// Defaults to a struct with named fields `struct <Name> { <field>: <ty>, ... }`
pub struct GenStruct<'a, P: Parent> {
    parent: &'a mut P,
    name: Ident,
    visibility: Visibility,
    generics: Option<Generics>,
    fields: Vec<Field>,
    derives: Vec<Path>,
    attributes: Vec<StreamBuilder>,
    additional: Vec<StreamBuilder>,
    struct_type: StructType,
}

impl<'a, P: Parent> GenStruct<'a, P> {
    



























}

impl<P: Parent> AttributeContainer for GenStruct<'_, P> {
    fn derives(&mut self) -> &mut Vec<Path> { unreachable!() 

}

    fn attributes(&mut self) -> &mut Vec<StreamBuilder> { unreachable!() 

}
}

impl<'a, P: Parent> Parent for GenStruct<'a, P> {
    fn append(&mut self, builder: StreamBuilder) { unreachable!() 

}

    fn name(&self) -> &Ident { unreachable!() 

}

    fn generics(&self) -> Option<&Generics> { unreachable!() 

}

    fn generic_constraints(&self) -> Option<&crate::parse::GenericConstraints> { unreachable!() 

}
}

impl<'a, P: Parent> Drop for GenStruct<'a, P> {
    fn drop(&mut self) { unreachable!() 



















































}
}

enum StructType {
    Named,
    Unnamed,
    Zst,
}
