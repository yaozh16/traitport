//! Stable native argument signatures and their borrow or ownership transfers.
use crate::value::Argument;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, Signature, Type};

#[derive(Default)]
pub struct Wire {
    pub types: Vec<TokenStream>,
    pub sources: Vec<syn::Ident>,
    pub names: Vec<syn::Ident>,
    pub prepare: Vec<TokenStream>,
    pub values: Vec<TokenStream>,
    pub decode: Vec<TokenStream>,
    pub description: Vec<TokenStream>,
    pub capable: Vec<TokenStream>,
}

impl Wire {
    pub fn new(sig: &Signature, args: &[Argument]) -> Self {
        let mut wire = Self::default();
        for (index, (input, arg)) in sig.inputs.iter().skip(1).zip(args).enumerate() {
            let FnArg::Typed(input) = input else {
                unreachable!()
            };
            let name = &arg.name;
            let ty = &input.ty;
            let source = format_ident!("__traitport_source_{}", index);
            wire.sources.push(source.clone());
            wire.names.push(name.clone());
            match &**ty {
                Type::Reference(reference) => match &*reference.elem {
                    Type::Path(path) if path.path.is_ident("str") => {
                        wire.types
                            .push(quote!(::traitport::__private::Utf8View<'_>));
                        wire.description
                            .push(quote!(schema.push_str("utf8-value-v1;");));
                        wire.values
                            .push(quote!(::traitport::__private::Utf8View::new(#name)));
                        wire.decode.push(quote!(let #name = #source.as_str();));
                    }
                    Type::Slice(slice) => {
                        let element = &slice.elem;
                        wire.types
                            .push(quote!(::traitport::__private::Slice<'_, #element>));
                        wire.description.push(quote! {
                            schema.push_str("slice-value-v1:");
                            ::traitport::__private::native_field::<#element>(&mut schema)?;
                        });
                        wire.capable
                            .push(quote!(<#element as ::traitport::AbiValue>::NATIVE.is_some()));
                        wire.values
                            .push(quote!(::traitport::__private::Slice::new(#name)));
                        wire.decode.push(quote!(let #name = #source.as_slice();));
                    }
                    element => {
                        wire.types.push(quote!(*mut ()));
                        wire.description.push(quote! {
                            schema.push_str("borrow:");
                            ::traitport::__private::native_field::<#element>(&mut schema)?;
                        });
                        wire.capable
                            .push(quote!(<#element as ::traitport::AbiValue>::NATIVE.is_some()));
                        wire.values
                            .push(quote!((#name as *const #element).cast_mut().cast()));
                        wire.decode
                            .push(quote!(let #name = unsafe { &*#source.cast::<#element>() };));
                    }
                },
                _ => {
                    wire.capable
                        .push(quote!(<#ty as ::traitport::AbiValue>::NATIVE.is_some()));
                    // Transfer one owned value. The provider consumes it exactly once.
                    wire.prepare
                        .push(quote!(let mut #name = ::core::mem::ManuallyDrop::new(#name);));
                    if let Some(primitive) = Self::primitive(ty) {
                        wire.types.push(quote!(#primitive));
                        wire.description.push(quote! {
                            schema.push_str("scalar-value-v1:");
                            let actual = <#ty as ::traitport::AbiValue>::NATIVE?;
                            let primitive = <#primitive as ::traitport::AbiValue>::NATIVE?;
                            // A primitive spelling may be shadowed by a user type. Only
                            // equal native contracts authorize its by-value representation.
                            if actual.descriptor() != primitive.descriptor() { return ::core::option::Option::None; }
                            ::traitport::__private::native_field::<#primitive>(&mut schema)?;
                        });
                        wire.values.push(quote!(unsafe { (&*#name as *const #ty).cast::<#primitive>().read_unaligned() }));
                        wire.decode.push(quote!(let #name = unsafe { (&#source as *const #primitive).cast::<#ty>().read_unaligned() };));
                    } else {
                        wire.types.push(quote!(*mut ()));
                        wire.description.push(quote! {
                            schema.push_str("owned:");
                            ::traitport::__private::native_field::<#ty>(&mut schema)?;
                        });
                        wire.values.push(quote!((&mut *#name as *mut #ty).cast()));
                        wire.decode
                            .push(quote!(let #name = unsafe { #source.cast::<#ty>().read() };));
                    }
                }
            }
        }
        wire
    }

    fn primitive(ty: &Type) -> Option<TokenStream> {
        let Type::Path(path) = ty else {
            return None;
        };
        if path.qself.is_some() {
            return None;
        }
        let segments: Vec<_> = path.path.segments.iter().collect();
        if segments.iter().any(|segment| !segment.arguments.is_empty()) {
            return None;
        }
        if segments.len() != 1
            && !(segments.len() == 3
                && (segments[0].ident == "core" || segments[0].ident == "std")
                && segments[1].ident == "primitive")
        {
            return None;
        }
        let name = &segments.last()?.ident;
        match name.to_string().as_str() {
            "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64" | "usize" | "isize"
            | "f32" | "f64" | "bool" => Some(quote!(::core::primitive::#name)),
            _ => None,
        }
    }

    pub fn call(&self, result: &Type) -> TokenStream {
        let Self {
            types,
            prepare,
            values,
            ..
        } = self;
        quote! {
            if let ::core::option::Option::Some(call) = __traitport_binding.native[__traitport_method] {
                #(#prepare)*
                // The native descriptor includes argument representations and the
                // reply signature. Restore only that negotiated C function type.
                if let ::core::option::Option::Some((width, _)) = <#result as ::traitport::AbiValue>::SCALAR_RETURN {
                    let call = unsafe { ::core::mem::transmute::<unsafe extern "C" fn(),
                        unsafe extern "C" fn(*mut (), #(#types,)*) -> ::core::primitive::u64>(call) };
                    let word = unsafe { call(__traitport_state, #(#values),*) };
                    return <#result as ::traitport::AbiValue>::decode(&mut &word.to_le_bytes()[..width]);
                }
                if <#result as ::traitport::AbiValue>::INLINE_RETURN.is_some() {
                    let call = unsafe { ::core::mem::transmute::<unsafe extern "C" fn(),
                        unsafe extern "C" fn(*mut (), #(#types,)*) -> ::traitport::__private::InlineReply>(call) };
                    return unsafe { call(__traitport_state, #(#values),*) }.decode::<#result>();
                }
                let call = unsafe { ::core::mem::transmute::<unsafe extern "C" fn(),
                    unsafe extern "C" fn(*mut (), #(#types,)* *mut (), ::traitport::__private::ReplyMode) -> ::core::primitive::u64>(call) };
                let binding = __traitport_binding.automatic[__traitport_method].unwrap();
                return unsafe { binding.receive::<#result>(|output, mode| {
                    call(__traitport_state, #(#values,)* output, mode)
                }) };
            }
        }
    }
}
