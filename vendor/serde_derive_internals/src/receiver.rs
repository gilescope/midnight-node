use crate::internals::respan::respan;
use proc_macro2::Span;
use quote::ToTokens;
use std::mem;
use syn::punctuated::Punctuated;
use syn::{
    parse_quote, Data, DeriveInput, Expr, ExprPath, GenericArgument, GenericParam, Generics, Macro,
    Path, PathArguments, QSelf, ReturnType, Token, Type, TypeParamBound, TypePath, WherePredicate,
};

pub fn replace_receiver(input: &mut DeriveInput) { unreachable!() 








}

struct ReplaceReceiver<'a>(&'a TypePath);

impl ReplaceReceiver<'_> {
    fn self_ty(&self, span: Span) -> TypePath { unreachable!() 



}

    fn self_to_qself(&self, qself: &mut Option<QSelf>, path: &mut Path) { unreachable!() 






















}

    fn self_to_expr_path(&self, path: &mut Path) { unreachable!() 













}
}

impl ReplaceReceiver<'_> {
    // `Self` -> `Receiver`
    fn visit_type_mut(&mut self, ty: &mut Type) { unreachable!() 












}

    // `Self::Assoc` -> `<Receiver>::Assoc`
    fn visit_type_path_mut(&mut self, ty: &mut TypePath) { unreachable!() 




}

    // `Self::method` -> `<Receiver>::method`
    fn visit_expr_path_mut(&mut self, expr: &mut ExprPath) { unreachable!() 




}

    // Everything below is simply traversing the syntax tree.

    fn visit_type_mut_impl(&mut self, ty: &mut Type) { unreachable!() 












































}

    fn visit_type_path_mut_impl(&mut self, ty: &mut TypePath) { unreachable!() 




}

    fn visit_expr_path_mut_impl(&mut self, expr: &mut ExprPath) { unreachable!() 




}

    fn visit_path_mut(&mut self, path: &mut Path) { unreachable!() 



}

    fn visit_path_arguments_mut(&mut self, arguments: &mut PathArguments) { unreachable!() 























}

    fn visit_return_type_mut(&mut self, return_type: &mut ReturnType) { unreachable!() 




}

    fn visit_type_param_bound_mut(&mut self, bound: &mut TypeParamBound) { unreachable!() 






}

    fn visit_generics_mut(&mut self, generics: &mut Generics) { unreachable!() 

























}

    fn visit_data_mut(&mut self, data: &mut Data) { unreachable!() 















}

    fn visit_expr_mut(&mut self, expr: &mut Expr) { unreachable!() 

























}

    fn visit_macro_mut(&mut self, _mac: &mut Macro) {}
}
