//! Generate an optional directory for application-defined operations on one ordinary object.
//! The operations@1 suffix is followed by each operation's version and method
//! descriptor. The complete group must match. Its directory begins with the
//! ordinary table and appends operation entries in declaration order, using the
//! same receiver representation as that table's factory, methods and destructor.
//! Default bodies are compiled in the provider, which owns their side effects.
use crate::model::{Contract, Receiver};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

pub(super) fn generate(contract: &Contract) -> (TokenStream, TokenStream) {
    if contract.operations.is_empty() {
        return (TokenStream::new(), TokenStream::new());
    }
    let name = &contract.name;
    let visibility = &contract.visibility;
    let private = format_ident!("__traitport_{}", name);
    let base = format_ident!("{}Module", name);
    let object = format_ident!("{}Object", name);
    let module = format_ident!("{}OperationsModule", name);
    let owner = format_ident!("{}OperationsObject", name);
    let provider = format_ident!("{}Operations", name);
    let mut schema = format!("{}|traitport.operations@1", contract.schema);
    let mut fields = Vec::new();
    let mut entries = Vec::new();
    let mut adapters = Vec::new();
    let mut calls = Vec::new();
    let mut factory = TokenStream::new();
    let declarations = contract.operations.iter().map(|op| &op.declaration);

    for method in &contract.methods {
        let method_name = &method.name;
        let docs = &method.docs;
        let ids: Vec<_> = (0..method.args.len())
            .map(|i| format_ident!("arg{i}"))
            .collect();
        let types: Vec<_> = method.args.iter().map(|(_, v)| v.rust_type()).collect();
        if method.receiver == Receiver::Factory {
            factory = quote! {
                #(#docs)* #[inline]
                pub fn #method_name(&self, #(#ids: #types),*) -> #owner<'lib> {
                    let base = #base { table: &self.directory.base };
                    #owner { object: base.#method_name(#(#ids),*), entries: &self.directory.entries }
                }
            };
            continue;
        }
        let bind = format_ident!("bind_{}", method_name);
        let (borrow, callable) = if method.receiver == Receiver::Exclusive {
            (quote!(&mut), quote!(FnMut))
        } else {
            (quote!(&), quote!(Fn))
        };
        let result = method
            .result
            .as_ref()
            .map_or_else(|| quote!(()), |v| quote!(::core::primitive::#v));
        // Forward base borrows without exposing a replaceable underlying object.
        calls.push(quote! {
            #(#docs)* #[inline]
            pub fn #method_name(#borrow self, #(#ids: #types),*) -> #result {
                self.object.#method_name(#(#ids),*)
            }
            #[inline]
            pub fn #bind(#borrow self) -> impl ::core::ops::#callable(#(#types),*) -> #result + '_ {
                self.object.#bind()
            }
        });
    }
    for (i, operation) in contract.operations.iter().enumerate() {
        let method = &operation.method;
        let docs = &method.docs;
        let method_name = &method.name;
        schema.push_str(&format!("|v{}{}", operation.version, method.descriptor()));
        let slot = format_ident!("slot_{}", i);
        let ids: Vec<_> = (0..method.args.len())
            .map(|i| format_ident!("arg{i}"))
            .collect();
        let types: Vec<_> = method.args.iter().map(|(_, v)| v).collect();
        let rust = types.iter().map(|v| v.rust_type());
        let wire: Vec<_> = types.iter().map(|v| v.wire_type()).collect();
        let decoded = types.iter().zip(&ids).map(|(v, id)| v.decode(id));
        let encoded = types.iter().zip(&ids).map(|(v, id)| v.encode(id));
        let result = method
            .result
            .as_ref()
            .map_or_else(|| quote!(()), |v| quote!(::core::primitive::#v));
        let (borrow, access) = if method.receiver == Receiver::Exclusive {
            (quote!(&mut), quote!(get_mut))
        } else {
            (quote!(&), quote!(get))
        };
        let state = quote!(#borrow ::traitport::__private::Storage);
        fields.push(quote!(#slot: unsafe extern "C" fn(#state, #(#wire),*) -> #result));
        entries.push(quote!(#slot: Self::#slot::<Implementation>));
        adapters.push(quote! {
            unsafe extern "C" fn #slot<Implementation: super::#provider + 'static>(
                state: #state, #(#ids: #wire),*
            ) -> #result {
                // The base factory and this operation belong to the same concrete implementation.
                <Implementation as super::#provider>::#method_name(
                    unsafe { state.#access::<Implementation>() }, #(#decoded),*
                )
            }
        });
        calls.push(quote! {
            #(#docs)* #[inline]
            pub fn #method_name(#borrow self, #(#ids: #rust),*) -> #result {
                unsafe { (self.entries.#slot)(#borrow self.object.state, #(#encoded),*) }
            }
        });
    }
    let api = quote! {
        /// Optional operations executed on the concrete provider receiver.
        #visibility trait #provider: #name { #(#declarations)* }
        #[allow(unused_imports)]
        #visibility use #private::{#module, #owner};
    };
    let items = quote! {
        #[repr(C)] struct Operations { #(#fields,)* }
        impl Operations {
            const fn new<Implementation: super::#provider + 'static>() -> Self {
                Self { #(#entries,)* }
            }
            #(#adapters)*
        }
        #[repr(C)] struct OperationsDirectory { base: Table, entries: Operations }
        impl #base<'_> {
            #[doc(hidden)]
            pub const fn export_operations<Implementation: super::#provider + 'static>() -> ::traitport::__private::Export {
                let dir: &'static OperationsDirectory = const { &OperationsDirectory {
                    base: Table::for_implementation::<Implementation>(),
                    entries: Operations::new::<Implementation>(),
                } };
                unsafe { ::traitport::__private::Export::new(#schema, (dir as *const OperationsDirectory).cast()) }
            }
        }
        /// A factory whose regular methods and optional operations share their provider object.
        #[derive(Clone, Copy)] pub struct #module<'lib> { directory: &'lib OperationsDirectory }
        impl<'lib> ::core::convert::TryFrom<::traitport::Module<'lib>> for #module<'lib> {
            type Error = ::traitport::BindError;
            fn try_from(module: ::traitport::Module<'lib>) -> Result<Self, Self::Error> {
                let table = module.resolve(#schema)?;
                Ok(Self { directory: unsafe { &*table.cast::<OperationsDirectory>() } })
            }
        }
        impl<'lib> #module<'lib> { #factory }
        pub struct #owner<'lib> { object: #object<'lib>, entries: &'lib Operations }
        impl #owner<'_> { #(#calls)* }
    };
    (api, items)
}
