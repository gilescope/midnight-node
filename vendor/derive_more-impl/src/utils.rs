#![cfg_attr(
    not(all(feature = "add", feature = "mul")),
    allow(dead_code, unused_mut)
)]

use proc_macro2::TokenStream;
use quote::{format_ident, quote, ToTokens};
use syn::{
    parse_quote, punctuated::Punctuated, spanned::Spanned, Attribute, Data,
    DeriveInput, Error, Field, Fields, FieldsNamed, FieldsUnnamed, GenericParam,
    Generics, Ident, Index, Result, Token, Type, TypeGenerics, TypeParamBound, Variant,
    WhereClause,
};

#[cfg(any(
    feature = "add",
    feature = "add_assign",
    feature = "as_ref",
    feature = "debug",
    feature = "display",
    feature = "eq",
    feature = "from",
    feature = "from_str",
    feature = "into",
    feature = "mul",
    feature = "mul_assign",
    feature = "try_from",
    feature = "try_into",
))]
pub(crate) use self::either::Either;
#[cfg(any(feature = "from", feature = "into"))]
pub(crate) use self::fields_ext::FieldsExt;
#[cfg(any(
    feature = "add",
    feature = "add_assign",
    feature = "as_ref",
    feature = "eq",
    feature = "from_str",
    feature = "mul",
    feature = "mul_assign",
))]
pub(crate) use self::generics_search::GenericsSearch;
#[cfg(any(
    feature = "add",
    feature = "add_assign",
    feature = "as_ref",
    feature = "debug",
    feature = "display",
    feature = "eq",
    feature = "from",
    feature = "from_str",
    feature = "into",
    feature = "mul",
    feature = "mul_assign",
    feature = "try_from",
    feature = "try_into",
))]
pub(crate) use self::spanning::Spanning;

#[derive(Clone, Copy, Default)]
pub struct DeterministicState;

impl std::hash::BuildHasher for DeterministicState {
    type Hasher = std::collections::hash_map::DefaultHasher;

    fn build_hasher(&self) -> Self::Hasher { unreachable!() 

}
}

pub type HashMap<K, V> = std::collections::HashMap<K, V, DeterministicState>;
pub type HashSet<K> = std::collections::HashSet<K, DeterministicState>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum RefType {
    No,
    Ref,
    Mut,
}

impl RefType {
    pub fn lifetime(self) -> TokenStream { unreachable!() 




}

    pub fn reference(self) -> TokenStream { unreachable!() 





}

    pub fn mutability(self) -> TokenStream { unreachable!() 




}

    pub fn pattern_ref(self) -> TokenStream { unreachable!() 





}

    pub fn reference_with_lifetime(self) -> TokenStream { unreachable!() 






}

    pub fn is_ref(self) -> bool { unreachable!() 

}

    pub fn from_attr_name(name: &str) -> Self { unreachable!() 






}
}

pub fn numbered_vars(count: usize, prefix: &str) -> Vec<Ident> { unreachable!() 

}

pub fn field_idents<'a>(fields: &'a [&'a Field]) -> Vec<&'a Ident> { unreachable!() 








}

pub fn get_field_types_iter<'a>(
    fields: &'a [&'a Field],
) -> Box<dyn Iterator<Item = &'a Type> + 'a> { unreachable!() 

}

pub fn get_field_types<'a>(fields: &'a [&'a Field]) -> Vec<&'a Type> { unreachable!() 

}

pub fn add_extra_type_param_bound_op_output<'a>(
    generics: &'a Generics,
    trait_ident: &'a Ident,
) -> Generics { unreachable!() 










}

pub fn add_extra_ty_param_bound<'a>(
    generics: &'a Generics,
    bound: &'a TokenStream,
) -> Generics { unreachable!() 







}

pub fn add_extra_generic_param(
    generics: &Generics,
    generic_param: TokenStream,
) -> Generics { unreachable!() 





}

pub fn add_extra_generic_type_param(
    generics: &Generics,
    generic_param: TokenStream,
) -> Generics { unreachable!() 















}

pub fn add_extra_where_clauses(
    generics: &Generics,
    type_where_clauses: TokenStream,
) -> Generics { unreachable!() 








}

pub fn add_where_clauses_for_new_ident<'a>(
    generics: &'a Generics,
    fields: &[&'a Field],
    type_ident: &Ident,
    type_where_clauses: TokenStream,
    sized: bool,
) -> Generics { unreachable!() 










}

pub fn unnamed_to_vec(fields: &FieldsUnnamed) -> Vec<&Field> { unreachable!() 

}

pub fn named_to_vec(fields: &FieldsNamed) -> Vec<&Field> { unreachable!() 

}

pub(crate) fn panic_one_field(trait_name: &str, trait_attr: &str) -> ! { unreachable!() 




}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DeriveType {
    Unnamed,
    Named,
    Enum,
}

pub struct State<'input> {
    pub input: &'input DeriveInput,
    pub trait_name: &'static str,
    pub method_ident: Ident,
    pub trait_path: TokenStream,
    pub trait_path_params: Vec<TokenStream>,
    pub trait_attr: String,
    pub derive_type: DeriveType,
    pub fields: Vec<&'input Field>,
    pub variants: Vec<&'input Variant>,
    pub variant_states: Vec<State<'input>>,
    pub variant: Option<&'input Variant>,
    pub generics: Generics,
    pub default_info: FullMetaInfo,
    full_meta_infos: Vec<FullMetaInfo>,
}

#[derive(Default, Clone)]
pub struct AttrParams {
    pub enum_: Vec<&'static str>,
    pub variant: Vec<&'static str>,
    pub struct_: Vec<&'static str>,
    pub field: Vec<&'static str>,
}

impl AttrParams {
    pub fn new(params: Vec<&'static str>) -> AttrParams { unreachable!() 






}
}

impl<'input> State<'input> {
    pub fn new<'arg_input>(
        input: &'arg_input DeriveInput,
        trait_name: &'static str,
        trait_attr: String,
    ) -> Result<State<'arg_input>> { unreachable!() 

}

    pub fn with_field_ignore<'arg_input>(
        input: &'arg_input DeriveInput,
        trait_name: &'static str,
        trait_attr: String,
    ) -> Result<State<'arg_input>> { unreachable!() 







}

    pub fn with_field_ignore_and_forward<'arg_input>(
        input: &'arg_input DeriveInput,
        trait_name: &'static str,
        trait_attr: String,
    ) -> Result<State<'arg_input>> { unreachable!() 







}

    pub fn with_field_ignore_and_refs<'arg_input>(
        input: &'arg_input DeriveInput,
        trait_name: &'static str,
        trait_attr: String,
    ) -> Result<State<'arg_input>> { unreachable!() 







}

    pub fn with_attr_params<'arg_input>(
        input: &'arg_input DeriveInput,
        trait_name: &'static str,
        trait_attr: String,
        allowed_attr_params: AttrParams,
    ) -> Result<State<'arg_input>> { unreachable!() 

}

    fn new_impl<'arg_input>(
        input: &'arg_input DeriveInput,
        trait_name: &'static str,
        trait_attr: String,
        allowed_attr_params: AttrParams,
        add_type_bound: bool,
    ) -> Result<State<'arg_input>> { unreachable!() 



































































































































}

    pub fn from_variant<'arg_input>(
        input: &'arg_input DeriveInput,
        trait_name: &'static str,
        trait_attr: String,
        allowed_attr_params: AttrParams,
        variant: &'arg_input Variant,
        default_info: FullMetaInfo,
    ) -> Result<State<'arg_input>> { unreachable!() 



























































}
    pub fn add_trait_path_type_param(&mut self, param: TokenStream) { unreachable!() 

}

    pub fn assert_single_enabled_field<'state>(
        &'state self,
    ) -> SingleFieldData<'input, 'state> { unreachable!() 


















}

    pub fn enabled_fields_data<'state>(&'state self) -> MultiFieldData<'input, 'state> { unreachable!() 


















































}

    pub fn enabled_variant_data<'state>(
        &'state self,
    ) -> MultiVariantData<'input, 'state> { unreachable!() 









}

    fn enabled_variants(&self) -> Vec<&'input Variant> { unreachable!() 






}

    fn enabled_variant_states(&self) -> Vec<&State<'input>> { unreachable!() 






}

    pub fn enabled_fields(&self) -> Vec<&'input Field> { unreachable!() 






}

    fn field_idents(&self) -> Vec<TokenStream> { unreachable!() 
















}

    fn enabled_fields_idents(&self) -> Vec<TokenStream> { unreachable!() 






}

    fn enabled_fields_indexes(&self) -> Vec<usize> { unreachable!() 







}
    fn enabled_infos(&self) -> Vec<FullMetaInfo> { unreachable!() 





}
}

