//! Generate a separate C table for provider states passed to shared methods as a u64.
//! The u64-state@1 table has one C entry per declared method and no destructor.
//! Its factory returns an encoded u64. Shared methods take that word before
//! their ordinary native arguments. The host keeps the word paired with its
//! provider table and image, and only the originating provider interprets it.
use crate::model::{Contract, Receiver, Value};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

pub(super) fn generate(contract: &Contract) -> TokenStream {
    let name = &contract.name;
    let visibility = &contract.visibility;
    let private = format_ident!("__traitport_u64_state_{}", name);
    let ordinary = format_ident!("{}Module", name);
    let module = format_ident!("{}U64Module", name);
    let object = format_ident!("{}U64Object", name);
    let schema = format!("{}|traitport.u64-state@1", contract.schema);
    let mut fields = Vec::new();
    let mut adapters = Vec::new();
    let mut entries = Vec::new();
    let mut calls = Vec::new();
    let mut factory = TokenStream::new();
    for (index, method) in contract.methods.iter().enumerate() {
        let slot = format_ident!("slot_{index}");
        let method_name = &method.name;
        let docs = &method.docs;
        let args: Vec<_> = (0..method.args.len())
            .map(|i| format_ident!("arg{i}"))
            .collect();
        let types: Vec<&Value> = method.args.iter().map(|(_, ty)| ty).collect();
        let rust = types.iter().map(|ty| ty.rust_type());
        let wire: Vec<_> = types.iter().map(|ty| ty.wire_type()).collect();
        let encoded: Vec<_> = types
            .iter()
            .zip(&args)
            .map(|(ty, arg)| ty.encode(arg))
            .collect();
        let decoded = types.iter().zip(&args).map(|(ty, arg)| ty.decode(arg));
        let implementation = quote!(<Implementation as super::#name>::#method_name);
        let codec = quote!(<Implementation as ::traitport::U64State>);
        let bounds = quote!(Implementation: super::#name + ::traitport::U64State);
        entries.push(quote!(#slot: Table::#slot::<Implementation>));
        if method.receiver == Receiver::Factory {
            fields.push(quote!(#slot: unsafe extern "C" fn(#(#wire),*) -> ::core::primitive::u64));
            adapters.push(quote! {
                unsafe extern "C" fn #slot<#bounds>(#(#args: #wire),*) -> ::core::primitive::u64 {
                    #codec::into_u64(#implementation(#(#decoded),*))
                }
            });
            factory = quote! {
                #(#docs)* #[inline]
                pub fn #method_name(&self, #(#args: #rust),*) -> #object<'lib> {
                    let state = unsafe { (self.table.#slot)(#(#encoded),*) };
                    #object { state, table: self.table, thread_bound: ::core::marker::PhantomData }
                }
            };
        } else {
            let result = method
                .result
                .as_ref()
                .map_or_else(|| quote!(()), |ty| quote!(::core::primitive::#ty));
            fields.push(
                quote!(#slot: unsafe extern "C" fn(::core::primitive::u64, #(#wire),*) -> #result),
            );
            adapters.push(quote! {
                unsafe extern "C" fn #slot<#bounds>(state: ::core::primitive::u64, #(#args: #wire),*) -> #result {
                    #implementation(&#codec::from_u64(state), #(#decoded),*)
                }
            });
            let bind = format_ident!("bind_{}", method_name);
            let bound_types = types.iter().map(|ty| ty.rust_type());
            calls.push(quote! {
                #(#docs)* #[inline]
                pub fn #method_name(&self, #(#args: #rust),*) -> #result {
                    unsafe { (self.table.#slot)(self.state, #(#encoded),*) }
                }
                /// Save the encoded state and the method selected from its origin table.
                #[inline]
                pub fn #bind(&self) -> impl ::core::ops::Fn(#(#bound_types),*) -> #result + 'lib + use<'lib> {
                    let state = self.state;
                    let invoke = self.table.#slot;
                    let thread_bound = self.thread_bound;
                    move |#(#args),*| {
                        // A bound method retains the erased receiver's thread affinity.
                        let _affinity = &thread_bound;
                        unsafe { invoke(state, #(#encoded),*) }
                    }
                }
            });
        }
    }
    quote! {
        #[allow(unused_imports)]
        #visibility use #private::{#module, #object};
        #[allow(non_snake_case)]
        mod #private {
            #[repr(C)]
            struct Table { #(#fields,)* }
            impl Table { #(#adapters)* }
            #[derive(Clone, Copy)]
            pub struct #module<'lib> { table: &'lib Table }
            impl<'lib> ::core::convert::TryFrom<::traitport::Module<'lib>> for #module<'lib> {
                type Error = ::traitport::BindError;
                fn try_from(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, Self::Error> {
                    let raw = module.resolve(#schema)?;
                    Ok(Self { table: unsafe { &*raw.cast::<Table>() } })
                }
            }
            impl<'lib> #module<'lib> { #factory }
            pub struct #object<'lib> {
                state: ::core::primitive::u64,
                table: &'lib Table,
                thread_bound: ::core::marker::PhantomData<*mut ()>,
            }
            impl<'lib> #object<'lib> { #(#calls)* }
            impl<Implementation: super::#name + ::traitport::U64State>
                ::traitport::__private::U64StateExport<Implementation> for super::#ordinary<'_> {
                const EXPORT: ::traitport::__private::Export = {
                    let table: &'static Table = const { &Table { #(#entries,)* } };
                    unsafe { ::traitport::__private::Export::new(#schema, (table as *const Table).cast()) }
                };
            }
        }
    }
}
