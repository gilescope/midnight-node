use super::*;
use crate::executable;
use crate::schema;
use std::fmt;
use std::fmt::Display;

/// Builder pattern for GraphQL serialization configuration.
/// Implements [`Display`] and [`ToString`].
#[derive(Debug, Clone)]
pub struct Serialize<'a, T> {
    pub(crate) node: &'a T,
    pub(crate) config: Config<'a>,
}

#[derive(Debug, Clone)]
pub(crate) struct Config<'a> {
    indent_prefix: Option<&'a str>,
    initial_indent_level: usize,
}

pub(crate) struct State<'config, 'fmt, 'fmt2> {
    config: Config<'config>,
    indent_level: usize,
    output: &'fmt mut fmt::Formatter<'fmt2>,
    /// Have we not written anything yet?
    output_empty: bool,
}

impl<'a, T> Serialize<'a, T> {
    /// Enable indentation and line breaks.
    ///
    /// `prefix` is repeated at the start of each line by the number of indentation levels.
    /// The default is `"  "`, two spaces.
    pub fn indent_prefix(mut self, prefix: &'a str) -> Self { unreachable!() 


}

    /// Disable indentation and line breaks
    pub fn no_indent(mut self) -> Self { unreachable!() 


}

    pub fn initial_indent_level(mut self, initial_indent_level: usize) -> Self { unreachable!() 


}
}

impl Default for Config<'_> {
    fn default() -> Self { unreachable!() 




}
}

macro_rules! display {
    ($state: expr, $e: expr) => {
        fmt::Display::fmt(&$e, $state.output)
    };
    ($state: expr, $($tt: tt)+) => {
        display!($state, format_args!($($tt)+))
    };

}

impl State<'_, '_, '_> {
    pub(crate) fn write(&mut self, str: &str) -> fmt::Result { unreachable!() 


}

    pub(crate) fn indent(&mut self) -> fmt::Result { unreachable!() 


}

    pub(crate) fn indent_or_space(&mut self) -> fmt::Result { unreachable!() 


}

    pub(crate) fn dedent(&mut self) -> fmt::Result { unreachable!() 


}

    pub(crate) fn dedent_or_space(&mut self) -> fmt::Result { unreachable!() 


}

    pub(crate) fn new_line_or_space(&mut self) -> fmt::Result { unreachable!() 

}

    fn new_line_common(&mut self, space: bool) -> fmt::Result { unreachable!() 









}

    /// Panics if newlines are disabled
    fn require_new_line(&mut self) -> fmt::Result { unreachable!() 









}

    pub(crate) fn newlines_enabled(&self) -> bool { unreachable!() 

}

    pub(crate) fn on_single_line<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R { unreachable!() 




}
}

impl Document {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}
}

pub(crate) fn top_level<T>(
    state: &mut State,
    iter: impl IntoIterator<Item = T>,
    serialize_one: impl Fn(&mut State, T) -> fmt::Result,
) -> fmt::Result { unreachable!() 

















}

impl Definition {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



















}
}

impl OperationDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 
































}
}

impl FragmentDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 










}
}

impl DirectiveDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 
























}
}

fn serialize_arguments_definition(
    state: &mut State,
    arguments: &[Node<InputValueDefinition>],
) -> fmt::Result { unreachable!() 
















}

impl SchemaDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 













}
}

impl ScalarTypeDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 









}
}

impl ObjectTypeDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 










}
}

fn serialize_object_type_like(
    state: &mut State,
    name: &str,
    implements_interfaces: &[Name],
    directives: &DirectiveList,
    fields: &[Node<FieldDefinition>],
) -> Result<(), fmt::Error> { unreachable!() 
















}

impl InterfaceTypeDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 










}
}

impl UnionTypeDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 









}
}

fn serialize_union(
    state: &mut State,
    name: &str,
    directives: &DirectiveList,
    members: &[Name],
) -> fmt::Result { unreachable!() 











}

impl EnumTypeDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 

















}
}

impl InputObjectTypeDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 















}
}

impl SchemaExtension {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 














}
}

impl ScalarTypeExtension {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 




}
}

impl ObjectTypeExtension {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 








}
}

impl InterfaceTypeExtension {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 








}
}

impl UnionTypeExtension {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 







}
}

impl EnumTypeExtension {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 















}
}

impl InputObjectTypeExtension {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 













}
}

