use super::{Parent, StreamBuilder};
use crate::{
    parse::Visibility,
    prelude::Ident
,
};

/// Builder for generating a module with its contents.
pub struct GenerateMod<'a, P: Parent> {
    parent: &'a mut P,
    name: Ident,
    uses: Vec<StreamBuilder>,
    vis: Visibility,
    content: StreamBuilder,
}

impl<'a, P: Parent> GenerateMod<'a, P> {
    













}

impl<'a, P: Parent> Drop for GenerateMod<'a, P> {
    fn drop(&mut self) { unreachable!() 

















}
}

