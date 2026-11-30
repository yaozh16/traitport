//! Derive an owned record's checked native contract and ordinary value codec.
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{punctuated::Punctuated, Data, DeriveInput, Fields, Meta, Result, Token};

pub(super) fn expand(item: DeriveInput, derive_name: &str) -> Result<TokenStream> {
    let name = &item.ident;
    let Data::Struct(data) = &item.data else {
        return Err(syn::Error::new_spanned(
            name,
            format!("derive {derive_name} on a struct"),
        ));
    };
    let mut repr_c = false;
    for attr in item
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("repr"))
    {
        for repr in attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated)? {
            match repr {
                Meta::Path(path) if path.is_ident("C") => repr_c = true,
                Meta::List(list) if list.path.is_ident("align") => (),
                other => {
                    return Err(syn::Error::new_spanned(
                        other,
                        format!("{derive_name} requires repr(C) with optional align"),
                    ))
                }
            }
        }
    }
    if !repr_c {
        return Err(syn::Error::new_spanned(
            name,
            format!("{derive_name} requires #[repr(C)]"),
        ));
    }

    let fields: Vec<_> = super::members(data).collect();
    let count = fields.len();
    let types = fields.iter().map(|(_, ty)| ty);
    let descriptions = fields.iter().map(|(member, ty)| {
        quote! {
            let field = <#ty as ::traitport::AbiValue>::NATIVE.unwrap().descriptor();
            ::core::fmt::Write::write_fmt(&mut schema, ::core::format_args!(
                "offset={};type={}:",
                ::core::mem::offset_of!(Self, #member), field.len(),
            )).unwrap();
            ::traitport::__private::String::push_str(&mut schema, &field);
            ::traitport::__private::String::push(&mut schema, ';');
        }
    });
    let capabilities = quote! {
        const NATIVE: ::core::option::Option<::traitport::__private::NativeType<Self>> =
            if true #(&& <#types as ::traitport::AbiValue>::NATIVE.is_some())* {
                // C field offsets and recursively approved fields define this layout.
                ::core::option::Option::Some(unsafe {
                    ::traitport::__private::NativeType::new(|| {
                        let mut schema = ::traitport::__private::String::new();
                        ::core::fmt::Write::write_fmt(&mut schema, ::core::format_args!(
                            "owned-record@1(size={};align={};fields={};",
                            ::core::mem::size_of::<Self>(),
                            ::core::mem::align_of::<Self>(),
                            #count,
                        )).unwrap();
                        #(#descriptions)*
                        ::traitport::__private::String::push(&mut schema, ')');
                        schema
                    })
                })
            } else {
                ::core::option::Option::None
            };
    };

    let bindings: Vec<_> = (0..count)
        .map(|index| format_ident!("__traitport_field_{index}"))
        .collect();
    let members = fields.iter().map(|(member, _)| member);
    let types = fields.iter().map(|(_, ty)| ty);
    let pattern = match &data.fields {
        Fields::Unit => quote!(#name),
        _ => quote!(#name { #(#members: #bindings),* }),
    };
    let no_drop = quote! {
        const _: () = {
            // Moving every field forbids a destructor that depends on the record.
            #[allow(dead_code)]
            fn __traitport_move_fields(value: #name) -> (#(#types,)*) {
                let #pattern = value;
                (#(#bindings,)*)
            }

            // Empty and Copy-only records also must not implement a custom Drop.
            trait __TraitPortWithoutDrop<Marker> {
                fn check() {}
            }
            impl<T: ?Sized> __TraitPortWithoutDrop<()> for T {}
            struct __TraitPortHasDrop;
            #[allow(drop_bounds)]
            impl<T: ?Sized + ::core::ops::Drop> __TraitPortWithoutDrop<__TraitPortHasDrop> for T {}
            let _ = <#name as __TraitPortWithoutDrop<_>>::check;
        };
    };
    let canonical = super::expand_with(item, capabilities)?;
    Ok(quote! {
        #canonical
        #no_drop
    })
}