#[derive(Clone)]
pub struct SingleFieldData<'input, 'state> {
    pub input_type: &'input Ident,
    pub field: &'input Field,
    pub field_type: &'input Type,
    pub member: TokenStream,
    pub info: FullMetaInfo,
    pub trait_path: &'state TokenStream,
    pub trait_path_with_params: TokenStream,
    pub casted_trait: TokenStream,
    pub ty_generics: TypeGenerics<'state>,
}

#[derive(Clone)]
pub struct MultiFieldData<'input, 'state> {
    pub input_type: &'input Ident,
    pub variant_type: TokenStream,
    pub variant_name: Option<&'input Ident>,
    pub variant_info: FullMetaInfo,
    pub fields: Vec<&'input Field>,
    pub field_types: Vec<&'input Type>,
    pub field_idents: Vec<TokenStream>,
    pub field_indexes: Vec<usize>,
    pub members: Vec<TokenStream>,
    pub infos: Vec<FullMetaInfo>,
    pub method_ident: &'state Ident,
    pub trait_path: &'state TokenStream,
    pub trait_path_with_params: TokenStream,
    pub casted_traits: Vec<TokenStream>,
    pub ty_generics: TypeGenerics<'state>,
    pub state: &'state State<'input>,
}

pub struct MultiVariantData<'input, 'state> {
    pub variants: Vec<&'input Variant>,
    pub variant_states: Vec<&'state State<'input>>,
    pub infos: Vec<FullMetaInfo>,
}

impl MultiFieldData<'_, '_> {
    pub fn initializer<T: ToTokens>(&self, initializers: &[T]) -> TokenStream { unreachable!() 










}
    pub fn matcher<T: ToTokens>(
        &self,
        indexes: &[usize],
        bindings: &[T],
    ) -> TokenStream { unreachable!() 













}
}

fn get_meta_info(
    trait_attr: &str,
    attrs: &[Attribute],
    allowed_attr_params: &[&str],
) -> Result<MetaInfo> { unreachable!() 



























































}

fn parse_punctuated_nested_meta(
    info: &mut MetaInfo,
    meta: &Punctuated<polyfill::Meta, Token![,]>,
    allowed_attr_params: &[&str],
    wrapper_name: Option<&str>,
) -> Result<()> { unreachable!() 
































































































































































}

// TODO: Remove this eventually, once all macros migrate to
//       custom typed attributes parsing.
/// Polyfill for [`syn`] 1.x AST.
pub(crate) mod polyfill {
    use proc_macro2::TokenStream;
    use quote::ToTokens;
    use syn::{
        ext::IdentExt as _,
        parse::{Parse, ParseStream, Parser},
        token, Token,
    };

    #[derive(Clone)]
    pub(crate) enum PathOrKeyword {
        Path(syn::Path),
        Keyword(syn::Ident),
    }

    impl Parse for PathOrKeyword {
        fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
            if input.fork().parse::<syn::Path>().is_ok() {
                return input.parse().map(Self::Path);
            }
            syn::Ident::parse_any(input).map(Self::Keyword)
        }
    }

    impl ToTokens for PathOrKeyword {
        fn to_tokens(&self, tokens: &mut TokenStream) {
            match self {
                Self::Path(p) => p.to_tokens(tokens),
                Self::Keyword(i) => i.to_tokens(tokens),
            }
        }
    }

    impl PathOrKeyword {
        pub(crate) fn is_ident<I: ?Sized>(&self, ident: &I) -> bool
        where
            syn::Ident: PartialEq<I>,
        {
            match self {
                Self::Path(p) => p.is_ident(ident),
                Self::Keyword(i) => i == ident,
            }
        }

        pub fn get_ident(&self) -> Option<&syn::Ident> { unreachable!() 




}
    }

    impl From<PathOrKeyword> for syn::Path {
        fn from(p: PathOrKeyword) -> Self { unreachable!() 




}
    }

    #[derive(Clone)]
    pub(crate) struct MetaList {
        pub(crate) path: PathOrKeyword,
        pub(crate) tokens: TokenStream,
    }

    impl Parse for MetaList {
        fn parse(input: ParseStream<'_>) -> syn::Result<Self> { unreachable!() 







}
    }

    impl ToTokens for MetaList {
        fn to_tokens(&self, tokens: &mut TokenStream) {
            self.path.to_tokens(tokens);
            token::Paren::default()
                .surround(tokens, |tokens| self.tokens.to_tokens(tokens))
        }
    }

    impl MetaList {
        pub fn parse_args_with<F: Parser>(&self, parser: F) -> syn::Result<F::Output> {
            parser.parse2(self.tokens.clone())
        }
    }

    #[derive(Clone)]
    pub(crate) enum Meta {
        Path(PathOrKeyword),
        List(MetaList),
    }

    impl Parse for Meta {
        fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
            let path = input.parse::<PathOrKeyword>()?;
            Ok(if input.peek(token::Paren) {
                let tokens;
                _ = syn::parenthesized!(tokens in input);
                Self::List(MetaList {
                    path,
                    tokens: tokens.parse()?,
                })
            } else {
                Self::Path(path)
            })
        }
    }

    impl ToTokens for Meta {
        fn to_tokens(&self, tokens: &mut TokenStream) {
            match self {
                Self::Path(p) => p.to_tokens(tokens),
                Self::List(l) => l.to_tokens(tokens),
            }
        }
    }

    #[derive(Clone)]
    pub(crate) enum NestedMeta {
        Meta(Meta),
        Lit(syn::Lit),
    }

    impl Parse for NestedMeta {
        fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
            if input.peek(syn::Lit)
                && !(input.peek(syn::LitBool) && input.peek2(Token![=]))
            {
                input.parse().map(Self::Lit)
            } else if input.peek(syn::Ident::peek_any)
                || input.peek(Token![::]) && input.peek3(syn::Ident::peek_any)
            {
                input.parse().map(Self::Meta)
            } else {
                Err(input.error("expected identifier or literal"))
            }
        }
    }

    impl ToTokens for NestedMeta {
        fn to_tokens(&self, tokens: &mut TokenStream) { unreachable!() 




}
    }
}

#[derive(Clone, Debug, Default)]
pub struct FullMetaInfo {
    pub enabled: bool,
    pub forward: bool,
    pub owned: bool,
    pub ref_: bool,
    pub ref_mut: bool,
    pub info: MetaInfo,
}

#[derive(Clone, Debug, Default)]
pub struct MetaInfo {
    pub enabled: Option<bool>,
    pub forward: Option<bool>,
    pub owned: Option<bool>,
    pub ref_: Option<bool>,
    pub ref_mut: Option<bool>,
    pub source: Option<bool>,
    pub source_optional: Option<bool>,
    pub backtrace: Option<bool>,
    #[cfg(any(feature = "from", feature = "into"))]
    pub types: HashMap<RefType, HashSet<syn::Type>>,
}

impl MetaInfo {
    fn into_full(self, defaults: FullMetaInfo) -> FullMetaInfo { unreachable!() 








}
}

impl FullMetaInfo {
    pub fn ref_types(&self) -> Vec<RefType> { unreachable!() 











}
}

pub fn get_if_type_parameter_used_in_type(
    type_parameters: &HashSet<syn::Ident>,
    ty: &syn::Type,
) -> Option<syn::Type> { unreachable!() 




}

pub fn is_type_parameter_used_in_type(
    type_parameters: &HashSet<syn::Ident>,
    ty: &syn::Type,
) -> bool { unreachable!() 







































}

#[cfg(any(
    feature = "add",
    feature = "add_assign",
    feature = "as_ref",
    feature = "debug",
    feature = "display",
    feature = "eq",
    feature = "from",
    feature = "from_str",
    feature = "into",
    feature = "mul",
    feature = "mul_assign",
    feature = "try_from",
    feature = "try_into",
))]
mod either {
    use proc_macro2::TokenStream;
    use quote::ToTokens;
    use syn::parse::{discouraged::Speculative as _, Parse, ParseStream};

