use super::{
    Field, Parent, Path, StreamBuilder
,
};
use crate::parse::{Generics, Visibility};
use crate::prelude::Ident;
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



impl<'a, P: Parent> Drop for GenStruct<'a, P> {
    fn drop(&mut self) { unreachable!() 



















































}
}

enum StructType {
    Named,
    Unnamed,
    Zst,
}
