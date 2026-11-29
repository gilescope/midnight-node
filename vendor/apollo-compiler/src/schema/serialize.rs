use super::*;
use crate::ast::serialize::top_level;
use crate::ast::serialize::State;
use crate::ast::OperationType;
use std::fmt;

impl Schema {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}

    

















}

impl Node<SchemaDefinition> {
    







































































}

impl ExtendedType {
    












    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 








}
}

impl ScalarType {
    















    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}
}

impl ObjectType {
    



















    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}
}

impl InterfaceType {
    





















    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}
}

impl UnionType {
    

















    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}
}

impl EnumType {
    

















    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}
}

impl InputObjectType {
    



















    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}
}

fn components<'a, T: 'a>(
    components: impl IntoIterator<Item = &'a Component<T>>,
    ext: Option<&ExtensionId>,
) -> Vec<Node<T>> { unreachable!() 





}

fn names(names: &IndexSet<ComponentName>, ext: Option<&ExtensionId>) -> Vec<Name> { unreachable!() 





}

impl DirectiveList {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 





}
}
