//! Generate optional operations that construct, call and drop within one image.
use crate::model::{Contract, Receiver};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

pub fn generate(contract: &Contract) -> TokenStream {
    let name = &contract.name;
    let visibility = &contract.visibility;
    let binding = format_ident!("{}Transient", name);
    let private = format_ident!("__traitport_transient_{}", name);
    // A separate descriptor leaves the persistent object ABI unchanged.
    let schema = format!("{}|traitport.transient@1", contract.schema);
    let factory = contract
        .methods
        .iter()
        .find(|m| m.receiver == Receiver::Factory)
        .unwrap();
    let factory_name = &factory.name;
    let mut fields = Vec::new();
    let mut adapters = Vec::new();
    let mut entries = Vec::new();
    let mut calls = Vec::new();
    for (index, method) in contract.methods.iter().enumerate() {
        if method.receiver == Receiver::Factory {
            continue;
        }
        let method_name = &method.name;
        let slot = format_ident!("slot_{index}");
        let values = factory
            .args
            .iter()
            .chain(&method.args)
            .map(|(_, v)| v)
            .collect::<Vec<_>>();
        let wire_types = values.iter().map(|v| v.wire_type()).collect::<Vec<_>>();
        let wire_names = (0..values.len())
            .map(|i| format_ident!("arg{i}"))
            .collect::<Vec<_>>();
        let decoded = values
            .iter()
            .zip(&wire_names)
            .map(|(v, id)| v.decode(id))
            .collect::<Vec<_>>();
        let (factory_values, method_values) = decoded.split_at(factory.args.len());
        let factory_types = factory.args.iter().map(|(_, v)| v.rust_type());
        let method_types = method.args.iter().map(|(_, v)| v.rust_type());
        let encoded = values.iter().enumerate().map(|(i, value)| {
            let (tuple, offset) = if i < factory.args.len() {
                (quote!(factory), i)
            } else {
                (quote!(arguments), i - factory.args.len())
            };
            let offset = syn::Index::from(offset);
            value.encode(quote!(#tuple.#offset))
        });
        let result = method
            .result
            .as_ref()
            .map_or_else(|| quote!(()), |ty| quote!(::core::primitive::#ty));
        let (mutable, borrow) = if method.receiver == Receiver::Exclusive {
            (quote!(mut), quote!(&mut))
        } else {
            (quote!(), quote!(&))
        };
        fields.push(quote!(#slot: unsafe extern "C" fn(#(#wire_types),*) -> #result));
        entries.push(quote!(#slot: Table::#slot::<Implementation>));
        adapters.push(quote! {
            unsafe extern "C" fn #slot<Implementation: super::#name + 'static>(
                #(#wire_names: #wire_types),*
            ) -> #result {
                // The concrete local needs no erased storage or origin heap allocation.
                // Rust runs its destructor exactly once before this call returns.
                let #mutable state = <Implementation as super::#name>::#factory_name(#(#factory_values),*);
                <Implementation as super::#name>::#method_name(#borrow state, #(#method_values),*)
            }
        });
        calls.push(quote! {
            /// Construct a fresh instance, call this method, then destroy it in the plugin.
            #[inline]
            pub fn #method_name(&self, factory: (#(#factory_types,)*), arguments: (#(#method_types,)*)) -> #result {
                unsafe { (self.table.#slot)(#(#encoded),*) }
            }
        });
    }
    quote! {
        #[allow(unused_imports)]
        #visibility use #private::#binding;
        #[allow(non_snake_case)]
        mod #private {
            #[repr(C)]
            struct Table { #(#fields,)* }
            impl Table { #(#adapters)* }
            /// Each call owns a fresh instance wholly inside the originating plugin.
            #[derive(Clone, Copy)]
            pub struct #binding<'lib> { table: &'lib Table }
            impl<'lib> ::core::convert::TryFrom<::traitport::Module<'lib>> for #binding<'lib> {
                type Error = ::traitport::BindError;
                fn try_from(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, Self::Error> {
                    let raw = module.resolve(#schema)?;
                    Ok(Self { table: unsafe { &*raw.cast::<Table>() } })
                }
            }
            impl #binding<'_> { #(#calls)* }
            pub(super) const fn export<Implementation: super::#name + 'static>() -> ::traitport::__private::Export {
                let table: &'static Table = const { &Table { #(#entries,)* } };
                unsafe { ::traitport::__private::Export::new(#schema, (table as *const Table).cast()) }
            }
        }
    }
}