    /// Either [`Left`] or [`Right`].
    ///
    /// [`Left`]: Either::Left
    /// [`Right`]: Either::Right
    #[derive(Clone, Copy, Debug)]
    pub(crate) enum Either<L, R> {
        /// Left variant.
        Left(L),

        /// Right variant.
        Right(R),
    }

    impl<L, R> Parse for Either<L, R>
    where
        L: Parse,
        R: Parse,
    {
        fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
            let ahead = input.fork();
            if let Ok(left) = ahead.parse::<L>() {
                input.advance_to(&ahead);
                Ok(Self::Left(left))
            } else {
                input.parse::<R>().map(Self::Right)
            }
        }
    }

    impl<L, R, T> Iterator for Either<L, R>
    where
        L: Iterator<Item = T>,
        R: Iterator<Item = T>,
    {
        type Item = T;

        fn next(&mut self) -> Option<Self::Item> {
            match self {
                Self::Left(left) => left.next(),
                Self::Right(right) => right.next(),
            }
        }
    }

    impl<L, R> ToTokens for Either<L, R>
    where
        L: ToTokens,
        R: ToTokens,
    {
        fn to_tokens(&self, tokens: &mut TokenStream) {
            match self {
                Self::Left(l) => l.to_tokens(tokens),
                Self::Right(r) => r.to_tokens(tokens),
            }
        }
    }
}

#[cfg(any(
    feature = "add",
    feature = "add_assign",
    feature = "as_ref",
    feature = "debug",
    feature = "display",
    feature = "eq",
    feature = "from",
    feature = "from_str",
    feature = "into",
    feature = "mul",
    feature = "mul_assign",
    feature = "try_from",
    feature = "try_into",
))]
mod spanning {
    use std::ops::{Deref, DerefMut};

    use proc_macro2::Span;

    /// Wrapper for non-[`Spanned`] types to hold their [`Span`].
    ///
    /// [`Spanned`]: syn::spanned::Spanned
    #[derive(Clone, Copy, Debug)]
    pub(crate) struct Spanning<T: ?Sized> {
        /// [`Span`] of the `item`.
        pub(crate) span: Span,

        /// Item the [`Span`] is held for.
        pub(crate) item: T,
    }

    impl<T: ?Sized> Spanning<T> {
        /// Creates a new [`Spanning`] `item`, attaching the provided [`Span`] to it.
        pub(crate) const fn new(item: T, span: Span) -> Self
        where
            T: Sized,
        {
            Self { span, item }
        }

        /// Destructures this [`Spanning`] wrapper returning the underlying `item`.
        pub fn into_inner(self) -> T
        where
            T: Sized,
        {
            self.item
        }

        /// Returns the [`Span`] contained in this [`Spanning`] wrapper.
        pub(crate) const fn span(&self) -> Span {
            self.span
        }

        /// Converts this `&`[`Spanning`]`<T>` into [`Spanning`]`<&T>` (moves the reference inside).
        pub(crate) const fn as_ref(&self) -> Spanning<&T> {
            Spanning {
                span: self.span,
                item: &self.item,
            }
        }

        /// Maps the wrapped `item` with the provided `f`unction, preserving the current [`Span`].
        pub(crate) fn map<U>(self, f: impl FnOnce(T) -> U) -> Spanning<U>
        where
            T: Sized,
        {
            Spanning {
                span: self.span,
                item: f(self.item),
            }
        }
    }

    #[cfg(feature = "into")]
    impl<T> Spanning<Option<T>> {
        pub(crate) fn transpose(self) -> Option<Spanning<T>> {
            match self.item {
                Some(item) => Some(Spanning {
                    item,
                    span: self.span,
                }),
                None => None,
            }
        }
    }

    impl<T: ?Sized> Deref for Spanning<T> {
        type Target = T;

        fn deref(&self) -> &Self::Target { unreachable!() 

}
    }

    impl<T: ?Sized> DerefMut for Spanning<T> {
        fn deref_mut(&mut self) -> &mut Self::Target { unreachable!() 

}
    }
}

#[cfg(any(
    feature = "add",
    feature = "add_assign",
    feature = "as_ref",
    feature = "debug",
    feature = "display",
    feature = "eq",
    feature = "from",
    feature = "from_str",
    feature = "into",
    feature = "mul",
    feature = "mul_assign",
    feature = "try_from",
    feature = "try_into",
))]
pub(crate) mod attr {
    use std::any::Any;

    use syn::{
        parse::{Parse, ParseStream},
        spanned::Spanned as _,
    };

    use super::{Either, Spanning};

