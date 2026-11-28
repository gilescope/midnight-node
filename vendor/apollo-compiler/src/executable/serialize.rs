use super::*;
use crate::ast::serialize::curly_brackets_space_separated;
use crate::ast::serialize::State;
use std::fmt;

impl ExecutableDocument {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}

    pub(crate) fn to_ast(&self) -> ast::Document { unreachable!() 











}
}

impl Operation {
    fn to_ast(&self, location: Option<SourceSpan>) -> ast::Definition { unreachable!() 








}

    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 

}
}

impl Fragment {
    fn to_ast(&self, location: Option<SourceSpan>) -> ast::Definition { unreachable!() 







}

    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 

}
}

impl SelectionSet {
    pub(crate) fn to_ast(&self) -> Vec<ast::Selection> { unreachable!() 




}

    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 



}
}

impl Selection {
    pub(crate) fn to_ast(&self) -> ast::Selection { unreachable!() 









}

    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 

}
}

impl Field {
    pub(crate) fn to_ast(&self) -> ast::Field { unreachable!() 







}

    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 

}
}

impl InlineFragment {
    pub(crate) fn to_ast(&self) -> ast::InlineFragment { unreachable!() 





}

    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 

}
}

impl FragmentSpread {
    pub(crate) fn to_ast(&self) -> ast::FragmentSpread { unreachable!() 




}

    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 

}
}

impl FieldSet {
    pub(crate) fn serialize_impl(&self, state: &mut State) -> fmt::Result { unreachable!() 








}
}
