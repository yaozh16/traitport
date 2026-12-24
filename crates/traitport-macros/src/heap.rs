//! Optional heap-only objects pass the concrete allocation directly to adapters.
use crate::model::{Contract, Receiver};
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;

enum HeapAlignment {
    Auto,
    On,
    Off,
}

impl HeapAlignment {
    fn load_method(&self, index: usize, slot: &Ident, signature: &TokenStream) -> TokenStream {
        if !matches!(self, Self::Auto) {
            return quote!(table.#slot);
        }
        // LDR encodes a 12-bit scaled offset. The destructor occupies the first slot.
        let (base, offset) = if index < 4095 {
            (quote!(table), quote!(::core::mem::offset_of!(Table, #slot)))
        } else {
            (quote!(&table.#slot), quote!(0))
        };
        let native = quote!(all(
            target_arch = "aarch64",
            target_os = "linux",
            target_pointer_width = "64",
            not(miri)
        ));
        quote! {{
            #[cfg(#native)]
            {
                let entry: #signature;
                // The immutable export table holds a valid function pointer of this type.
                // The trailing subsection aligns the code section without executing padding.
                unsafe {
                    ::core::arch::asm!(
                        "ldr {entry}, [{base}, #{offset}]", ".subsection 1", ".p2align 4", ".previous",
                        entry = lateout(reg) entry, base = in(reg) #base, offset = const #offset,
                        options(pure, readonly, nostack, preserves_flags)
                    );
                }
                entry
            }
            #[cfg(not(#native))]
            { table.#slot }
        }}
    }
}

// Cargo tracks option_env! as a build input, including when the value is unset.
const ALIGNMENT: HeapAlignment = {
    let mode = match option_env!("TRAITPORT_HEAP_METHOD_ALIGNMENT") {
        Some(value) => value,
        None => "auto",
    };
    match mode.as_bytes() {
        b"auto" => HeapAlignment::Auto,
        b"on" => HeapAlignment::On,
        b"off" => HeapAlignment::Off,
        _ => panic!("TRAITPORT_HEAP_METHOD_ALIGNMENT must be auto, on, or off"),
    }
};

pub(super) fn storage_destructor_layout(item: TokenStream) -> TokenStream {
    match ALIGNMENT {
        HeapAlignment::Auto => quote! {
            #[cfg_attr(all(target_arch = "aarch64", target_os = "linux", not(miri)),
                unsafe(link_section = ".text.exit.traitport.destroy"))]
            #item
        },
        HeapAlignment::On | HeapAlignment::Off => item,
    }
}

pub fn generate(contract: &Contract) -> TokenStream {
    let storage = contract.strategy.storage();
    let name = &contract.name;
    let visibility = &contract.visibility;
    let module = format_ident!("{}HeapModule", name);
    let object = format_ident!("{}HeapObject", name);
    let collection = format_ident!("{}HeapCollection", name);
    let private = format_ident!("__traitport_heap_{}", name);
    let schema = format!("{}|traitport.heap@1", contract.schema);
    let entry_alignment = matches!(ALIGNMENT, HeapAlignment::On).then(|| {
        quote! {
            #[cfg(all(target_arch = "aarch64", target_os = "linux", not(miri)))]
            unsafe {
                ::core::arch::asm!(".subsection 1", ".p2align 4", ".previous",
                    options(nomem, nostack, preserves_flags));
            }
        }
    });
    let mut fields = Vec::new();
    let mut entries = Vec::new();
    let ordinary = format_ident!("{}Module", name);
    let mut adapters = Vec::new();
    let mut calls = Vec::new();
    let mut collection_calls = Vec::new();
    let mut module_calls = Vec::new();
    let mut factory = TokenStream::new();
    for (index, method) in contract.methods.iter().enumerate() {
        let method_name = &method.name;
        let slot = format_ident!("slot_{index}");
        let ids = (0..method.args.len())
            .map(|i| format_ident!("arg{i}"))
            .collect::<Vec<_>>();
        let rust_types = method
            .args
            .iter()
            .map(|(_, v)| v.rust_type())
            .collect::<Vec<_>>();
        let wire_types = method
            .args
            .iter()
            .map(|(_, v)| v.wire_type())
            .collect::<Vec<_>>();
        let decoded = method
            .args
            .iter()
            .zip(&ids)
            .map(|((_, v), id)| v.decode(id))
            .collect::<Vec<_>>();
        let encoded = method
            .args
            .iter()
            .zip(&ids)
            .map(|((_, v), id)| v.encode(id))
            .collect::<Vec<_>>();
        if method.receiver == Receiver::Factory {
            entries.push(quote!(#slot: Table::#slot::<Implementation, Storage>));
            fields.push(quote!(#slot: unsafe extern "C" fn(#(#wire_types),*) -> *mut ()));
            adapters.push(quote! {
                unsafe extern "C" fn #slot<Implementation: super::#name + 'static, Storage: ::traitport::__private::HeapStorage<Implementation>>(#(#ids: #wire_types),*) -> *mut () {
                    let value = <Implementation as super::#name>::#method_name(#(#decoded),*);
                    Storage::store(value).cast()
                }
            });
            factory = quote! {
                #[inline]
                pub fn #method_name(&self, #(#ids: #rust_types),*) -> #object<'lib> {
                    #object { state: unsafe { (self.table.#slot)(#(#encoded),*) }, table: self.table }
                }
            };
            continue;
        }
        entries.push(quote!(#slot: Table::#slot::<Implementation>));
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
        let object_borrow = if method.receiver == Receiver::Exclusive {
            quote!(&'a mut)
        } else {
            quote!(&'a)
        };
        module_calls.push(quote! {
            /// Bind through this module after checking the object's table origin.
            #[inline]
            pub fn #bind<'a>(&'a self, object: #object_borrow #object<'lib>)
                -> ::core::option::Option<impl ::core::ops::#callable(#(#rust_types),*) -> #result + 'a>
            {
                // Match the ordinary module binder before interpreting private state.
                if !::core::ptr::eq(self.table, object.table) { return None; }
                let state = object.state;
                let invoke = self.table.#slot;
                Some(move |#(#ids: #rust_types),*| unsafe { invoke(state, #(#encoded),*) })
            }
        });
        let array_method_name = format_ident!("{}_array", method_name);
        let bind_array = format_ident!("bind_{}", array_method_name);
        // Keep both existing factory names and single-object bindings available.
        let array_name_taken = contract.methods.iter().any(|other| {
            if other.receiver == Receiver::Factory {
                other.name.unraw() == bind_array
            } else {
                other.name.unraw() == array_method_name
            }
        });
        if method.receiver == Receiver::Shared && !array_name_taken {
            module_calls.push(quote! {
                /// Bind a shared method for a fixed array of objects from this module.
                /// The closure stores a state pointer and a method entry per object.
                /// Returns `None` if any object belongs to another table.
                /// The resulting function takes an array index and panics if it is out of bounds.
                #[inline]
                pub fn #bind_array<'a, const N: usize>(&'a self, objects: &'a [#object<'lib>; N])
                    -> ::core::option::Option<impl ::core::ops::Fn(usize, #(#rust_types),*) -> #result + 'a>
                {
                    if objects.iter().any(|object| !::core::ptr::eq(self.table, object.table)) {
                        return None;
                    }

                    // Keep both operands adjacent so a callback can load them as a pair.
                    let invoke = self.table.#slot;
                    let entries = objects.each_ref().map(|object| (object.state, invoke));
                    Some(move |index: usize, #(#ids: #rust_types),*| {
                        let (state, call) = entries[index];
                        unsafe { call(state, #(#encoded),*) }
                    })
                }
            });
        }
        let signature = quote!(unsafe extern "C" fn(*mut (), #(#wire_types),*) -> #result);
        let load_method = ALIGNMENT.load_method(index, &slot, &signature);
        fields.push(quote!(#slot: #signature));
        adapters.push(quote! {
            unsafe extern "C" fn #slot<Implementation: super::#name + 'static>(state: *mut (), #(#ids: #wire_types),*) -> #result {
                #entry_alignment
                // The owner supplies the original allocation. Its borrow controls access.
                <Implementation as super::#name>::#method_name(unsafe { #borrow *state.cast::<Implementation>() }, #(#decoded),*)
            }
        });
        collection_calls.push(quote! {
            #[inline]
            pub fn #method_name(#borrow self, index: usize, #(#ids: #rust_types),*) -> #result {
                let (state, table) = self.rows.get(index);
                let invoke = #load_method;
                unsafe { invoke(*state, #(#encoded),*) }
            }
            /// Bind this method once for every provider represented in the collection.
            #[inline]
            pub fn #bind(#borrow self) -> impl ::core::ops::#callable(usize, #(#rust_types),*) -> #result + '_ {
                let lookup = self.rows.bind_method(|table| table.#slot);
                move |index, #(#ids),*| {
                    let (state, invoke) = lookup(index);
                    // The binding borrows the owners and retains their original indices.
                    unsafe { invoke(*state, #(#encoded),*) }
                }
            }
        });
        calls.push(quote! {
            #[inline]
            pub fn #method_name(#borrow self, #(#ids: #rust_types),*) -> #result {
                let table = self.table;
                let invoke = #load_method;
                unsafe { invoke(self.state, #(#encoded),*) }
            }
            /// Bind this method while borrowing the owning object.
            #[inline]
            pub fn #bind(#borrow self) -> impl ::core::ops::#callable(#(#rust_types),*) -> #result + '_ {
                let state = self.state;
                let invoke = self.table.#slot;
                move |#(#ids),*| unsafe { invoke(state, #(#encoded),*) }
            }
        });
    }
    quote! {
        #[allow(unused_imports)]
        #visibility use #private::{#module, #object, #collection};
        #[allow(non_snake_case)]
        mod #private {
            #[repr(C)]
            struct Table {
                destroy: unsafe extern "C" fn(*mut ()),
                #(#fields,)*
            }
            impl Table {
                #(#adapters)*
                unsafe extern "C" fn destroy<Implementation, Storage: ::traitport::__private::HeapStorage<Implementation>>(state: *mut ()) {
                    // Allocation and destruction stay in the same native image.
                    unsafe { Storage::destroy(state.cast::<Implementation>()) }
                }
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
            impl<'lib> #module<'lib> { #factory #(#module_calls)* }
            // The raw pointer prevents automatic Send/Sync for an erased implementation.
            #[repr(C)]
            pub struct #object<'lib> {
                #[cfg(not(all(target_arch = "aarch64", target_os = "linux")))]
                state: *mut (),
                // On AArch64 Linux, a leading non-null reference lets rustc put an embedded
                // handle before scalar fields without increasing the owner's alignment.
                table: &'lib Table,
                #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
                state: *mut (),
            }
            impl #object<'_> { #(#calls)* }
            impl ::core::ops::Drop for #object<'_> {
                fn drop(&mut self) { unsafe { (self.table.destroy)(self.state) } }
            }
            /// Own heap objects with a separate column of compact origin indices.
            /// Import `traitport::ObjectStore` for construction and insertion.
            pub struct #collection<'lib, Index: ::traitport::DispatchIndex = u8> {
                rows: ::traitport::__private::TaggedRows<'lib, *mut (), Table, Index>,
            }
            impl<'lib, Index: ::traitport::DispatchIndex> ::traitport::ObjectStore for #collection<'lib, Index> {
                type Object = #object<'lib>;
                fn with_capacity(capacity: usize) -> Self {
                    Self { rows: ::traitport::__private::TaggedRows::with_capacity(capacity) }
                }
                fn len(&self) -> usize { self.rows.len() }
                fn try_push(&mut self, object: Self::Object) -> ::core::result::Result<usize, Self::Object> {
                    // TaggedRows reserves both columns and the origin before transferring ownership.
                    self.rows.try_push(object.table, object, |owner| ::core::mem::ManuallyDrop::new(owner).state)
                }
            }
            impl<Index: ::traitport::DispatchIndex> #collection<'_, Index> { #(#collection_calls)* }
            impl<Index: ::traitport::DispatchIndex> ::core::ops::Drop for #collection<'_, Index> {
                fn drop(&mut self) {
                    for (state, table) in self.rows.iter() {
                        unsafe { (table.destroy)(*state) };
                    }
                }
            }
            impl<Implementation: super::#name + 'static, Storage: ::traitport::__private::HeapStorage<Implementation>>
                ::traitport::__private::HeapExport<Implementation, Storage> for super::#ordinary<'_> {
                const EXPORT: ::traitport::__private::Export = {
                    let table: &'static Table = const { &Table {
                        destroy: Table::destroy::<Implementation, Storage>, #(#entries,)*
                    } };
                    unsafe { ::traitport::__private::Export::new(#schema, (table as *const Table).cast()) }
                };
            }
            pub(super) const fn export<Implementation: super::#name + 'static>() -> ::traitport::__private::Export {
                <super::#ordinary<'_> as ::traitport::__private::HeapExport<Implementation, #storage>>::EXPORT
            }
        }
    }
}
