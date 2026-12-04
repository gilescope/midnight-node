use crate::internals::respan::respan;
use proc_macro2::Span;
use quote::ToTokens;
use std::mem;
use syn::punctuated::Punctuated;
use syn::{
    Data, DeriveInput, Expr, ExprPath, Generics, Macro,
    Path, PathArguments, ReturnType, Type, TypeParamBound, TypePath,
};

pub fn replace_receiver(input: &mut DeriveInput) { unreachable!() 








}

struct ReplaceReceiver<'a>(&'a TypePath);

impl ReplaceReceiver<'_> {
    





    
























    














}

impl ReplaceReceiver<'_> {
    // `Self` -> `Receiver`

    // `Self::Assoc` -> `<Receiver>::Assoc`

    // `Self::method` -> `<Receiver>::method`

    // Everything below is simply traversing the syntax tree.











    fn visit_macro_mut(&mut self, _mac: &mut Macro) {}
}
