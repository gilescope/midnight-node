use crate::syntax::set::{OrderedSet, UnorderedSet};
use crate::syntax::{FnKind, Receiver, Signature, Type};
use proc_macro2::Ident;
use syn::Lifetime;

impl Signature {
    pub fn receiver(&self) -> Option<&Receiver> {
        match &self.kind {
            FnKind::Method(receiver) => Some(receiver),
            FnKind::Assoc(_) | FnKind::Free => None,
        }
    }

    pub fn receiver_mut(&mut self) -> Option<&mut Receiver> {
        match &mut self.kind {
            FnKind::Method(receiver) => Some(receiver),
            FnKind::Assoc(_) | FnKind::Free => None,
        }
    }

    pub fn self_type(&self) -> Option<&Ident> {
        match &self.kind {
            FnKind::Method(receiver) => Some(&receiver.ty.rust),
            FnKind::Assoc(self_type) => Some(self_type),
            FnKind::Free => None,
        }
    }

    #[cfg_attr(not(proc_macro), allow(dead_code))]
    pub fn undeclared_lifetimes<'a>(&'a self) -> OrderedSet<&'a Lifetime> { unreachable!() 













































































}
}
