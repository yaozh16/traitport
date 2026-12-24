//! Select inline or origin-allocated adapters once for caller-sized private storage.
use crate::model::{Contract, Receiver};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

pub fn generate(contract: &Contract) -> TokenStream {
    let storage = contract.strategy.storage();
    let name = &contract.name;
    let visibility = &contract.visibility;
    let module = format_ident!("{}BufferedModule", name);
    let layout = format_ident!("{}BufferedLayout", name);
    let slot_type = format_ident!("{}Slot", name);
    let scoped = format_ident!("{}SlotObject", name);
    let object = format_ident!("{}BufferedObject", name);
    let owned = format_ident!("{}BufferedMethod", name);
    let collection = format_ident!("{}BufferedCollection", name);
    let pooled = format_ident!("{}PooledCollection", name);
    let strided = format_ident!("{}StridedCollection", name);
    let indexed_strided = format_ident!("{}IndexedStridedCollection", name);
    let mut pooled_methods = Vec::new();
    let mut strided_factory = TokenStream::new();
    let mut indexed_calls = Vec::new();
    let tagged = format_ident!("{}TaggedCollection", name);
    let dispatch = format_ident!("{}TaggedDispatch", name);
    let cyclic = format_ident!("{}CyclicDispatch", name);
    let private = format_ident!("__traitport_buffered_{}", name);
    let schema = format!("{}|traitport.buffered@1", contract.schema);
    let mut fields = Vec::new();
    let mut inline_entries = Vec::new();
    let mut heap_entries = Vec::new();
    let mut adapters = Vec::new();
    let mut calls = Vec::new();
    let mut owned_calls = Vec::new();
    let mut module_calls = Vec::new();
    let mut collection_calls = Vec::new();
    let mut tagged_calls = Vec::new();
    let mut dispatch_calls = Vec::new();
    let mut cyclic_calls = Vec::new();
    let mut slot_factory = TokenStream::new();
    let mut factory = TokenStream::new();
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
        inline_entries.push(quote!(#slot: Table::#slot::<Implementation, false>));
        heap_entries.push(quote!(#slot: Table::#slot::<Implementation, true>));
        if method.receiver == Receiver::Factory {
            fields.push(quote!(#slot: unsafe extern "C" fn(*mut (), #(#wire),*)));
            adapters.push(quote! {
                unsafe extern "C" fn #slot<Implementation: super::#name + 'static, const HEAP: bool>(
                    state: *mut (), #(#ids: #wire),*
                ) {
                    let value = <Implementation as super::#name>::#method_name(#(#decoded),*);
                    if HEAP {
                        let pointer = <#storage as ::traitport::__private::HeapStorage<Implementation>>::store(value);
                        unsafe { state.cast::<*mut Implementation>().write(pointer) };
                    } else {
                        // Binding selected this table only when size and alignment fit.
                        unsafe { state.cast::<Implementation>().write(value) };
                    }
                }
            });
            pooled_methods.push(quote! {
                /// Construct an object from this provider and return its collection index.
                pub fn #method_name(&mut self, provider: #layout<'lib>, #(#ids: #types),*) -> usize {
                    let directory = provider.0;
                    self.rows.push(&directory.inline, directory.layout(), |state| {
                        unsafe { (directory.inline.#slot)(state, #(#encoded),*) };
                    })
                }
            });
            strided_factory = quote! {
                /// Try to construct the next row in a slot using this provider.
                pub fn #method_name(&mut self, provider: #layout<'lib>, #(#ids: #types),*) -> Option<usize> {
                    let directory = provider.0;
                    self.rows.try_push(&directory.inline, directory.layout(), |state| {
                        unsafe { (directory.inline.#slot)(state, #(#encoded),*) };
                    })
                }
            };
            slot_factory = quote! {
                /// Construct one object, run the callback, and destroy the object before reusing its storage.
                #[inline]
                pub fn #method_name<R>(&mut self, #(#ids: #types,)* use_object: impl ::core::ops::FnOnce(&mut #scoped<'_>) -> R) -> R {
                    unsafe { (self.table.#slot)(self.state.as_ptr(), #(#encoded),*) };
                    let mut object = #scoped { state: &self.state, table: self.table };
                    use_object(&mut object)
                }
            };
            factory = quote! {
                #[inline]
                pub fn #method_name(&self, #(#ids: #types),*) -> #object<'lib, WORDS> {
                    let state = ::traitport::__private::Buffer::empty();
                    unsafe { (self.table.#slot)(state.as_ptr(), #(#encoded),*) };
                    #object { state, table: self.table }
                }
            };
            continue;
        }
        let result = method
            .result
            .as_ref()
            .map_or_else(|| quote!(()), |ty| quote!(::core::primitive::#ty));
        let (borrow, callable) = if method.receiver == Receiver::Exclusive {
            (quote!(&mut), quote!(FnMut))
        } else {
            (quote!(&), quote!(Fn))
        };
        let bind = format_ident!("bind_{}", method_name);
        let mutable = (method.receiver == Receiver::Exclusive).then(|| quote!(mut));
        let object_borrow = if method.receiver == Receiver::Exclusive {
            quote!(&'a mut)
        } else {
            quote!(&'a)
        };
        fields.push(quote!(#slot: unsafe extern "C" fn(*mut (), #(#wire),*) -> #result));
        adapters.push(quote! {
            unsafe extern "C" fn #slot<Implementation: super::#name + 'static, const HEAP: bool>(
                state: *mut (), #(#ids: #wire),*
            ) -> #result {
                let state = unsafe { Self::pointer::<Implementation, HEAP>(state) };
                <Implementation as super::#name>::#method_name(unsafe { #borrow *state }, #(#decoded),*)
            }
        });
        calls.push(quote! {
            #[inline]
            pub fn #method_name(#borrow self, #(#ids: #types),*) -> #result {
                unsafe { (self.table.#slot)(self.state.as_ptr(), #(#encoded),*) }
            }
            #[inline]
            pub fn #bind(#borrow self) -> impl ::core::ops::#callable(#(#types),*) -> #result + '_ {
                let state = self.state.as_ptr();
                let invoke = self.table.#slot;
                move |#(#ids),*| unsafe { invoke(state, #(#encoded),*) }
            }
        });
        owned_calls.push(quote! {
            /// Move the object into a callable bound to its own provider method.
            #[inline]
            pub fn #method_name<'lib, const WORDS: usize>(#mutable object: #object<'lib, WORDS>)
                -> impl ::core::ops::#callable(#(#types),*) -> #result + 'lib
            {
                let invoke = object.table.#slot;
                move |#(#ids),*| {
                    // Capture the whole owner and take its current address after any move.
                    let owner = #borrow object;
                    unsafe { invoke(owner.state.as_ptr(), #(#encoded),*) }
                }
            }
        });
        collection_calls.push(quote! {
            #[inline]
            pub fn #method_name(#borrow self, index: usize, #(#ids: #types),*) -> #result {
                // Both vectors retain the same index order throughout ownership.
                let state = &self.states[index];
                let table = self.tables[index];
                unsafe { (table.#slot)(state.as_ptr(), #(#encoded),*) }
            }
        });
        indexed_calls.push(quote! {
            #[inline]
            pub fn #method_name(#borrow self, index: usize, #(#ids: #types),*) -> #result {
                let (table, state) = self.rows.get(index);
                unsafe { (table.#slot)(state, #(#encoded),*) }
            }
        });
        tagged_calls.push(quote! {
            #[inline]
            pub fn #method_name(#borrow self, index: usize, #(#ids: #types),*) -> #result {
                let (state, table) = self.rows.get(index);
                unsafe { (table.#slot)(state.as_ptr(), #(#encoded),*) }
            }
        });
        for (methods, binding, doc) in [
            (
                &mut dispatch_calls,
                quote!(bind),
                "Bind to the listed origins. Returns None for an unrepresented origin.",
            ),
            (
                &mut cyclic_calls,
                quote!(bind_cycle),
                "Bind to repeating row origins. An empty sequence or any mismatched row returns None. The final cycle may be partial.",
            ),
        ] {
            methods.push(quote! {
                #[doc = #doc]
                #[inline]
                pub fn #method_name<'a, 'lib: 'a, const WORDS: usize, Index: ::traitport::DispatchIndex + 'a,
                    List: ::traitport::Origins<#module<'lib, WORDS>> + 'a>(
                    objects: #object_borrow #tagged<'lib, WORDS, Index>, origins: List,
                ) -> Option<impl ::core::ops::#callable(usize, #(#types),*) -> #result
                    + 'a + use<'a, 'lib, WORDS, Index, List>> {
                    let get = objects.rows.#binding(origins, |module| module.table, |module| module.table.#slot)?;
                    Some(move |index: usize, #(#ids: #types),*| {
                        let (state, invoke) = get(index);
                        // Binding matched the origin of this row to its exact placement adapter.
                        unsafe { invoke(state.as_ptr(), #(#encoded),*) }
                    })
                }
            });
        }
        module_calls.push(quote! {
            #[inline]
            pub fn #bind<'a>(&'a self, object: #object_borrow #object<'lib, WORDS>)
                -> ::core::option::Option<impl ::core::ops::#callable(#(#types),*) -> #result + 'a>
            {
                if !::core::ptr::eq(self.table, object.table) { return None; }
                let state = object.state.as_ptr();
                let invoke = self.table.#slot;
                Some(move |#(#ids: #types),*| unsafe { invoke(state, #(#encoded),*) })
            }
        });
    }
    // Keep collection operations available through ObjectStore even when names collide.
    let occupied = |name: &str| {
        contract.methods.iter().any(|method| {
            method.receiver != Receiver::Factory
                && method.name.to_string().trim_start_matches("r#") == name
        })
    };
    if !contract
        .methods
        .iter()
        .any(|method| method.name.to_string().trim_start_matches("r#") == "with_capacity")
    {
        pooled_methods.push(quote! {
            pub fn with_capacity(count: usize) -> Self {
                Self { rows: ::traitport::__private::PooledRows::with_capacity(count) }
            }
        });
    }
    let mut utilities = Vec::new();
    if !occupied("with_capacity") {
        utilities.push(quote!(
            pub fn with_capacity(capacity: usize) -> Self {
                <Self as ::traitport::ObjectStore>::with_capacity(capacity)
            }
        ));
    }
    if !occupied("len") {
        utilities.push(quote!(
            pub fn len(&self) -> usize {
                ::traitport::ObjectStore::len(self)
            }
        ));
    }
    if !occupied("is_empty") {
        utilities.push(quote!(
            pub fn is_empty(&self) -> bool {
                ::traitport::ObjectStore::is_empty(self)
            }
        ));
    }
    let push = if occupied("push") {
        quote!()
    } else {
        quote! {
            pub fn push(&mut self, object: #object<'lib, WORDS>) -> usize {
                match ::traitport::ObjectStore::try_push(self, object) {
                    Ok(index) => index,
                    Err(_) => unreachable!("unbounded collection rejected an object"),
                }
            }
        }
    };
    let try_push = if occupied("try_push") {
        quote!()
    } else {
        quote! {
            pub fn try_push(&mut self, object: #object<'lib, WORDS>) -> Result<usize, #object<'lib, WORDS>> {
                ::traitport::ObjectStore::try_push(self, object)
            }
        }
    };
    quote! {
        #[allow(unused_imports)]
        #visibility use #private::{#module, #layout, #slot_type, #scoped, #object, #owned, #collection, #pooled, #strided, #indexed_strided, #tagged, #dispatch, #cyclic};
        #[allow(non_snake_case)]
        mod #private {
            #[repr(C)]
            struct Table {
                destroy: unsafe extern "C" fn(*mut ()),
                #(#fields,)*
            }
            #[repr(C)]
            struct Directory { size: usize, alignment: usize, inline: Table, heap: Table }
            impl Directory {
                fn layout(&self) -> ::core::alloc::Layout {
                    ::core::alloc::Layout::from_size_align(self.size, self.alignment).unwrap()
                }
            }
            /// The verified buffered directory of one provider, before choosing a caller capacity.
            #[derive(Clone, Copy)]
            pub struct #layout<'lib>(&'lib Directory);
            impl<'lib> ::core::convert::TryFrom<::traitport::Module<'lib>> for #layout<'lib> {
                type Error = ::traitport::BindError;
                #[inline]
                fn try_from(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, Self::Error> {
                    let raw = module.resolve(#schema)?;
                    // The full buffered descriptor establishes this directory type and its lifetime.
                    Ok(Self(unsafe { &*raw.cast::<Directory>() }))
                }
            }
            impl<'lib> #layout<'lib> {
                /// Reserve stable slots with the maximum size and alignment of the listed providers.
                pub fn strided(capacity: usize, providers: &[Self]) -> #strided<'lib> {
                    #strided { rows: ::traitport::__private::StridedRows::new(capacity, providers.iter().map(|p| p.0.layout())) }
                }
                /// Reserve stable slots with one source index per initialized row.
                /// A factory returns None before construction if another distinct table cannot fit in Index.
                pub fn indexed_strided<Index: ::traitport::DispatchIndex>(
                    capacity: usize, providers: &[Self]
                ) -> #indexed_strided<'lib, Index> {
                    #indexed_strided { rows: ::traitport::__private::IndexedStridedRows::new(capacity, providers.iter().map(|p| p.0.layout())) }
                }
                /// Minimum capacity parameter for inline placement, or None for over-aligned state.
                #[inline]
                pub fn inline_words(self) -> Option<usize> {
                    ::traitport::__private::min_inline_words(self.0.size, self.0.alignment)
                }
                /// Reserve storage using the actual provider size and alignment.
                pub fn slot(self) -> #slot_type<'lib> {
                    #slot_type {
                        state: ::traitport::__private::LayoutBuffer::new(self.0.size, self.0.alignment),
                        table: &self.0.inline,
                    }
                }
                /// Bind the placement adapters for the selected caller capacity.
                #[inline]
                pub fn bind<const WORDS: usize>(self) -> #module<'lib, WORDS> {
                    let table = if ::traitport::__private::Buffer::<WORDS>::fits(self.0.size, self.0.alignment) {
                        &self.0.inline
                    } else { &self.0.heap };
                    #module { table, capacity: ::core::marker::PhantomData }
                }
            }
            impl Table {
                unsafe fn pointer<Implementation, const HEAP: bool>(state: *mut ()) -> *mut Implementation {
                    if HEAP { unsafe { *state.cast::<*mut Implementation>() } }
                    else { state.cast() }
                }
                unsafe extern "C" fn destroy<Implementation, const HEAP: bool>(state: *mut ()) {
                    let pointer = unsafe { Self::pointer::<Implementation, HEAP>(state) };
                    if HEAP { unsafe { <#storage as ::traitport::__private::HeapStorage<Implementation>>::destroy(pointer) } }
                    else { unsafe { ::core::ptr::drop_in_place(pointer) } }
                }
                #(#adapters)*
            }
            #[derive(Clone, Copy)]
            pub struct #module<'lib, const WORDS: usize> {
                table: &'lib Table,
                capacity: ::core::marker::PhantomData<fn() -> ::traitport::__private::Buffer<WORDS>>,
            }
            impl<'lib, const WORDS: usize> ::core::convert::TryFrom<::traitport::Module<'lib>> for #module<'lib, WORDS> {
                type Error = ::traitport::BindError;
                fn try_from(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, Self::Error> {
                    Ok(#layout::try_from(module)?.bind())
                }
            }
            impl<'lib, const WORDS: usize> #module<'lib, WORDS> { #factory #(#module_calls)* }
            pub struct #object<'lib, const WORDS: usize> {
                state: ::traitport::__private::Buffer<WORDS>, table: &'lib Table,
            }
            impl<const WORDS: usize> #object<'_, WORDS> { #(#calls)* }
            impl<const WORDS: usize> ::core::ops::Drop for #object<'_, WORDS> {
                fn drop(&mut self) { unsafe { (self.table.destroy)(self.state.as_ptr()) } }
            }
            /// Reusable host allocation for one provider's successive object lifetimes.
            pub struct #slot_type<'lib> { state: ::traitport::__private::LayoutBuffer, table: &'lib Table }
            impl #slot_type<'_> { #slot_factory }

            /// Object accessible only during its slot's factory callback.
            pub struct #scoped<'a> { state: &'a ::traitport::__private::LayoutBuffer, table: &'a Table }
            impl #scoped<'_> { #(#calls)* }
            impl ::core::ops::Drop for #scoped<'_> {
                fn drop(&mut self) { unsafe { (self.table.destroy)(self.state.as_ptr()) } }
            }
            /// Bind one method by value. The callable owns the object and borrows its library.
            pub struct #owned;
            impl #owned { #(#owned_calls)* }
            /// Mixed implementations with private state and dispatch tables in separate vectors.
            pub struct #collection<'lib, const WORDS: usize> {
                states: ::traitport::__private::Vec<::traitport::__private::Buffer<WORDS>>,
                tables: ::traitport::__private::Vec<&'lib Table>,
            }
            impl<'lib, const WORDS: usize> ::traitport::ObjectStore for #collection<'lib, WORDS> {
                type Object = #object<'lib, WORDS>;
                fn with_capacity(capacity: usize) -> Self {
                    Self {
                        states: ::traitport::__private::Vec::with_capacity(capacity),
                        tables: ::traitport::__private::Vec::with_capacity(capacity),
                    }
                }
                fn len(&self) -> usize { self.states.len() }
                fn is_empty(&self) -> bool { self.states.is_empty() }
                fn try_push(&mut self, object: Self::Object) -> Result<usize, Self::Object> {
                    // Reserve before suppressing Drop, so allocation failure cannot strand an owner.
                    self.states.reserve(1);
                    self.tables.reserve(1);
                    let index = self.states.len();
                    let object = ::core::mem::ManuallyDrop::new(object);
                    let state = unsafe { ::core::ptr::read(&object.state) };
                    self.states.push(state);
                    self.tables.push(object.table);
                    Ok(index)
                }

            }
            impl<'lib, const WORDS: usize> #collection<'lib, WORDS> {
                #(#utilities)* #push #(#collection_calls)*
            }
            impl<const WORDS: usize> ::core::ops::Drop for #collection<'_, WORDS> {
                fn drop(&mut self) {
                    for (state, table) in self.states.iter().zip(&self.tables) {
                        unsafe { (table.destroy)(state.as_ptr()) };
                    }
                }
            }
            /// Mixed providers with one inline state word and shared blocks for larger states.
            pub struct #pooled<'lib> { rows: ::traitport::__private::PooledRows<'lib, Table> }
            impl ::core::default::Default for #pooled<'_> {
                fn default() -> Self { Self { rows: ::traitport::__private::PooledRows::with_capacity(0) } }
            }
            impl<'lib> #pooled<'lib> { #(#pooled_methods)* #(#indexed_calls)* }
            impl ::core::ops::Drop for #pooled<'_> {
                fn drop(&mut self) {
                    for (table, state) in self.rows.iter() { unsafe { (table.destroy)(state) }; }
                }
            }
            /// Mixed providers in fixed-capacity, aligned slots addressed by insertion index.
            pub struct #strided<'lib> { rows: ::traitport::__private::StridedRows<'lib, Table> }
            impl<'lib> #strided<'lib> { #strided_factory #(#indexed_calls)* }
            impl ::core::ops::Drop for #strided<'_> {
                fn drop(&mut self) {
                    for (table, state) in self.rows.iter() { unsafe { (table.destroy)(state) }; }
                }
            }
            /// Fixed-capacity, aligned slots with an index into the actual provider tables.
            pub struct #indexed_strided<'lib, Index: ::traitport::DispatchIndex = u8> {
                rows: ::traitport::__private::IndexedStridedRows<'lib, Table, Index>,
            }
            impl<'lib, Index: ::traitport::DispatchIndex> #indexed_strided<'lib, Index> {
                #strided_factory #(#indexed_calls)*
            }
            impl<Index: ::traitport::DispatchIndex> ::core::ops::Drop for #indexed_strided<'_, Index> {
                fn drop(&mut self) {
                    for (table, state) in self.rows.iter() { unsafe { (table.destroy)(state) }; }
                }
            }
            /// Deduplicate origin tables and keep a compact table index per state.
            pub struct #tagged<'lib, const WORDS: usize, Index: ::traitport::DispatchIndex = u8> {
                rows: ::traitport::__private::TaggedRows<'lib, ::traitport::__private::Buffer<WORDS>, Table, Index>,
            }
            impl<'lib, const WORDS: usize, Index: ::traitport::DispatchIndex> ::traitport::ObjectStore for #tagged<'lib, WORDS, Index> {
                type Object = #object<'lib, WORDS>;
                fn with_capacity(capacity: usize) -> Self {
                    Self { rows: ::traitport::__private::TaggedRows::with_capacity(capacity) }
                }
                fn len(&self) -> usize { self.rows.len() }
                fn is_empty(&self) -> bool { self.rows.is_empty() }
                fn try_push(&mut self, object: #object<'lib, WORDS>)
                    -> ::core::result::Result<usize, #object<'lib, WORDS>>
                {
                    self.rows.try_push(object.table, object, |owner| {
                        // Storage is reserved. Transfer the sole provider state to the rows.
                        let owner = ::core::mem::ManuallyDrop::new(owner);
                        unsafe { ::core::ptr::read(&owner.state) }
                    })
                }

            }
            impl<'lib, const WORDS: usize, Index: ::traitport::DispatchIndex> #tagged<'lib, WORDS, Index> {
                #(#utilities)* #try_push #(#tagged_calls)*
            }
            /// Indexed methods specialized for a caller's fixed list of provider roles.
            pub struct #dispatch;
            impl #dispatch { #(#dispatch_calls)* }
            /// Indexed methods for rows whose exact provider origins repeat in a caller-supplied order.
            pub struct #cyclic;
            impl #cyclic { #(#cyclic_calls)* }
            impl<const WORDS: usize, Index: ::traitport::DispatchIndex> ::core::ops::Drop for #tagged<'_, WORDS, Index> {
                fn drop(&mut self) {
                    for (state, table) in self.rows.iter() {
                        unsafe { (table.destroy)(state.as_ptr()) };
                    }
                }
            }
            pub(super) const fn export<Implementation: super::#name + 'static>() -> ::traitport::__private::Export {
                let directory: &'static Directory = const { &Directory {
                    size: ::core::mem::size_of::<Implementation>(), alignment: ::core::mem::align_of::<Implementation>(),
                    inline: Table { destroy: Table::destroy::<Implementation, false>, #(#inline_entries,)* },
                    heap: Table { destroy: Table::destroy::<Implementation, true>, #(#heap_entries,)* },
                } };
                unsafe { ::traitport::__private::Export::new(#schema, (directory as *const Directory).cast()) }
            }
        }
    }
}
