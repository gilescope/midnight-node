use std::fmt;

use crate::format::{format_directives, Displayable, Formatter, Style};

use crate::query::ast::*;

impl<'a, T: Text<'a>> Document<'a, T>
where
    T: Text<'a>,
{
    /// Format a document according to style
    pub fn format(&self, style: &Style) -> String { unreachable!() 



}
}

fn to_string<T: Displayable>(v: &T) -> String { unreachable!() 




}

impl<'a, T: Text<'a>> Displayable for Document<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 



}
}

impl<'a, T: Text<'a>> Displayable for Definition<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 




}
}

impl<'a, T: Text<'a>> Displayable for OperationDefinition<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 






}
}

impl<'a, T: Text<'a>> Displayable for FragmentDefinition<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 













}
}

impl<'a, T: Text<'a>> Displayable for SelectionSet<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 







}
}

impl<'a, T: Text<'a>> Displayable for Selection<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 





}
}

fn format_arguments<'a, T: Text<'a>>(arguments: &[(T::Value, Value<'a, T>)], f: &mut Formatter)
where
    T: Text<'a>,
{ unreachable!() 















}

impl<'a, T: Text<'a>> Displayable for Field<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 


















}
}

impl<'a, T: Text<'a>> Displayable for Query<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 























}
}

impl<'a, T: Text<'a>> Displayable for Mutation<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 























}
}

impl<'a, T: Text<'a>> Displayable for Subscription<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 





















}
}

impl<'a, T: Text<'a>> Displayable for VariableDefinition<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 








}
}

impl<'a, T: Text<'a>> Displayable for Type<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 












}
}

impl<'a, T: Text<'a>> Displayable for Value<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 










































}
}

impl<'a, T: Text<'a>> Displayable for InlineFragment<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 













}
}

impl<'a, T: Text<'a>> Displayable for TypeCondition<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 






}
}

impl<'a, T: Text<'a>> Displayable for FragmentSpread<'a, T>
where
    T: Text<'a>,
{
    fn display(&self, f: &mut Formatter) { unreachable!() 





}
}

impl<'a, T: Text<'a>> Displayable for Directive<'a, T>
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
    OperationDefinition,
    FragmentDefinition,
    SelectionSet,
    Field,
    Query,
    Mutation,
    Subscription,
    VariableDefinition,
    Type,
    Value,
    InlineFragment,
    TypeCondition,
    FragmentSpread,
    Directive,
);
