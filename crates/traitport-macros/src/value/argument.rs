//! Encode owned arguments and snapshot shared borrowed value arguments.
use proc_macro2::TokenStream;
use quote::quote;
use syn::{FnArg, Pat, Type};

pub struct Argument {
    pub name: syn::Ident,
    pub borrowed_text: bool,
    pub record_element: Option<Type>,
    pub codec: Type,
    pub descriptor: TokenStream,
    pub encode: TokenStream,
    pub fixed_value: Option<TokenStream>,
    pub decode: TokenStream,
    pub pass: TokenStream,
}
impl Argument {
    pub fn parse(argument: &FnArg, borrow_record: bool) -> syn::Result<Self> {
        let FnArg::Typed(arg) = argument else {
            unreachable!()
        };
        let Pat::Ident(pattern) = &*arg.pat else {
            return Err(syn::Error::new_spanned(arg, "use named arguments"));
        };
        if pattern.by_ref.is_some() || pattern.subpat.is_some() {
            return Err(syn::Error::new_spanned(
                pattern,
                "use a plain argument name",
            ));
        }
        let name = &pattern.ident;
        let ty = &arg.ty;
        let mut borrowed_text = false;
        let mut borrowed_decode = None;
        let mut record_element = None;
        let mut fixed_value = Some(quote!(&#name));
        let (owned, tag, encode, pass): (Type, &str, TokenStream, TokenStream) =
            if let Type::Reference(reference) = &**ty {
                if reference.mutability.is_some() || reference.lifetime.is_some() {
                    return Err(syn::Error::new_spanned(reference,"shared value borrows use an elided lifetime; mutable value arguments are not supported yet"));
                }
                match &*reference.elem {
                    Type::Path(p) if p.path.is_ident("str") => {
                        borrowed_text = true;
                        borrowed_decode = Some(
                            quote!(let #name = ::traitport::__private::decode_str(&mut input);),
                        );
                        fixed_value = None;
                        (
                            syn::parse_quote!(::traitport::__private::String),
                            "&str:",
                            quote! {
                                ::traitport::AbiValue::encode(&(#name.len() as u64), &mut bytes);
                                bytes.extend_from_slice(#name.as_bytes());
                            },
                            quote!(#name),
                        )
                    }
                    Type::Slice(slice) => {
                        fixed_value = None;
                        let elem = &slice.elem;
                        if borrow_record {
                            record_element = Some((**elem).clone());
                        }
                        let transport = quote!(<#elem as ::traitport::__private::SliceElement>);
                        borrowed_decode =
                            Some(quote!(let #name = #transport::decode_slice(&mut input);));
                        (
                            syn::parse_quote!(#transport::Codec),
                            "&slice:",
                            quote!(#transport::encode_slice(#name, &mut bytes);),
                            quote!(#name.as_slice()),
                        )
                    }
                    elem => {
                        fixed_value = Some(quote!(#name));
                        (
                            elem.clone(),
                            "&value:",
                            quote!(::traitport::AbiValue::encode(#name, &mut bytes);),
                            quote!(&#name),
                        )
                    }
                }
            } else {
                (
                    (**ty).clone(),
                    "owned:",
                    quote!(::traitport::AbiValue::encode(&#name, &mut bytes);),
                    quote!(#name),
                )
            };
        if borrow_record && record_element.is_none() {
            return Err(syn::Error::new_spanned(
                ty,
                "#[traitport(borrow)] requires a shared slice",
            ));
        }
        let decode = borrowed_decode.unwrap_or_else(
            || quote!(let #name = <#owned as ::traitport::AbiValue>::decode(&mut input);),
        );
        Ok(Self {
            name: name.clone(),
            borrowed_text,
            record_element,
            descriptor: quote! { ::traitport::__private::String::push_str(&mut schema, #tag); ::traitport::__private::String::push_str(&mut schema, &<#owned as ::traitport::AbiValue>::descriptor()); ::traitport::__private::String::push(&mut schema, ','); },
            encode,
            fixed_value,
            decode,
            codec: owned,
            pass,
        })
    }
}
