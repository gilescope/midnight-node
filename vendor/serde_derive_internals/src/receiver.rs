use crate::internals::respan::respan;
use proc_macro2::Span;
use quote::ToTokens;
use std::mem;
use syn::punctuated::Punctuated;
use syn::{
    DeriveInput, Macro
, TypePath,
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











    
}