    #[cfg(any(
        feature = "as_ref",
        feature = "from",
        feature = "into",
        feature = "try_from"
    ))]
    pub(crate) use self::empty::Empty;
    #[cfg(any(feature = "from_str", feature = "try_into"))]
    pub(crate) use self::error::Error;
    #[cfg(any(
        feature = "as_ref",
        feature = "from",
        feature = "mul",
        feature = "mul_assign",
    ))]
    pub(crate) use self::forward::Forward;
    #[cfg(any(feature = "display", feature = "from_str"))]
    pub(crate) use self::rename_all::RenameAll;
    #[cfg(any(
        feature = "add",
        feature = "add_assign",
        feature = "as_ref",
        feature = "debug",
        feature = "eq",
        feature = "from",
        feature = "into",
        feature = "mul",
        feature = "mul_assign",
    ))]
    pub(crate) use self::skip::Skip;
    #[cfg(any(feature = "as_ref", feature = "from", feature = "try_from"))]
    pub(crate) use self::types::Types;
    #[cfg(any(feature = "as_ref", feature = "from"))]
    pub(crate) use self::{conversion::Conversion, field_conversion::FieldConversion};
    #[cfg(feature = "try_from")]
    pub(crate) use self::{repr_conversion::ReprConversion, repr_int::ReprInt};

    /// [`Parse`]ing with additional state or metadata.
    pub(crate) trait Parser {
        /// [`Parse`]s an item, using additional state or metadata.
        ///
        /// Default implementation just calls [`Parse::parse()`] directly.
        fn parse<T: Parse + Any>(&self, input: ParseStream<'_>) -> syn::Result<T> {
            T::parse(input)
        }
    }

    impl Parser for () {}

    /// Parsing of a typed attribute from multiple [`syn::Attribute`]s.
    pub(crate) trait ParseMultiple: Parse + Sized + 'static {
        /// Parses this attribute from the provided single [`syn::Attribute`] with the provided
        /// [`Parser`].
        ///
        /// Required, because with [`Parse`] we only able to parse inner attribute tokens, which
        /// doesn't work for attributes with empty arguments, like `#[attr]`.
        ///
        /// Override this method if the default [`syn::Attribute::parse_args_with()`] is not enough.
        fn parse_attr_with<P: Parser>(
            attr: &syn::Attribute,
            parser: &P,
        ) -> syn::Result<Self> {
            attr.parse_args_with(|ps: ParseStream<'_>| parser.parse(ps))
        }

        /// Merges multiple values of this attribute into a single one.
        ///
        /// Default implementation only errors, disallowing multiple values of the same attribute.
        fn merge_attrs(
            _prev: Spanning<Self>,
            new: Spanning<Self>,
            name: &syn::Ident,
        ) -> syn::Result<Spanning<Self>> {
            Err(syn::Error::new(
                new.span,
                format!("only single `#[{name}(...)]` attribute is allowed here"),
            ))
        }

        /// Merges multiple [`Option`]al values of this attribute into a single one.
        ///
        /// Default implementation uses [`ParseMultiple::merge_attrs()`] when both `prev` and `new`
        /// are [`Some`].
        fn merge_opt_attrs(
            prev: Option<Spanning<Self>>,
            new: Option<Spanning<Self>>,
            name: &syn::Ident,
        ) -> syn::Result<Option<Spanning<Self>>> {
            Ok(match (prev, new) {
                (Some(p), Some(n)) => Some(Self::merge_attrs(p, n, name)?),
                (Some(p), None) => Some(p),
                (None, Some(n)) => Some(n),
                (None, None) => None,
            })
        }

        /// Parses this attribute from the provided multiple [`syn::Attribute`]s with the provided
        /// [`Parser`], merging them, and preserving their [`Span`].
        ///
        /// [`Span`]: proc_macro2::Span
        fn parse_attrs_with<P: Parser>(
            attrs: impl AsRef<[syn::Attribute]>,
            name: &syn::Ident,
            parser: &P,
        ) -> syn::Result<Option<Spanning<Self>>> {
            attrs
                .as_ref()
                .iter()
                .filter(|attr| attr.path().is_ident(name))
                .try_fold(None, |merged, attr| {
                    let parsed = Spanning::new(
                        Self::parse_attr_with(attr, parser)?,
                        attr.span(),
                    );
                    if let Some(prev) = merged {
                        Self::merge_attrs(prev, parsed, name).map(Some)
                    } else {
                        Ok(Some(parsed))
                    }
                })
        }

        /// Parses this attribute from the provided multiple [`syn::Attribute`]s with the default
        /// [`Parse`], merging them, and preserving their [`Span`].
        ///
        /// [`Span`]: proc_macro2::Span
        fn parse_attrs(
            attrs: impl AsRef<[syn::Attribute]>,
            name: &syn::Ident,
        ) -> syn::Result<Option<Spanning<Self>>> {
            Self::parse_attrs_with(attrs, name, &())
        }
    }

    impl<L: ParseMultiple, R: ParseMultiple> ParseMultiple for Either<L, R> {
        fn parse_attr_with<P: Parser>(
            attr: &syn::Attribute,
            parser: &P,
        ) -> syn::Result<Self> {
            L::parse_attr_with(attr, parser)
                .map(Self::Left)
                .or_else(|_| R::parse_attr_with(attr, parser).map(Self::Right))
        }

        fn merge_attrs(
            prev: Spanning<Self>,
            new: Spanning<Self>,
            name: &syn::Ident,
        ) -> syn::Result<Spanning<Self>> {
            Ok(match (prev.item, new.item) {
                (Self::Left(p), Self::Left(n)) => {
                    L::merge_attrs(Spanning::new(p, prev.span), Spanning::new(n, new.span), name)?
                        .map(Self::Left)
                },
                (Self::Right(p), Self::Right(n)) => {
                    R::merge_attrs(Spanning::new(p, prev.span), Spanning::new(n, new.span), name)?
                        .map(Self::Right)
                },
                _ => return Err(syn::Error::new(
                    new.span,
                    format!("only single kind of `#[{name}(...)]` attribute is allowed here"),
                ))
            })
        }
    }

    #[cfg(any(
        feature = "as_ref",
        feature = "from",
        feature = "into",
        feature = "try_from"
    ))]
    mod empty {
        use syn::{
            parse::{Parse, ParseStream},
            spanned::Spanned as _,
        };

        use super::{ParseMultiple, Parser, Spanning};

        /// Representation of an empty attribute, containing no arguments.
        ///
        /// ```rust,ignore
        /// #[<attribute>]
        /// ```
        #[derive(Clone, Copy, Debug)]
        pub(crate) struct Empty;

        impl Parse for Empty {
            fn parse(input: ParseStream<'_>) -> syn::Result<Self> { unreachable!() 








}
        }

        impl ParseMultiple for Empty {
            fn parse_attr_with<P: Parser>(
                attr: &syn::Attribute,
                _: &P,
            ) -> syn::Result<Self> {
                if matches!(attr.meta, syn::Meta::Path(_)) {
                    Ok(Self)
                } else {
                    Err(syn::Error::new(
                        attr.span(),
                        "no attribute arguments allowed here",
                    ))
                }
            }

            fn merge_attrs(
                _prev: Spanning<Self>,
                new: Spanning<Self>,
                name: &syn::Ident,
            ) -> syn::Result<Spanning<Self>> {
                Err(syn::Error::new(
                    new.span,
                    format!("only single `#[{name}]` attribute is allowed here"),
                ))
            }
        }
    }

    #[cfg(any(
        feature = "as_ref",
        feature = "from",
        feature = "mul",
        feature = "mul_assign",
    ))]
    mod forward {
        use syn::{
            parse::{Parse, ParseStream},
            spanned::Spanned as _,
        };

        use super::ParseMultiple;

        /// Representation of a `forward` attribute.
        ///
        /// ```rust,ignore
        /// #[<attribute>(forward)]
        /// ```
        #[derive(Clone, Copy, Debug)]
        pub(crate) struct Forward;

        impl Parse for Forward {
            fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
                match input.parse::<syn::Path>()? {
                    p if p.is_ident("forward") => Ok(Self),
                    p => Err(syn::Error::new(p.span(), "only `forward` allowed here")),
                }
            }
        }

        impl ParseMultiple for Forward {}
    }

    #[cfg(feature = "try_from")]
    mod repr_int {
        use proc_macro2::Span;
        use syn::parse::{Parse, ParseStream};

        use super::{ParseMultiple, Parser, Spanning};

        /// Representation of a [`#[repr(u/i*)]` Rust attribute][0].
        ///
        /// **NOTE**: Disregards any non-integer representation `#[repr]`s.
        ///
        /// ```rust,ignore
        /// #[repr(<type>)]
        /// ```
        ///
        /// [0]: https://doc.rust-lang.org/reference/type-layout.html#primitive-representations
        #[derive(Default)]
        pub(crate) struct ReprInt(Option<syn::Ident>);

        impl ReprInt {
            /// Returns [`syn::Ident`] of the primitive integer type behind this [`ReprInt`]
            /// attribute.
            ///
            /// If there is no explicitly specified  primitive integer type, then returns a
            /// [default `isize` discriminant][0].
            ///
            /// [`syn::Ident`]: struct@syn::Ident
            /// [0]: https://doc.rust-lang.org/reference/items/enumerations.html#discriminants
            pub(crate) fn ty(&self) -> syn::Ident { unreachable!() 




}
        }

        impl Parse for ReprInt {
            fn parse(_: ParseStream<'_>) -> syn::Result<Self> { unreachable!() 

}
        }

        impl ParseMultiple for ReprInt {
            fn parse_attr_with<P: Parser>(
                attr: &syn::Attribute,
                _: &P,
            ) -> syn::Result<Self> { unreachable!() 


























}

            fn merge_attrs(
                prev: Spanning<Self>,
                new: Spanning<Self>,
                name: &syn::Ident,
            ) -> syn::Result<Spanning<Self>> { unreachable!() 










}
        }
    }

    #[cfg(any(
        feature = "add",
        feature = "add_assign",
        feature = "as_ref",
        feature = "debug",
        feature = "display",
        feature = "eq",
        feature = "from",
        feature = "into",
        feature = "mul",
        feature = "mul_assign",
    ))]
    mod skip {
        use syn::{
            parse::{Parse, ParseStream},
            spanned::Spanned as _,
        };

        use super::{ParseMultiple, Spanning};

        /// Representation of a `skip`/`ignore` attribute.
        ///
        /// ```rust,ignore
        /// #[<attribute>(skip)]
        /// #[<attribute>(ignore)]
        /// ```
        #[derive(Clone, Copy, Debug)]
        pub(crate) struct Skip(&'static str);

        impl Parse for Skip {
            fn parse(content: ParseStream<'_>) -> syn::Result<Self> {
                match content.parse::<syn::Path>()? {
                    p if p.is_ident("skip") => Ok(Self("skip")),
                    p if p.is_ident("ignore") => Ok(Self("ignore")),
                    p => Err(syn::Error::new(
                        p.span(),
                        "only `skip`/`ignore` allowed here",
                    )),
                }
            }
        }

        impl Skip {
            /// Returns the concrete name of this attribute (`skip` or `ignore`).
            pub(crate) const fn name(&self) -> &'static str {
                self.0
            }
        }

        impl ParseMultiple for Skip {
            fn merge_attrs(
                _: Spanning<Self>,
                new: Spanning<Self>,
                name: &syn::Ident,
            ) -> syn::Result<Spanning<Self>> {
                Err(syn::Error::new(
                    new.span,
                    format!(
                        "only single `#[{name}(skip)]`/`#[{name}(ignore)]` attribute is allowed \
                         here",
                    ),
                ))
            }
        }
    }

    #[cfg(any(feature = "as_ref", feature = "from", feature = "try_from"))]
    mod types {
        use syn::{
            parse::{Parse, ParseStream},
            punctuated::Punctuated,
            Token,
        };

        use super::{ParseMultiple, Spanning};

        /// Representation of an attribute, containing a comma-separated list of types.
        ///
        /// ```rust,ignore
        /// #[<attribute>(<types>)]
        /// ```
        pub(crate) struct Types(pub(crate) Punctuated<syn::Type, Token![,]>);

        impl Parse for Types {
            fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
                input
                    .parse_terminated(syn::Type::parse, Token![,])
                    .map(Self)
            }
        }

        impl ParseMultiple for Types {
            fn merge_attrs(
                mut prev: Spanning<Self>,
                new: Spanning<Self>,
                _: &syn::Ident,
            ) -> syn::Result<Spanning<Self>> {
                prev.item.0.extend(new.item.0);
                Ok(Spanning::new(
                    prev.item,
                    prev.span.join(new.span).unwrap_or(prev.span),
                ))
            }
        }
    }

    #[cfg(any(feature = "as_ref", feature = "from"))]
    mod conversion {
        use syn::parse::{Parse, ParseStream};

        use crate::utils::attr;

        use super::{Either, ParseMultiple, Spanning};

        /// Untyped analogue of a [`Conversion`], recreating its type structure via [`Either`].
        ///
        /// Used to piggyback [`Parse`] and [`ParseMultiple`] impls to [`Either`].
        type Untyped = Either<attr::Forward, attr::Types>;

        /// Representation of an attribute, specifying which conversions should be generated:
        /// either forwarded via a blanket impl, or direct for concrete specified types.
        ///
        /// ```rust,ignore
        /// #[<attribute>(forward)]
        /// #[<attribute>(<types>)]
        /// ```
        pub(crate) enum Conversion {
            Forward(attr::Forward),
            Types(attr::Types),
        }

        impl From<Untyped> for Conversion {
            fn from(v: Untyped) -> Self {
                match v {
                    Untyped::Left(f) => Self::Forward(f),
                    Untyped::Right(t) => Self::Types(t),
                }
            }
        }
        impl From<Conversion> for Untyped {
            fn from(v: Conversion) -> Self {
                match v {
                    Conversion::Forward(f) => Self::Left(f),
                    Conversion::Types(t) => Self::Right(t),
                }
            }
        }

        impl Parse for Conversion {
            fn parse(input: ParseStream<'_>) -> syn::Result<Self> { unreachable!() 

}
        }

        impl ParseMultiple for Conversion {
            fn parse_attr_with<P: attr::Parser>(
                attr: &syn::Attribute,
                parser: &P,
            ) -> syn::Result<Self> {
                Untyped::parse_attr_with(attr, parser).map(Self::from)
            }

            fn merge_attrs(
                prev: Spanning<Self>,
                new: Spanning<Self>,
                name: &syn::Ident,
            ) -> syn::Result<Spanning<Self>> {
                Untyped::merge_attrs(prev.map(Into::into), new.map(Into::into), name)
                    .map(|v| v.map(Self::from))
            }
        }
    }

    #[cfg(any(feature = "as_ref", feature = "from"))]
    mod field_conversion {
        use syn::parse::{Parse, ParseStream};

        use crate::utils::attr;

        use super::{Either, ParseMultiple, Spanning};

        /// Untyped analogue of a [`FieldConversion`], recreating its type structure via [`Either`].
        ///
        /// Used to piggyback [`Parse`] and [`ParseMultiple`] impls to [`Either`].
        type Untyped =
            Either<attr::Empty, Either<attr::Skip, Either<attr::Forward, attr::Types>>>;

        /// Representation of an attribute, specifying which conversions should be generated:
        /// either forwarded via a blanket impl, or direct for concrete specified types.
        ///
        /// ```rust,ignore
        /// #[<attribute>]
        /// #[<attribute>(skip)] #[<attribute>(ignore)]
        /// #[<attribute>(forward)]
        /// #[<attribute>(<types>)]
        /// ```
        pub(crate) enum FieldConversion {
            Empty(attr::Empty),
            Skip(attr::Skip),
            Forward(attr::Forward),
            Types(attr::Types),
        }

        impl From<Untyped> for FieldConversion {
            fn from(v: Untyped) -> Self {
                match v {
                    Untyped::Left(e) => Self::Empty(e),
                    Untyped::Right(Either::Left(s)) => Self::Skip(s),
                    Untyped::Right(Either::Right(Either::Left(f))) => Self::Forward(f),
                    Untyped::Right(Either::Right(Either::Right(t))) => Self::Types(t),
                }
            }
        }

        impl From<FieldConversion> for Untyped {
            fn from(v: FieldConversion) -> Self {
                match v {
                    FieldConversion::Empty(e) => Self::Left(e),
                    FieldConversion::Skip(s) => Self::Right(Either::Left(s)),
                    FieldConversion::Forward(f) => {
                        Self::Right(Either::Right(Either::Left(f)))
                    }
                    FieldConversion::Types(t) => {
                        Self::Right(Either::Right(Either::Right(t)))
                    }
                }
            }
        }

        impl From<attr::Conversion> for FieldConversion {
            fn from(v: attr::Conversion) -> Self {
                match v {
                    attr::Conversion::Forward(f) => Self::Forward(f),
                    attr::Conversion::Types(t) => Self::Types(t),
                }
            }
        }

        impl From<FieldConversion> for Option<attr::Conversion> {
            fn from(v: FieldConversion) -> Self { unreachable!() 





}
        }

        impl Parse for FieldConversion {
            fn parse(input: ParseStream<'_>) -> syn::Result<Self> { unreachable!() 

}
        }

        impl ParseMultiple for FieldConversion {
            fn parse_attr_with<P: attr::Parser>(
                attr: &syn::Attribute,
                parser: &P,
            ) -> syn::Result<Self> {
                Untyped::parse_attr_with(attr, parser).map(Self::from)
            }

            fn merge_attrs(
                prev: Spanning<Self>,
                new: Spanning<Self>,
                name: &syn::Ident,
            ) -> syn::Result<Spanning<Self>> {
                Untyped::merge_attrs(prev.map(Into::into), new.map(Into::into), name)
                    .map(|v| v.map(Self::from))
            }
        }
    }

    #[cfg(any(feature = "from_str", feature = "try_into"))]
    pub(crate) mod error {
        use syn::parse::{Parse, ParseStream};

        use super::{Either, ParseMultiple};

        /// Representation of an attribute, specifying the error type and, optionally, a
        /// [`Conversion`] from a built-in error type.
        ///
        /// ```rust,ignore
        /// #[<attribute>(error(<ty>))]
        /// #[<attribute>(error(<ty>, <conv>))]
        /// ```
        pub(crate) struct Error {
            /// Type to convert the error into.
            pub(crate) ty: syn::TypePath,

            /// Custom conversion.
            ///
            /// If [`None`], then [`Into`] conversion should be applied.
            pub(crate) conv: Option<Conversion>,
        }

        impl Parse for Error {
            fn parse(input: ParseStream) -> syn::Result<Self> {
                let prefix = syn::Ident::parse(input)?;
                if prefix != "error" {
                    return Err(syn::Error::new(
                        prefix.span(),
                        "expected `error` argument here",
                    ));
                }

                let inner;
                syn::parenthesized!(inner in input);

                let ty = syn::TypePath::parse(&inner)?;
                if inner.is_empty() {
                    return Ok(Self { ty, conv: None });
                }

                _ = syn::token::Comma::parse(&inner)?;

                let conv = Conversion::parse(&inner)?;
                if inner.is_empty() {
                    Ok(Self {
                        ty,
                        conv: Some(conv),
                    })
                } else {
                    Err(syn::Error::new(
                        inner.span(),
                        "no more arguments allowed here",
                    ))
                }
            }
        }

        impl ParseMultiple for Error {}

        /// Possible conversions of an [`attr::Error`].
        ///
        /// [`attr::Error`]: Error
        pub(crate) type Conversion =
            Either<syn::ExprCall, Either<syn::Path, syn::ExprClosure>>;
    }

    #[cfg(feature = "try_from")]
    mod repr_conversion {
        use syn::parse::{Parse, ParseStream};

        use crate::utils::attr;

        use super::{ParseMultiple, Spanning};

        /// Representation of an attribute, specifying which `repr`-conversions should be generated:
        /// either direct into a discriminant, or for concrete specified types forwarding from a
        /// discriminant.
        ///
        /// ```rust,ignore
        /// #[<attribute>(repr)]
        /// #[<attribute>(repr(<types>))]
        /// ```
        pub(crate) enum ReprConversion {
            Discriminant(attr::Empty),
            Types(attr::Types),
        }

        impl Parse for ReprConversion {
            fn parse(input: ParseStream<'_>) -> syn::Result<Self> { unreachable!() 














}
        }

        impl ParseMultiple for ReprConversion {
            fn merge_attrs(
                prev: Spanning<Self>,
                new: Spanning<Self>,
                name: &syn::Ident,
            ) -> syn::Result<Spanning<Self>> { unreachable!() 





















}
        }
    }

    #[cfg(any(feature = "display", feature = "from_str"))]
    mod rename_all {
        use syn::{
            parse::{Parse, ParseStream},
            spanned::Spanned as _,
            token,
        };

        use super::ParseMultiple;

        /// Representation of a `rename_all` macro attribute.
        ///
        /// ```rust,ignore
        /// #[<attribute>(rename_all = "...")]
        /// ```
        ///
        /// Possible cases:
        /// - `lowercase`
        /// - `UPPERCASE`
        /// - `PascalCase`
        /// - `camelCase`
        /// - `snake_case`
        /// - `SCREAMING_SNAKE_CASE`
        /// - `kebab-case`
        /// - `SCREAMING-KEBAB-CASE`
        #[derive(Clone, Copy, Debug)]
        pub(crate) enum RenameAll {
            Lower,
            Upper,
            Pascal,
            Camel,
            Snake,
            ScreamingSnake,
            Kebab,
            ScreamingKebab,
        }

        impl RenameAll {
            /// Converts the provided `name` into the case of this [`RenameAll`].
            pub(crate) fn convert_case(&self, name: &str) -> String {
                use convert_case::Casing as _;

                let case = match self {
                    Self::Lower => convert_case::Case::Flat,
                    Self::Upper => convert_case::Case::UpperFlat,
                    Self::Pascal => convert_case::Case::Pascal,
                    Self::Camel => convert_case::Case::Camel,
                    Self::Snake => convert_case::Case::Snake,
                    Self::ScreamingSnake => convert_case::Case::UpperSnake,
                    Self::Kebab => convert_case::Case::Kebab,
                    Self::ScreamingKebab => convert_case::Case::UpperKebab,
                };
                name.to_case(case)
            }
        }

        impl Parse for RenameAll {
            fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
                let _ = input.parse::<syn::Path>().and_then(|p| {
                    if p.is_ident("rename_all") {
                        Ok(p)
                    } else {
                        Err(syn::Error::new(
                            p.span(),
                            "unknown attribute argument, expected `rename_all = \"...\"`",
                        ))
                    }
                })?;

                input.parse::<token::Eq>()?;

                let lit: syn::LitStr = input.parse()?;
                Ok(
                    match lit.value().replace(['-', '_'], "").to_lowercase().as_str() {
                        "lowercase" => Self::Lower,
                        "uppercase" => Self::Upper,
                        "pascalcase" => Self::Pascal,
                        "camelcase" => Self::Camel,
                        "snakecase" => Self::Snake,
                        "screamingsnakecase" => Self::ScreamingSnake,
                        "kebabcase" => Self::Kebab,
                        "screamingkebabcase" => Self::ScreamingKebab,
                        _ => {
                            return Err(syn::Error::new_spanned(
                                lit,
                                "unexpected casing expected one of: \
                         \"lowercase\", \"UPPERCASE\", \"PascalCase\", \"camelCase\", \
                         \"snake_case\", \"SCREAMING_SNAKE_CASE\", \"kebab-case\", or \
                         \"SCREAMING-KEBAB-CASE\"",
                            ))
                        }
                    },
                )
            }
        }

        impl ParseMultiple for RenameAll {}
    }
}

