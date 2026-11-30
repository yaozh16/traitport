//! Derive field-based value encoding without exposing a Rust struct layout.
mod owned;
use proc_macro2::TokenStream;
use quote::quote;
use syn::{Data, DeriveInput, Fields, Result};

fn members(data: &syn::DataStruct) -> impl Iterator<Item = (syn::Member, &syn::Type)> {
    data.fields.iter().enumerate().map(|(i, field)| {
        let member = field
            .ident
            .clone()
            .map(syn::Member::Named)
            .unwrap_or_else(|| syn::Member::Unnamed(syn::Index::from(i)));
        (member, &field.ty)
    })
}

pub fn record(item: DeriveInput) -> Result<TokenStream> {
    let canonical = owned::expand(item.clone(), "AbiRecord")?;
    let name = &item.ident;
    let Data::Struct(data) = &item.data else {
        unreachable!()
    };
    let count = data.fields.len();
    let fields = members(data).map(|(member, ty)| {
        quote! { ::traitport::__private::RecordLayout::field::<#ty>(layout, ::core::mem::offset_of!(Self, #member)); }
    });
    Ok(quote! {
        #canonical
        unsafe impl ::traitport::AbiRecord for #name {
            fn describe_layout(layout: &mut ::traitport::__private::RecordLayout) {
                ::traitport::__private::RecordLayout::structure::<Self>(layout, #count);
                #(#fields)*
            }
        }
    })
}

pub fn expand(item: DeriveInput) -> Result<TokenStream> {
    expand_with(item, TokenStream::new())
}

pub fn owned(item: DeriveInput) -> Result<TokenStream> {
    owned::expand(item, "AbiOwned")
}

fn expand_with(item: DeriveInput, capabilities: TokenStream) -> Result<TokenStream> {
    let name = &item.ident;
    if !item.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &item.generics,
            "AbiValue currently requires a concrete record",
        ));
    }
    let Data::Struct(data) = &item.data else {
        return Err(syn::Error::new_spanned(name, "derive AbiValue on a struct"));
    };
    let fields: Vec<_> = members(data).collect();
    let description = fields.iter().map(|(member, ty)| {
        quote! {
            ::traitport::__private::String::push_str(&mut schema, ::core::concat!(::core::stringify!(#member), ":"));
            ::traitport::__private::String::push_str(&mut schema, &<#ty as ::traitport::AbiValue>::descriptor());
            ::traitport::__private::String::push(&mut schema, ';');
        }
    });
    let types = fields.iter().map(|(_, ty)| ty);
    let sizes = fields.iter().map(|(member, ty)| {
        quote! {
            let size = size.checked_add(
                ::traitport::__private::argument_width::<#ty>()
                    .or_else(|| ::traitport::AbiValue::reply_size(&self.#member))?
            )?;
        }
    });
    let encode = fields.iter().map(|(member, _)| {
        quote! {
            ::traitport::AbiValue::encode(&self.#member, output);
        }
    });
    let decode = fields.iter().map(|(member, ty)| {
        quote! {
            #member: <#ty as ::traitport::AbiValue>::decode(input)
        }
    });
    let construct = match &data.fields {
        Fields::Unit => quote!(Self),
        _ => quote!(Self { #(#decode),* }),
    };
    Ok(quote! {
        impl ::traitport::AbiValue for #name {
            const INDEPENDENT_ENCODING: bool = true #(&& <#types as ::traitport::AbiValue>::INDEPENDENT_ENCODING)*;
            #capabilities
            fn reply_size(&self) -> ::core::option::Option<usize> {
                // Unknown fields retain the ordinary encoder's buffer growth.
                let size = 0usize;
                #(#sizes)*
                ::core::option::Option::Some(size)
            }
            fn descriptor() -> ::traitport::__private::String {
                let mut schema = ::traitport::__private::String::from(::core::concat!("record:", ::core::stringify!(#name), "{"));
                #(#description)*
                ::traitport::__private::String::push(&mut schema, '}');
                schema
            }
            fn encode(&self, output: &mut ::traitport::__private::Vec<u8>) { #(#encode)* }
            fn decode(input: &mut &[u8]) -> Self { #construct }
        }
    })
}
