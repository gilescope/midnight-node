use std::fmt;

use crate::common::Text;
use crate::format::{format_directives, Displayable, Formatter, Style};

use crate::schema::ast::*;

impl<'a, T> Document<'a, T>
where
    T: Text<'a>,
{
    /// Format a document according to style
    pub fn format(&self, style: &Style) -> String { unreachable!() 



}
}

fn to_string<T: Displayable>(v: &T) -> String { unreachable!() 




}

fn description(description: &Option<String>, f: &mut Formatter) { unreachable!() 





}

impl<'a, T> Displayable for Document<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 



}
}

impl<'a, T> Displayable for Definition<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 







}
}

impl<'a, T> Displayable for SchemaDefinition<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 
























}
}

impl<'a, T> Displayable for TypeDefinition<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 








}
}

impl<'a, T> Displayable for ScalarType<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 






}
}

impl<'a, T> Displayable for ScalarTypeExtension<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 





}
}

fn format_fields<'a, T>(fields: &[Field<'a, T>], f: &mut Formatter)
where
    T: Text<'a>,
{ unreachable!() 










}

impl<'a, T> Displayable for ObjectType<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 














}
}

impl<'a, T> Displayable for ObjectTypeExtension<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 













}
}

impl<'a, T> Displayable for InputValue<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 












}
}

fn format_arguments<'a, T>(arguments: &[InputValue<'a, T>], f: &mut Formatter)
where
    T: Text<'a>,
{ unreachable!() 









}

impl<'a, T> Displayable for Field<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 








}
}

impl<'a, T> Displayable for InterfaceType<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 














}
}

impl<'a, T> Displayable for InterfaceTypeExtension<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 













}
}

impl<'a, T> Displayable for UnionType<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 














}
}

impl<'a, T> Displayable for UnionTypeExtension<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 













}
}

impl<'a, T> Displayable for EnumType<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 






















}
}

impl<'a, T> Displayable for EnumTypeExtension<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 





















}
}

fn format_inputs<'a, T>(fields: &[InputValue<'a, T>], f: &mut Formatter)
where
    T: Text<'a>,
{ unreachable!() 












}

impl<'a, T> Displayable for InputObjectType<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 






}
}

impl<'a, T> Displayable for InputObjectTypeExtension<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 





}
}

impl<'a, T> Displayable for TypeExtension<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 








}
}

impl<'a, T> Displayable for DirectiveDefinition<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 





















}
}

impl_display!(
    'a
    Document,
    Definition,
    SchemaDefinition,
    TypeDefinition,
    TypeExtension,
    ScalarType,
    ScalarTypeExtension,
    ObjectType,
    ObjectTypeExtension,
    Field,
    InputValue,
    InterfaceType,
    InterfaceTypeExtension,
    UnionType,
    UnionTypeExtension,
    EnumType,
    EnumTypeExtension,
    InputObjectType,
    InputObjectTypeExtension,
    DirectiveDefinition,
);