impl DirectiveList {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 





}
}

impl Directive {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 




}
}

impl VariableDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 















}
}

impl FieldDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 













}
}

impl InputValueDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 
















}
}

impl EnumValueDefinition {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 








}
}

impl Selection {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 





}
}

impl Field {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 





















}
}

impl FragmentSpread {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 







}
}

impl InlineFragment {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 














}
}

impl Value {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 























}
}

impl Argument {
    fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}
}

fn serialize_arguments(state: &mut State, arguments: &[Node<Argument>]) -> fmt::Result { unreachable!() 








}

/// Example output: `[a, b, c]` or
///
/// ```text
/// [
///     a,
///     b,
///     c,
/// ]
/// ```
fn comma_separated<T>(
    state: &mut State,
    open: &str,
    close: &str,
    values: &[T],
    serialize_one: impl Fn(&mut State, &T) -> fmt::Result,
) -> fmt::Result { unreachable!() 
















}

/// Example output: `{ a b c }` or
///
/// ```text
/// {
///     a
///     b
///     c
/// }
/// ```
pub(crate) fn curly_brackets_space_separated<T>(
    state: &mut State,
    values: &[T],
    serialize_one: impl Fn(&mut State, &T) -> fmt::Result,
) -> fmt::Result { unreachable!() 











}

fn serialize_string_value(state: &mut State, is_description: bool, mut str: &str) -> fmt::Result { unreachable!() 




























}

fn serialize_block_string(state: &mut State, contains_newline: bool, str: &str) -> fmt::Result { unreachable!() 







































}

/// Is it possible to create a serialization that, when fed through
/// [BlockStringValue](https://spec.graphql.org/October2021/#BlockStringValue()),
/// returns exactly `value`?
fn can_be_block_string(value: &str) -> bool { unreachable!() 







































}

fn serialize_description(state: &mut State, description: &Option<Node<str>>) -> fmt::Result { unreachable!() 






}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Named(name) => std::write!(f, "{name}"),
            Type::NonNullNamed(name) => std::write!(f, "{name}!"),
            Type::List(inner) => std::write!(f, "[{inner}]"),
            Type::NonNullList(inner) => std::write!(f, "[{inner}]!"),
        }
    }
}

impl fmt::Display for OperationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.name().fmt(f)
    }
}

impl fmt::Display for DirectiveLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.name().fmt(f)
    }
}

macro_rules! impl_display {
    ($($ty: path)+) => {
        $(
            /// Serialize to GraphQL syntax with the default configuration
            impl Display for $ty {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    self.serialize().fmt(f)
                }
            }

            /// Serialize to GraphQL syntax
            impl Display for Serialize<'_, $ty> {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    let mut state = State {
                        config: self.config.clone(),
                        indent_level: self.config.initial_indent_level,
                        output: f,
                        output_empty: true,
                    };
                    // Indent the first line.
                    // Subsequent lines will be indented when writing a line break.
                    if let Some(prefix) = state.config.indent_prefix {
                        for _ in 0..state.indent_level {
                            state.write(prefix)?;
                        }
                    }
                    self.node.serialize_impl(&mut state)
                }
            }
        )+
    }
}

impl_display! {
    Document
    Definition
    OperationDefinition
    FragmentDefinition
    DirectiveDefinition
    SchemaDefinition
    ScalarTypeDefinition
    ObjectTypeDefinition
    InterfaceTypeDefinition
    UnionTypeDefinition
    EnumTypeDefinition
    InputObjectTypeDefinition
    SchemaExtension
    ScalarTypeExtension
    ObjectTypeExtension
    InterfaceTypeExtension
    UnionTypeExtension
    EnumTypeExtension
    InputObjectTypeExtension
    DirectiveList
    Directive
    VariableDefinition
    FieldDefinition
    InputValueDefinition
    EnumValueDefinition
    Selection
    Field
    FragmentSpread
    InlineFragment
    Value
    crate::Schema
    crate::ExecutableDocument
    schema::DirectiveList
    schema::ExtendedType
    schema::ScalarType
    schema::ObjectType
    schema::InterfaceType
    schema::EnumType
    schema::UnionType
    schema::InputObjectType
    executable::Operation
    executable::Fragment
    executable::SelectionSet
    executable::Selection
    executable::Field
    executable::InlineFragment
    executable::FragmentSpread
    executable::FieldSet
}