#[cfg(any(feature = "from", feature = "into"))]
mod fields_ext {
    use std::{cmp, iter};

    use quote::ToTokens as _;
    use syn::{punctuated, spanned::Spanned as _};

    use super::Either;

    /// Abstraction over `.len()` method to use it on type parameters.
    pub(crate) trait Len {
        /// Returns number of fields.
        fn len(&self) -> usize;
    }

    impl Len for syn::Fields {
        fn len(&self) -> usize {
            self.len()
        }
    }

    impl<T> Len for [T] {
        fn len(&self) -> usize {
            self.len()
        }
    }

    /// [`syn::Fields`] extension.
    pub(crate) trait FieldsExt: Len {
        /// Validates the provided [`syn::Type`] against these [`syn::Fields`].
        fn validate_type<'t>(
            &self,
            ty: &'t syn::Type,
        ) -> syn::Result<
            Either<punctuated::Iter<'t, syn::Type>, iter::Once<&'t syn::Type>>,
        > {
            match ty {
                syn::Type::Tuple(syn::TypeTuple { elems, .. }) if self.len() > 1 => {
                    match self.len().cmp(&elems.len()) {
                        cmp::Ordering::Greater => {
                            return Err(syn::Error::new(
                                ty.span(),
                                format!(
                                    "wrong tuple length: expected {}, found {}. \
                                     Consider adding {} more type{}: `({})`",
                                    self.len(),
                                    elems.len(),
                                    self.len() - elems.len(),
                                    if self.len() - elems.len() > 1 {
                                        "s"
                                    } else {
                                        ""
                                    },
                                    elems
                                        .iter()
                                        .map(|ty| ty.into_token_stream().to_string())
                                        .chain(
                                            (0..(self.len() - elems.len()))
                                                .map(|_| "_".to_string())
                                        )
                                        .collect::<Vec<_>>()
                                        .join(", "),
                                ),
                            ));
                        }
                        cmp::Ordering::Less => {
                            return Err(syn::Error::new(
                                ty.span(),
                                format!(
                                    "wrong tuple length: expected {}, found {}. \
                                     Consider removing last {} type{}: `({})`",
                                    self.len(),
                                    elems.len(),
                                    elems.len() - self.len(),
                                    if elems.len() - self.len() > 1 {
                                        "s"
                                    } else {
                                        ""
                                    },
                                    elems
                                        .iter()
                                        .take(self.len())
                                        .map(|ty| ty.into_token_stream().to_string())
                                        .collect::<Vec<_>>()
                                        .join(", "),
                                ),
                            ));
                        }
                        cmp::Ordering::Equal => {}
                    }
                }
                other if self.len() > 1 => {
                    return Err(syn::Error::new(
                        other.span(),
                        format!(
                            "expected tuple: `({}, {})`",
                            other.into_token_stream(),
                            (0..(self.len() - 1))
                                .map(|_| "_")
                                .collect::<Vec<_>>()
                                .join(", "),
                        ),
                    ));
                }
                _ => {}
            }
            Ok(match ty {
                syn::Type::Tuple(syn::TypeTuple { elems, .. }) => {
                    Either::Left(elems.iter())
                }
                other => Either::Right(iter::once(other)),
            })
        }
    }

    impl<T: Len + ?Sized> FieldsExt for T {}
}

