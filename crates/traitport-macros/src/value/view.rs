//! Generate host callbacks that borrow a result while its reply buffer is alive.
pub mod payload;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::BTreeSet;
use syn::{ext::IdentExt, parse_quote, Attribute, Ident, ItemTrait, Signature, TraitItem, Type};

pub struct ReplyViews {
    names: BTreeSet<String>,
    methods: Vec<TokenStream>,
}

impl ReplyViews {
    pub fn new(item: &ItemTrait) -> Self {
        let names = item
            .items
            .iter()
            .filter_map(|item| match item {
                TraitItem::Fn(method) => Some(method.sig.ident.unraw().to_string()),
                _ => None,
            })
            .collect();
        Self {
            names,
            methods: Vec::new(),
        }
    }

    pub fn take_name(&mut self, attrs: &mut Vec<Attribute>) -> syn::Result<Option<Ident>> {
        let Some(index) = attrs
            .iter()
            .position(|attr| attr.path().is_ident("traitport"))
        else {
            return Ok(None);
        };
        let attr = attrs.remove(index);
        let name = attr.parse_args_with(|input: syn::parse::ParseStream| {
            let key: Ident = input.parse()?;
            if key != "view" {
                return Err(syn::Error::new_spanned(key, "expected view = method_name"));
            }
            input.parse::<syn::Token![=]>()?;
            input.parse::<Ident>()
        })?;
        if !self.names.insert(name.unraw().to_string()) {
            return Err(syn::Error::new_spanned(
                name,
                "reply view needs a distinct method name",
            ));
        }
        Ok(Some(name))
    }

    pub fn add(
        &mut self,
        name: Ident,
        sig: &Signature,
        result: &Type,
        call: &TokenStream,
    ) -> Signature {
        // Keep the callback's return type distinct from user types in the signature.
        let spelling = quote!(#sig).to_string();
        let mut generic = "__TraitPortViewOutput".to_owned();
        while spelling.contains(&generic) {
            generic.push('_');
        }
        let output = format_ident!("{generic}");
        let mut sig = sig.clone();
        sig.ident = name;
        sig.generics.params.push(parse_quote!(#output));
        sig.inputs.push(parse_quote!(consume: impl ::core::ops::FnOnce(&<#result as ::traitport::AbiValueView>::View) -> #output));
        sig.output = parse_quote!(-> #output);
        self.methods.push(quote! {
            /// Read the result within this callback while the plugin owns the reply buffer.
            pub #sig {
                #call
                consume(<#result as ::traitport::AbiValueView>::decode_view(
                    &mut ::traitport::__private::CallBuffer::as_slice(&reply)
                ))
            }
        });
        sig
    }

    pub fn generate(self, object: &Ident, scoped: &Ident) -> TokenStream {
        let methods = self.methods;
        if methods.is_empty() {
            return TokenStream::new();
        }
        quote! {
            impl #object<'_> { #(#methods)* }
            impl #scoped<'_, '_> { #(#methods)* }
        }
    }
}
