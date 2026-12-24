//! Emit the public Rust interface and private, fixed-layout C adapters together.

mod batch;
mod fold;
mod operations;
mod scoped;
mod u64_state;

use crate::model::{Contract, Method, Receiver, Value};
use proc_macro2::TokenStream;
use quote::{format_ident, quote, ToTokens};

impl Value {
    pub(crate) fn rust_type(&self) -> TokenStream {
        match self {
            Self::MutSlice(ty) => quote!(&mut [::core::primitive::#ty]),
            Self::Slice(ty) => quote!(&[::core::primitive::#ty]),
            Self::Array(ty, length) => quote!(&[::core::primitive::#ty; #length]),
            Self::Scalar(ty) => quote!(::core::primitive::#ty),
            Self::Callback => quote!(::traitport::U64Callback<'capture>),
            Self::StateRegion => quote!(::traitport::StateRegion<'capture>),
            Self::PairCallback => quote!(::traitport::U64PairCallback<'capture>),
            Self::TextVisitor => quote!(::traitport::TextVisitor<'_>),
            Self::ByteVisitor => quote!(::traitport::ByteVisitor<'_>),
        }
    }

    // Scalars retain their C values. Slices carry a pointer and length. Fixed
    // arrays retain an aligned borrowed address, with their length in the schema.
    pub(crate) fn wire_type(&self) -> TokenStream {
        match self {
            Self::Slice(ty) => quote!(::traitport::__private::Slice<'_, ::core::primitive::#ty>),
            Self::MutSlice(ty) => {
                quote!(::traitport::__private::SliceMut<'_, ::core::primitive::#ty>)
            }
            _ => self.rust_type(),
        }
    }

    pub(crate) fn encode(&self, arg: impl ToTokens) -> TokenStream {
        match self {
            Self::Slice(_) => quote!(::traitport::__private::Slice::new(#arg)),
            Self::MutSlice(_) => quote!(::traitport::__private::SliceMut::new(#arg)),
            _ => quote!(#arg),
        }
    }

    pub(crate) fn decode(&self, arg: impl ToTokens) -> TokenStream {
        match self {
            Self::Slice(_) => quote!(#arg.as_slice()),
            Self::MutSlice(_) => quote!(#arg.into_slice()),
            _ => quote!(#arg),
        }
    }
}

pub fn interface(contract: Contract) -> TokenStream {
    if contract.scoped {
        return scoped::generate(contract);
    }
    let u64_binding = contract.u64_state.then(|| u64_state::generate(&contract));
    let (operation_types, operation_items) = operations::generate(&contract);
    let (batch_types, batch_items) = batch::generate(&contract, batch::Operation::Batch);
    let (fold_types, fold_items) = batch::generate(&contract, batch::Operation::Fold);
    let buffered = crate::buffered::generate(&contract);
    let buffered_private = format_ident!("__traitport_buffered_{}", contract.name);
    let packed = crate::packed::generate(&contract);
    let packed_private = format_ident!("__traitport_packed_{}", contract.name);
    let heap = crate::heap::generate(&contract);
    let heap_private = format_ident!("__traitport_heap_{}", contract.name);
    let transient = crate::transient::generate(&contract);
    let transient_private = format_ident!("__traitport_transient_{}", contract.name);
    let storage = contract.strategy.storage();
    let Contract {
        strategy: _,
        scoped: _,
        batch: _,
        fold: _,
        u64_state: _,
        docs,
        visibility,
        name,
        methods,
        operations: _,
        schema,
    } = contract;
    let module = format_ident!("{}Module", name);
    let collection = format_ident!("{}Collection", name);
    let mixed = format_ident!("{}MixedCollection", name);
    let mixed_method = format_ident!("{}MixedMethod", name);
    let object = format_ident!("{}Object", name);
    let private = format_ident!("__traitport_{}", name);
    let mut declarations = Vec::new();
    let mut fields = Vec::new();
    let mut entries = Vec::new();
    let mut adapters = Vec::new();
    let mut factory = TokenStream::new();
    let mut calls = Vec::new();
    let mut module_calls = Vec::new();
    let mut collection_calls = Vec::new();
    let mut owned_bindings = Vec::new();
    let mut mixed_bindings = Vec::new();
    for (index, method) in methods.into_iter().enumerate() {
        let Method {
            docs,
            name: method_name,
            receiver,
            args,
            result,
        } = method;
        let slot = format_ident!("slot_{index}");
        let rust_args = args
            .iter()
            .map(|(id, v)| {
                let ty = v.rust_type();
                quote!(#id: #ty)
            })
            .collect::<Vec<_>>();
        let wire_types = args.iter().map(|(_, v)| v.wire_type()).collect::<Vec<_>>();
        // Positional names keep generated adapter locals independent of user argument names.
        let wire_names = (0..args.len())
            .map(|i| format_ident!("arg{i}"))
            .collect::<Vec<_>>();
        let from_wire = args
            .iter()
            .zip(&wire_names)
            .map(|((_, v), ident)| v.decode(ident));
        let to_wire = args.iter().map(|(id, v)| v.encode(id));
        let ret = result.map_or_else(|| quote!(()), |ty| quote!(::core::primitive::#ty));
        if receiver == Receiver::Factory {
            entries.push(quote!(#slot: Table::#slot::<Implementation, Policy>));
            declarations.push(quote!(#(#docs)* fn #method_name(#(#rust_args),*) -> Self;));
            fields.push(quote!(#slot: unsafe extern "C" fn(#(#wire_types),*) -> ::traitport::__private::Storage));
            adapters.push(quote! {
                unsafe extern "C" fn #slot<Implementation: super::#name + 'static, Policy: ::traitport::__private::HeapStorage<Implementation>>(
                    #(#wire_names: #wire_types),*
                ) -> ::traitport::__private::Storage {
                    ::traitport::__private::Storage::new_with::<Implementation, Policy>(<Implementation as super::#name>::#method_name(#(#from_wire),*))
                }
            });
            let collection_args = to_wire.clone();
            collection_calls.push(quote! {
                /// Append an instance and return its index in this collection.
                #[inline]
                pub fn #method_name(&mut self, #(#rust_args),*) -> usize {
                    let state = unsafe { (self.table.#slot)(#(#collection_args),*) };
                    let index = self.states.len();
                    self.states.push(state);
                    index
                }
            });
            factory = quote! {
                #(#docs)* #[inline]
                pub fn #method_name(&self, #(#rust_args),*) -> #object<'lib> {
                    #object { state: unsafe { (self.table.#slot)(#(#to_wire),*) }, table: self.table }
                }
            };
            continue;
        }
        entries.push(quote!(#slot: Table::#slot::<Implementation>));
        let (borrow, access) = if receiver == Receiver::Exclusive {
            (quote!(&mut), quote!(get_mut))
        } else {
            (quote!(&), quote!(get))
        };
        let bind_method = format_ident!("bind_{}", method_name);
        let callable = if receiver == Receiver::Exclusive {
            quote!(FnMut)
        } else {
            quote!(Fn)
        };
        let argument_types = args.iter().map(|(_, v)| v.rust_type()).collect::<Vec<_>>();
        let bound_args = wire_names
            .iter()
            .zip(&args)
            .map(|(id, (_, v))| v.encode(id));
        declarations
            .push(quote!(#(#docs)* fn #method_name(#borrow self, #(#rust_args),*) -> #ret;));
        fields.push(quote!(#slot: unsafe extern "C" fn(#borrow ::traitport::__private::Storage, #(#wire_types),*) -> #ret));
        adapters.push(quote! {
            unsafe extern "C" fn #slot<Implementation: super::#name + 'static>(
                state: #borrow ::traitport::__private::Storage, #(#wire_names: #wire_types),*
            ) -> #ret {
                <Implementation as super::#name>::#method_name(
                    unsafe { state.#access::<Implementation>() }, #(#from_wire),*
                )
            }
        });
        let indexed_args = wire_names.iter().zip(&args).map(|(id, (_, v))| {
            let ty = v.rust_type();
            quote!(#id: #ty)
        });
        let indexed_wire = bound_args.clone();
        let row_wire = bound_args.clone();
        let direct_wire = bound_args.clone();
        let row_states = if receiver == Receiver::Exclusive {
            quote!(states_mut)
        } else {
            quote!(states)
        };
        let owned_wire = bound_args.clone();
        let entry = if receiver == Receiver::Exclusive {
            quote!(row_mut)
        } else {
            quote!(row)
        };
        owned_bindings.push(quote! {
            /// Own these objects and bind this method for repeated indexed calls.
            pub fn #method_name<'lib>(objects: impl IntoIterator<Item = #object<'lib>>)
                -> impl ::core::ops::#callable(usize, #(#argument_types),*) -> #ret + 'lib
            {
                #[allow(unused_mut)]
                let mut rows = BoundRows::new(objects, |table| table.#slot);
                move |index: usize, #(#wire_names),*| {
                    let (state, invoke) = rows.#entry(index);
                    unsafe { invoke(state, #(#owned_wire),*) }
                }
            }
        });
        mixed_bindings.push(quote! {
            /// Call the selected row through its own table.
            #[inline]
            pub fn #method_name(#borrow self, index: usize, #(#wire_names: #argument_types),*) -> #ret {
                let table = self.rows.origin(index);
                unsafe { (table.#slot)(#borrow self.rows.#row_states()[index], #(#direct_wire),*) }
            }

            /// Bind each row's own method and borrow its state for indexed calls.
            #[inline]
            pub fn #bind_method(#borrow self) -> impl ::core::ops::#callable(usize, #(#argument_types),*) -> #ret + '_ {
                let methods = self.rows.methods(|table| table.#slot);
                let states = self.rows.#row_states();
                move |index: usize, #(#wire_names),*| {
                    let state = #borrow states[index];
                    unsafe { (methods[index])(state, #(#row_wire),*) }
                }
            }
        });
        collection_calls.push(quote! {
            /// Call the instance at this index. Panics if the index is out of bounds.
            #[inline]
            pub fn #method_name(#borrow self, index: usize, #(#indexed_args),*) -> #ret {
                unsafe { (self.table.#slot)(#borrow self.states[index], #(#indexed_wire),*) }
            }
        });
        let module_arguments = argument_types.clone();
        // Resolve the receiver address once when binding a shared slice call.
        // The returned closure can still inline into the caller's loop.
        let bind_inline = if args
            .iter()
            .any(|(_, value)| matches!(value, Value::Slice(_)))
        {
            quote!(#[inline(never)])
        } else {
            quote!(#[inline])
        };
        let module_wire = bound_args.clone();
        let module_parameters = wire_names
            .iter()
            .zip(&argument_types)
            .map(|(id, ty)| quote!(#id: #ty));
        let object_borrow = if receiver == Receiver::Exclusive {
            quote!(&'a mut)
        } else {
            quote!(&'a)
        };
        module_calls.push(quote! {
            /// Bind a method using this module's table, after checking the object's origin.
            /// Returns None if the object uses another implementation's table.
            #bind_inline
            pub fn #bind_method<'a>(&'a self, object: #object_borrow #object<'lib>)
                -> ::core::option::Option<impl ::core::ops::#callable(#(#module_arguments),*) -> #ret + 'a>
            {
                // State can only be interpreted by the table that constructed this object.
                if !::core::ptr::eq(self.table, object.table) { return None; }
                let invoke = self.table.#slot;
                let state = #borrow object.state;
                Some(move |#(#module_parameters),*| unsafe { invoke(state, #(#module_wire),*) })
            }
        });
        calls.push(quote! {
            #(#docs)* #[inline]
            pub fn #method_name(#borrow self, #(#rust_args),*) -> #ret {
                unsafe { (self.table.#slot)(#borrow self.state, #(#to_wire),*) }
            }

            /// Bind this method once for repeated calls on the same object.
            #[inline]
            pub fn #bind_method(#borrow self) -> impl ::core::ops::#callable(#(#argument_types),*) -> #ret + '_ {
                let invoke = self.table.#slot;
                let state = #borrow self.state;
                move |#(#wire_names),*| unsafe { invoke(state, #(#bound_args),*) }
            }
        });
    }

    // Keep state and table fields private even to the module that declares the trait.
    quote! {
        #operation_types
        #batch_types
        #fold_types
        #u64_binding
        #buffered
        #packed
        #heap
        #transient
        #(#docs)*
        #visibility trait #name { #(#declarations)* }
        #[allow(unused_imports)]
        #visibility use #private::{#module, #object, #collection, #mixed, #mixed_method};

        #[allow(non_snake_case)]
        mod #private {
            #[repr(C)]
            struct Table {
                destroy: ::core::option::Option<unsafe extern "C" fn(&mut ::traitport::__private::Storage)>,
                #(#fields,)*
            }
            impl Table {
                const fn for_implementation<Implementation: super::#name + 'static>() -> Self {
                    Self::with_storage::<Implementation, #storage>()
                }
                const fn with_storage<Implementation: super::#name + 'static, Policy: ::traitport::__private::HeapStorage<Implementation>>() -> Self {
                    Table {
                        destroy: if ::traitport::__private::Storage::needs_destroy::<Implementation>() {
                            Some(::traitport::__private::Storage::destroy_with::<Implementation, Policy>)
                        } else { None },
                        #(#entries,)*
                    }
                }
                #(#adapters)*
            }
            #operation_items
            #batch_items
            #fold_items

            #[derive(Clone, Copy)]
            pub struct #module<'lib> { table: &'lib Table }
            impl<Implementation: super::#name + 'static, Policy: ::traitport::__private::HeapStorage<Implementation>>
                ::traitport::__private::OverflowExport<Implementation, Policy> for #module<'_> {
                const EXPORT: ::traitport::__private::Export = {
                    let table: &'static Table = const { &Table::with_storage::<Implementation, Policy>() };
                    unsafe { ::traitport::__private::Export::new(#schema, (table as *const Table).cast()) }
                };
            }
            impl<'lib> #module<'lib> {
                /// Verify this contract and borrow its table from the loaded library.
                pub fn bind(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, ::traitport::BindError> {
                    let raw = module.resolve(#schema)?;
                    Ok(Self { table: unsafe { &*raw.cast::<Table>() } })
                }

                #[doc(hidden)]
                pub const fn exports<Implementation: super::#name + 'static>() -> &'static [::traitport::__private::Export] {
                    const { &[Self::export::<Implementation>()] }
                }
                #[doc(hidden)]
                pub const fn export<Implementation: super::#name + 'static>() -> ::traitport::__private::Export {
                    let table: &'static Table = const { &Table::for_implementation::<Implementation>() };
                    unsafe { ::traitport::__private::Export::new(#schema, (table as *const Table).cast()) }
                }
                #[doc(hidden)]
                pub const fn export_transient<Implementation: super::#name + 'static>() -> ::traitport::__private::Export {
                    super::#transient_private::export::<Implementation>()
                }
                #[doc(hidden)]
                pub const fn export_heap<Implementation: super::#name + 'static>() -> ::traitport::__private::Export {
                    super::#heap_private::export::<Implementation>()
                }
                #[doc(hidden)]
                pub const fn export_packed<Implementation: super::#name + 'static>() -> ::traitport::__private::Export {
                    super::#packed_private::export::<Implementation>()
                }
                #[doc(hidden)]
                pub const fn export_buffered<Implementation: super::#name + 'static>() -> ::traitport::__private::Export {
                    super::#buffered_private::export::<Implementation>()
                }
                #factory
                #(#module_calls)*
            }
            /// Contiguous state for instances from one verified implementation.
            /// The shared table also keeps the originating library borrowed.
            pub struct #collection<'lib> {
                states: ::traitport::__private::Vec<::traitport::__private::Storage>,
                table: &'lib Table,
            }
            impl<'lib> From<#module<'lib>> for #collection<'lib> {
                fn from(module: #module<'lib>) -> Self {
                    Self { states: ::traitport::__private::Vec::new(), table: module.table }
                }
            }
            impl #collection<'_> { #(#collection_calls)* }
            impl ::core::ops::Drop for #collection<'_> {
                fn drop(&mut self) {
                    // The plugin owns destruction, including overflow allocations.
                    if let Some(destroy) = self.table.destroy {
                        for state in &mut self.states { unsafe { destroy(state) } }
                    }
                }
            }
            /// Contiguous ordinary states from any mixture of implementations.
            pub struct #mixed<'lib> {
                rows: ::traitport::__private::MixedRows<'lib, Table>,
            }
            impl<'lib> ::core::iter::FromIterator<#object<'lib>> for #mixed<'lib> {
                fn from_iter<I: IntoIterator<Item = #object<'lib>>>(objects: I) -> Self {
                    let objects = objects.into_iter();
                    let mut collection = Self { rows: ::traitport::__private::MixedRows::with_capacity(objects.size_hint().0) };
                    collection.extend(objects);
                    collection
                }
            }
            impl<'lib> ::core::iter::Extend<#object<'lib>> for #mixed<'lib> {
                fn extend<I: IntoIterator<Item = #object<'lib>>>(&mut self, objects: I) {
                    for object in objects {
                        self.rows.push(object.table, object, |owner| {
                            // Transfer the initialized slot after both columns have capacity.
                            let owner = ::core::mem::ManuallyDrop::new(owner);
                            unsafe { ::core::ptr::read(&owner.state) }
                        });
                    }
                }
            }
            /// Bind a method while taking ownership of ordinary objects from any origin.
            pub struct #mixed_method;
            impl #mixed_method { #(#owned_bindings)* }

            struct BoundRows<'lib, F> {
                entries: ::traitport::__private::Vec<(::traitport::__private::Storage, F)>,
                origins: ::traitport::__private::Vec<&'lib Table>,
            }
            impl<'lib, F> BoundRows<'lib, F> {
                fn new(objects: impl IntoIterator<Item = #object<'lib>>, method: impl Fn(&Table) -> F) -> Self {
                    let objects = objects.into_iter();
                    let capacity = objects.size_hint().0;
                    let mut rows = Self {
                        entries: ::traitport::__private::Vec::with_capacity(capacity),
                        origins: ::traitport::__private::Vec::new(),
                    };
                    for object in objects {
                        let invoke = method(object.table);
                        rows.entries.reserve(1);
                        // Origins cover the suffix starting at the first state that needs destruction.
                        if !rows.origins.is_empty() || object.table.destroy.is_some() {
                            if rows.origins.is_empty() {
                                rows.origins.reserve(capacity.saturating_sub(rows.entries.len()));
                            }
                            rows.origins.push(object.table);
                        }
                        // The entries vector has capacity. Ownership can now transfer without unwinding.
                        let owner = ::core::mem::ManuallyDrop::new(object);
                        rows.entries.push((unsafe { ::core::ptr::read(&owner.state) }, invoke));
                    }
                    rows
                }
                #[inline]
                fn row(&self, index: usize) -> &(::traitport::__private::Storage, F) { &self.entries[index] }
                #[inline]
                fn row_mut(&mut self, index: usize) -> &mut (::traitport::__private::Storage, F) { &mut self.entries[index] }
            }
            impl<F> ::core::ops::Drop for BoundRows<'_, F> {
                fn drop(&mut self) {
                    let first = self.entries.len() - self.origins.len();
                    for ((state, _), table) in self.entries[first..].iter_mut().zip(&self.origins) {
                        if let Some(destroy) = table.destroy { unsafe { destroy(state) } }
                    }
                }
            }
            impl #mixed<'_> { #(#mixed_bindings)* }
            impl ::core::ops::Drop for #mixed<'_> {
                fn drop(&mut self) {
                    for (state, table) in self.rows.iter_mut() {
                        if let Some(destroy) = table.destroy { unsafe { destroy(state) } }
                    }
                }
            }
            pub struct #object<'lib> { state: ::traitport::__private::Storage, table: &'lib Table }
            impl #object<'_> { #(#calls)* }
            impl ::core::ops::Drop for #object<'_> {
                fn drop(&mut self) {
                    if let Some(destroy) = self.table.destroy { unsafe { destroy(&mut self.state) } }
                }
            }
        }
    }
}