#[cfg(any(
    feature = "add",
    feature = "add_assign",
    feature = "as_ref",
    feature = "eq",
    feature = "from_str",
    feature = "mul",
    feature = "mul_assign",
))]
mod generics_search {
    use syn::visit::Visit;

    /// Search of whether some generics (type parameters, lifetime parameters or const parameters)
    /// are present in some [`syn::Type`].
    pub(crate) struct GenericsSearch<'s> {
        /// Type parameters to look for.
        pub(crate) types: Vec<&'s syn::Ident>,

        /// Lifetime parameters to look for.
        pub(crate) lifetimes: Vec<&'s syn::Ident>,

        /// Const parameters to look for.
        pub(crate) consts: Vec<&'s syn::Ident>,
    }

    impl<'s> From<&'s syn::Generics> for GenericsSearch<'s> {
        fn from(value: &'s syn::Generics) -> Self {
            Self {
                types: value.type_params().map(|p| &p.ident).collect(),
                lifetimes: value.lifetimes().map(|p| &p.lifetime.ident).collect(),
                consts: value.const_params().map(|p| &p.ident).collect(),
            }
        }
    }

    impl GenericsSearch<'_> {
        /// Checks the provided [`syn::Type`] to contain anything from this [`GenericsSearch`].
        pub(crate) fn any_in(&self, ty: &syn::Type) -> bool {
            let mut visitor = Visitor {
                search: self,
                found: false,
            };
            visitor.visit_type(ty);
            visitor.found
        }
    }

    /// [`Visit`]or performing a [`GenericsSearch`].
    struct Visitor<'s> {
        /// [`GenericsSearch`] parameters.
        search: &'s GenericsSearch<'s>,

        /// Indication whether anything was found for the [`GenericsSearch`] parameters.
        found: bool,
    }

    impl<'ast> Visit<'ast> for Visitor<'_> {
        fn visit_expr_path(&mut self, ep: &'ast syn::ExprPath) {
            self.found |= ep
                .path
                .get_ident()
                .is_some_and(|ident| self.search.consts.contains(&ident));

            if !self.found {
                syn::visit::visit_expr_path(self, ep);
            }
        }

        fn visit_lifetime(&mut self, lf: &'ast syn::Lifetime) {
            self.found |= self.search.lifetimes.contains(&&lf.ident);

            if !self.found {
                syn::visit::visit_lifetime(self, lf);
            }
        }

        fn visit_type_path(&mut self, tp: &'ast syn::TypePath) {
            self.found |= tp.path.get_ident().is_some_and(|ident| {
                self.search.types.contains(&ident)
                    || self.search.consts.contains(&ident)
            });

            if !self.found {
                // `TypeParam::AssocType` case.
                self.found |= tp.path.segments.first().is_some_and(|segment| {
                    matches!(segment.arguments, syn::PathArguments::None)
                        && self.search.types.contains(&&segment.ident)
                });
            }

            if !self.found {
                syn::visit::visit_type_path(self, tp)
            }
        }
    }

    #[cfg(test)]
    mod spec {
        use quote::ToTokens as _;
        use syn::parse_quote;

        use super::GenericsSearch;

        #[test]
        fn types() {
            let generics: syn::Generics = parse_quote! { <T> };
            let search = GenericsSearch::from(&generics);

            for input in [
                parse_quote! { T },
                parse_quote! { &T },
                parse_quote! { &'a T },
                parse_quote! { &&'a T },
                parse_quote! { Type<'a, T> },
                parse_quote! { path::Type<T, 'a> },
                parse_quote! { path::<'a, T>::Type },
                parse_quote! { <Self as Trait<'a, T>>::Type },
                parse_quote! { <Self as Trait>::Type<T, 'a> },
                parse_quote! { T::Type },
                parse_quote! { <T as Trait>::Type },
                parse_quote! { [T] },
                parse_quote! { [T; 3] },
                parse_quote! { [T; _] },
                parse_quote! { (T) },
                parse_quote! { (T,) },
                parse_quote! { (T, u8) },
                parse_quote! { (u8, T) },
                parse_quote! { fn(T) },
                parse_quote! { fn(u8, T) },
                parse_quote! { fn(_) -> T },
                parse_quote! { fn(_) -> (u8, T) },
            ] {
                assert!(
                    search.any_in(&input),
                    "cannot find type parameter `T` in type `{}`",
                    input.into_token_stream(),
                );
            }
        }

        #[test]
        fn lifetimes() {
            let generics: syn::Generics = parse_quote! { <'a> };
            let search = GenericsSearch::from(&generics);

            for input in [
                parse_quote! { &'a T },
                parse_quote! { &&'a T },
                parse_quote! { Type<'a> },
                parse_quote! { path::Type<'a> },
                parse_quote! { path::<'a>::Type },
                parse_quote! { <Self as Trait<'a>>::Type },
                parse_quote! { <Self as Trait>::Type<'a> },
            ] {
                assert!(
                    search.any_in(&input),
                    "cannot find lifetime parameter `'a` in type `{}`",
                    input.into_token_stream(),
                );
            }
        }

        #[test]
        fn consts() {
            let generics: syn::Generics = parse_quote! { <const N: usize> };
            let search = GenericsSearch::from(&generics);

            for input in [
                parse_quote! { [_; N] },
                parse_quote! { Type<N> },
                #[cfg(feature = "testing-helpers")] // requires `syn/full`
                parse_quote! { Type<{ N }> },
                parse_quote! { path::Type<N> },
                #[cfg(feature = "testing-helpers")] // requires `syn/full`
                parse_quote! { path::Type<{ N }> },
                parse_quote! { path::<N>::Type },
                #[cfg(feature = "testing-helpers")] // requires `syn/full`
                parse_quote! { path::<{ N }>::Type },
                parse_quote! { <Self as Trait<N>>::Type },
                #[cfg(feature = "testing-helpers")] // requires `syn/full`
                parse_quote! { <Self as Trait<{ N }>>::Type },
                parse_quote! { <Self as Trait>::Type<N> },
                #[cfg(feature = "testing-helpers")] // requires `syn/full`
                parse_quote! { <Self as Trait>::Type<{ N }> },
            ] {
                assert!(
                    search.any_in(&input),
                    "cannot find const parameter `N` in type `{}`",
                    input.into_token_stream(),
                );
            }
        }
    }
}

#[cfg(any(feature = "into", feature = "try_into"))]
pub(crate) mod replace_self {
    use syn::{parse_quote, visit_mut::VisitMut};

    /// Extension of a [`syn::DeriveInput`] providing capabilities for `Self` type replacement.
    pub(crate) trait DeriveInputExt {
        /// Replaces `Self` type in fields and trait bounds of this [`syn::DeriveInput`].
        fn replace_self_type(&self) -> Self;
    }

    impl DeriveInputExt for syn::DeriveInput {
        fn replace_self_type(&self) -> Self {
            let mut input = self.clone();
            Visitor::new(&input).visit_derive_input_mut(&mut input);
            input
        }
    }

    /// [`VisitMut`] implementation performing the `Self` type replacement.
    ///
    /// Based on:
    /// <https://github.com/mbrobbel/narrow/blob/v0.11.1/narrow-derive/src/util/self_replace.rs>
    struct Visitor {
        /// [`syn::PathSegment`] representing a type to replace `Self` occurrences with.
        self_ty: syn::PathSegment,
    }

    impl Visitor {
        /// Creates a new `Self` type replacement [`Visitor`] for the provided [`syn::DeriveInput`].
        fn new(input: &syn::DeriveInput) -> Self {
            let ident = &input.ident;
            let (_, ty_generics, _) = input.generics.split_for_impl();
            Self {
                self_ty: parse_quote! { #ident #ty_generics },
            }
        }
    }

    impl VisitMut for Visitor {
        fn visit_derive_input_mut(&mut self, i: &mut syn::DeriveInput) {
            self.visit_generics_mut(&mut i.generics);
            self.visit_data_mut(&mut i.data);
        }

        fn visit_field_mut(&mut self, i: &mut syn::Field) {
            self.visit_type_mut(&mut i.ty);
        }

        fn visit_path_segment_mut(&mut self, i: &mut syn::PathSegment) {
            if i.ident == "Self" {
                *i = self.self_ty.clone();
            } else {
                self.visit_path_arguments_mut(&mut i.arguments);
            }
        }

        fn visit_variant_mut(&mut self, i: &mut syn::Variant) {
            self.visit_fields_mut(&mut i.fields);
        }
    }

    #[cfg(test)]
    mod spec {
        use syn::{parse_quote, DeriveInput};

        use super::DeriveInputExt as _;

        #[test]
        fn replaces_generics() {
            let input: DeriveInput = parse_quote! {
                struct Foo<T, U: Sub<Self>>
                where
                    U: Add<Self>,
                    Self: X,
                    <U as Add<Self>>::Output: X,
                    T: IntoIterator<Item = Self>,
                    [Self; 5]: SomeTrait,
                    <Self as OtherTrait>::Type: Copy;
            };

            let actual = input.replace_self_type();

            let expected: DeriveInput = parse_quote! {
                struct Foo<T, U: Sub<Foo<T, U>>>
                where
                    U: Add<Foo<T, U>>,
                    Foo<T, U>: X,
                    <U as Add<Foo<T, U>>>::Output: X,
                    T: IntoIterator<Item = Foo<T, U>>,
                    [Foo<T, U>; 5]: SomeTrait,
                    <Foo<T, U> as OtherTrait>::Type: Copy;
            };

            assert_eq!(actual, expected);
        }

        #[test]
        fn replaces_struct_named_fields() {
            let input: DeriveInput = parse_quote! {
                struct Foo {
                    a: AddType<Self>,
                    b: <Self as OtherTrait>::Type,
                }
            };

            let actual = input.replace_self_type();

            let expected: DeriveInput = parse_quote! {
                struct Foo {
                    a: AddType<Foo>,
                    b: <Foo as OtherTrait>::Type,
                }
            };

            assert_eq!(actual, expected);
        }

        #[test]
        fn replaces_struct_unnamed_fields() {
            let input: DeriveInput = parse_quote! {
                struct Bar([Self; 5], <Foo as Add<Self>>::Output);
            };

            let actual = input.replace_self_type();

            let expected: DeriveInput = parse_quote! {
                struct Bar([Bar; 5], <Foo as Add<Bar>>::Output);
            };

            assert_eq!(actual, expected);
        }

        #[test]
        fn replaces_enum_fields() {
            let input: DeriveInput = parse_quote! {
                enum E {
                    Foo {
                        a: AddType<Self>,
                        b: <Self as OtherTrait>::Type,
                    },
                    Bar([Self; 5], <Foo as Add<Self>>::Output),
                }
            };

            let actual = input.replace_self_type();

            let expected: DeriveInput = parse_quote! {
                enum E {
                    Foo {
                        a: AddType<E>,
                        b: <E as OtherTrait>::Type,
                    },
                    Bar([E; 5], <Foo as Add<E>>::Output),
                }
            };

            assert_eq!(actual, expected);
        }
    }
}

#[cfg(any(
    feature = "add",
    feature = "add_assign",
    feature = "eq",
    feature = "mul",
    feature = "mul_assign",
))]
pub(crate) mod structural_inclusion {
    //! Helper extensions of [`syn`] types for checking structural inclusion.

    /// Extension of a [`syn::Type`] providing helper methods checking for structural inclusion of
    /// other types.
    pub(crate) trait TypeExt {
        /// Checks whether the provided [`syn::Type`] is contained within this [`syn::Type`]
        /// structurally (part of the actual structure).
        ///
        /// # False positives
        ///
        /// This check naturally gives a false positive when a type parameter is not used directly
        /// in a field, but its associative type does (e.g. `struct Foo<T: Some>(T::Assoc);`). This
        /// is because the structure of the type cannot be scanned by its name only.
        fn contains_type_structurally(&self, needle: &syn::Type) -> bool;
    }

    impl TypeExt for syn::Type {
        fn contains_type_structurally(&self, needle: &Self) -> bool { unreachable!() 











































}
    }

    #[cfg(test)]
    mod type_ext_spec {
        use quote::ToTokens as _;
        use syn::parse_quote;

        use super::TypeExt as _;

        #[test]
        fn contains() {
            for (input, container) in [
                (parse_quote! { Self }, parse_quote! { Self }),
                (parse_quote! { Self }, parse_quote! { (Self) }),
                (parse_quote! { Self }, parse_quote! { (Self,) }),
                (parse_quote! { Self }, parse_quote! { (Self, Foo) }),
                (
                    parse_quote! { Self },
                    parse_quote! { (Foo, Bar, Baz, Self) },
                ),
                (parse_quote! { Self }, parse_quote! { [Self] }),
                (parse_quote! { Self }, parse_quote! { [Self; N] }),
                (parse_quote! { Self }, parse_quote! { *const Self }),
                (parse_quote! { Self }, parse_quote! { *mut Self }),
                (parse_quote! { Self }, parse_quote! { &'a Self }),
                (parse_quote! { Self }, parse_quote! { &'a mut Self }),
                (parse_quote! { Self }, parse_quote! { Box<Self> }),
                (parse_quote! { Self }, parse_quote! { PhantomData<Self> }),
                (parse_quote! { Self }, parse_quote! { Arc<Mutex<Self>> }),
                (
                    parse_quote! { Self },
                    parse_quote! { [*const (&'a [Arc<Mutex<Self>>],); 0] },
                ),
            ] {
                let container: syn::Type = container; // for type inference only
                assert!(
                    container.contains_type_structurally(&input),
                    "cannot find type `{}` in type `{}`",
                    input.into_token_stream(),
                    container.into_token_stream(),
                );
            }
        }

        #[test]
        fn not_contains() {
            for (input, container) in [
                (parse_quote! { Self }, parse_quote! { Foo }),
                (parse_quote! { Self }, parse_quote! { (Foo) }),
                (parse_quote! { Self }, parse_quote! { (Foo,) }),
                (parse_quote! { Self }, parse_quote! { (Foo, Bar, Baz) }),
                (parse_quote! { Self }, parse_quote! { [Foo] }),
                (parse_quote! { Self }, parse_quote! { [Foo; N] }),
                (parse_quote! { Self }, parse_quote! { *const Foo }),
                (parse_quote! { Self }, parse_quote! { *mut Foo }),
                (parse_quote! { Self }, parse_quote! { &'a Foo }),
                (parse_quote! { Self }, parse_quote! { &'a mut Foo }),
                (parse_quote! { Self }, parse_quote! { Box<Foo> }),
                (parse_quote! { Self }, parse_quote! { PhantomData<Foo> }),
                (parse_quote! { Self }, parse_quote! { Arc<Mutex<Foo>> }),
                (
                    parse_quote! { Self },
                    parse_quote! { [*const (&'a [Arc<Mutex<Foo>>],); 0] },
                ),
                (parse_quote! { Self }, parse_quote! { fn(Self) -> Foo }),
                (parse_quote! { Self }, parse_quote! { fn(Foo) -> Self }),
                (parse_quote! { Self }, parse_quote! { impl Foo<Self> }),
                (
                    parse_quote! { Self },
                    parse_quote! { impl Foo<Type = Self> },
                ),
                (parse_quote! { Self }, parse_quote! { dyn Foo<Self> }),
                (
                    parse_quote! { Self },
                    parse_quote! { dyn Sync + Foo<Type = Self> },
                ),
            ] {
                let container: syn::Type = container; // for type inference only
                assert!(
                    !container.contains_type_structurally(&input),
                    "found type `{}` in type `{}`",
                    input.into_token_stream(),
                    container.into_token_stream(),
                );
            }
        }
    }
}

#[cfg(any(
    feature = "add",
    feature = "add_assign",
    feature = "eq",
    feature = "mul",
    feature = "mul_assign",
))]
pub(crate) mod pattern_matching {
    //! Helper extensions of [`syn`] types for pattern matching code generation.

    use proc_macro2::TokenStream;
    use quote::{format_ident, quote};

    #[cfg(any(feature = "add_assign", feature = "eq", feature = "mul_assign"))]
    use crate::utils::HashSet;

    /// Extension of [`syn::Fields`] for pattern matching code generation.
    pub(crate) trait FieldsExt {
        #[cfg(any(feature = "add_assign", feature = "eq", feature = "mul_assign"))]
        /// Generates a pattern for matching these [`syn::Fields`] non-exhaustively (considering the
        /// provided `skipped_indices`) in an arm of a `match` expression.
        ///
        /// All the [`syn::Fields`] will be assigned as `{prefix}{num}` bindings for use.
        fn non_exhaustive_arm_pattern(
            &self,
            prefix: &str,
            skipped_indices: &HashSet<usize>,
        ) -> TokenStream;

        #[cfg(any(feature = "add", feature = "mul"))]
        /// Generates a pattern for matching these [`syn::Fields`] exhaustively in an arm of a
        /// `match` expression.
        ///
        /// All the [`syn::Fields`] will be assigned as `{prefix}{num}` bindings for use.
        fn exhaustive_arm_pattern(&self, prefix: &str) -> TokenStream;
    }

    impl FieldsExt for syn::Fields {
        #[cfg(any(feature = "add_assign", feature = "eq", feature = "mul_assign"))]
        fn non_exhaustive_arm_pattern(
            &self,
            prefix: &str,
            skipped_indices: &HashSet<usize>,
        ) -> TokenStream { unreachable!() 





























}

        #[cfg(any(feature = "add", feature = "mul"))]
        fn exhaustive_arm_pattern(&self, prefix: &str) -> TokenStream { unreachable!() 
















}
    }
}
