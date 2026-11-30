//! Provider-owned vectors keep large private states contiguous behind indexed calls.
use crate::model::{Contract, Receiver};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

pub fn generate(contract: &Contract) -> TokenStream {
    let name = &contract.name;
    let visibility = &contract.visibility;
    let module = format_ident!("{}PackedModule", name);
    let collection = format_ident!("{}PackedCollection", name);
    let private = format_ident!("__traitport_packed_{}", name);
    let schema = format!("{}|traitport.packed@1", contract.schema);
    let mut fields = Vec::new();
    let mut entries = Vec::new();
    let mut adapters = Vec::new();
    let mut calls = Vec::new();
    let mut bindings = Vec::new();
    for (index, method) in contract.methods.iter().enumerate() {
        let method_name = &method.name;
        let slot = format_ident!("slot_{index}");
        let ids: Vec<_> = (0..method.args.len())
            .map(|i| format_ident!("arg{i}"))
            .collect();
        let types: Vec<_> = method.args.iter().map(|(_, v)| v.rust_type()).collect();
        let wire: Vec<_> = method.args.iter().map(|(_, v)| v.wire_type()).collect();
        let decoded: Vec<_> = method
            .args
            .iter()
            .zip(&ids)
            .map(|((_, v), id)| v.decode(id))
            .collect();
        let encoded: Vec<_> = method
            .args
            .iter()
            .zip(&ids)
            .map(|((_, v), id)| v.encode(id))
            .collect();
        entries.push(quote!(#slot: Table::#slot::<Implementation>));
        if method.receiver == Receiver::Factory {
            fields.push(quote!(#slot: unsafe extern "C" fn(*mut (), #(#wire),*) -> usize));
            adapters.push(quote! {
                unsafe extern "C" fn #slot<Implementation: super::#name + 'static>(
                    state: *mut (), #(#ids: #wire),*
                ) -> usize {
                    let states = unsafe { &mut *state.cast::<::traitport::__private::Vec<Implementation>>() };
                    let value = <Implementation as super::#name>::#method_name(#(#decoded),*);
                    let index = states.len();
                    states.push(value);
                    index
                }
            });
            calls.push(quote! {
                /// Append private state in the provider and return its stable index.
                #[inline]
                pub fn #method_name(&mut self, #(#ids: #types),*) -> usize {
                    unsafe { (self.table.#slot)(self.state, #(#encoded),*) }
                }
            });
        } else {
            let result = method
                .result
                .as_ref()
                .map_or_else(|| quote!(()), |ty| quote!(::core::primitive::#ty));
            let (borrow, collection_borrow, callable) = if method.receiver == Receiver::Exclusive {
                (quote!(&mut), quote!(&'a mut), quote!(FnMut))
            } else {
                (quote!(&), quote!(&'a), quote!(Fn))
            };
            let bind = format_ident!("bind_{}", method_name);
            fields.push(quote!(#slot: unsafe extern "C" fn(*mut (), usize, #(#wire),*) -> #result));
            adapters.push(quote! {
                unsafe extern "C" fn #slot<Implementation: super::#name + 'static>(
                    state: *mut (), index: usize, #(#ids: #wire),*
                ) -> #result {
                    let states = unsafe { #borrow *state.cast::<::traitport::__private::Vec<Implementation>>() };
                    // Indexing checks the provider's actual length before constructing a borrow.
                    <Implementation as super::#name>::#method_name(#borrow states[index], #(#decoded),*)
                }
            });
            calls.push(quote! {
                #[inline]
                pub fn #method_name(#borrow self, index: usize, #(#ids: #types),*) -> #result {
                    unsafe { (self.table.#slot)(self.state, index, #(#encoded),*) }
                }
            });
            bindings.push(quote! {
                /// Bind this provider's indexed method for the collection borrow.
                #[inline]
                pub fn #bind<'a>(&'a self, collection: #collection_borrow #collection<'lib>)
                    -> Option<impl ::core::ops::#callable(usize, #(#types),*) -> #result + 'a>
                {
                    if !::core::ptr::eq(self.table, collection.table) { return None; }
                    let state = collection.state;
                    let invoke = self.table.#slot;
                    Some(move |index: usize, #(#ids: #types),*| unsafe { invoke(state, index, #(#encoded),*) })
                }
            });
        }
    }
    quote! {
        #[allow(unused_imports)]
        #visibility use #private::{#module, #collection};
        #[allow(non_snake_case)]
        mod #private {
            #[repr(C)]
            struct Table {
                allocate: unsafe extern "C" fn(usize) -> *mut (),
                destroy: unsafe extern "C" fn(*mut ()),
                #(#fields,)*
            }
            impl Table {
                unsafe extern "C" fn allocate<Implementation>(capacity: usize) -> *mut () {
                    let states = ::traitport::__private::Vec::<Implementation>::with_capacity(capacity);
                    ::traitport::__private::Box::into_raw(::traitport::__private::Box::new(states)).cast()
                }
                unsafe extern "C" fn destroy<Implementation>(state: *mut ()) {
                    // Both vector allocations and every element are released by their origin image.
                    unsafe { drop(::traitport::__private::Box::from_raw(state.cast::<::traitport::__private::Vec<Implementation>>())) }
                }
                #(#adapters)*
            }
            #[derive(Clone, Copy)]
            pub struct #module<'lib> { table: &'lib Table }
            impl<'lib> ::core::convert::TryFrom<::traitport::Module<'lib>> for #module<'lib> {
                type Error = ::traitport::BindError;
                fn try_from(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, Self::Error> {
                    let raw = module.resolve(#schema)?;
                    Ok(Self { table: unsafe { &*raw.cast::<Table>() } })
                }
            }
            impl<'lib> #module<'lib> {
                /// Reserve capacity in a provider-owned vector. Appending may grow it.
                pub fn collection(&self, capacity: usize) -> #collection<'lib> {
                    #collection { state: unsafe { (self.table.allocate)(capacity) }, table: self.table }
                }
                #(#bindings)*
            }
            // The raw pointer prevents Send/Sync for an erased, potentially thread-local type.
            pub struct #collection<'lib> { state: *mut (), table: &'lib Table }
            impl #collection<'_> { #(#calls)* }
            impl ::core::ops::Drop for #collection<'_> {
                fn drop(&mut self) { unsafe { (self.table.destroy)(self.state) } }
            }
            pub(super) const fn export<Implementation: super::#name + 'static>() -> ::traitport::__private::Export {
                let table: &'static Table = const { &Table {
                    allocate: Table::allocate::<Implementation>, destroy: Table::destroy::<Implementation>, #(#entries,)*
                } };
                unsafe { ::traitport::__private::Export::new(#schema, (table as *const Table).cast()) }
            }
        }
    }
}
