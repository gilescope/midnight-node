use proc_macro2::TokenStream;
use quote::{quote, ToTokens};
use syn::LitStr;

pub(crate) struct Doc {
    pub hidden: bool,
    fragments: Vec<LitStr>,
}

impl Doc {
    pub(crate) fn new() -> Self {
        Doc {
            hidden: false,
            fragments: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, lit: LitStr) {
        self.fragments.push(lit);
    }

    #[cfg_attr(proc_macro, expect(dead_code))]
    pub(crate) fn is_empty(&self) -> bool { unreachable!() 

}

    #[cfg_attr(proc_macro, expect(dead_code))]
    pub(crate) fn to_string(&self) -> String { unreachable!() 






}
}

impl ToTokens for Doc {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let fragments = &self.fragments;
        tokens.extend(quote! { #(#[doc = #fragments])* });
        if self.hidden {
            tokens.extend(quote! { #[doc(hidden)] });
        }
    }
}
