//! Generate a bulk entry for each scalar method and its ordered host-side fallback.
//! The batch@1 and fold@1 directories start with the ordinary table, followed by
//! eligible entries in declaration order. Their factory, methods and destructor
//! use the same concrete state. A batch entry takes the receiver, native-size
//! count, one pointer per input column and a pointer for a value-result column.
//! The caller lends all columns until the ordered loop completes. Length checks
//! precede every call or write, including when the loop runs in the host.
use crate::model::{Contract, Method, Receiver, Value};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

fn scalar_arguments(method: &Method) -> bool {
    method
        .args
        .iter()
        .all(|(_, value)| matches!(value, Value::Scalar(_)))
}

pub(super) enum Operation {
    Batch,
    Fold,
}
pub(super) fn generate(contract: &Contract, operation: Operation) -> (TokenStream, TokenStream) {
    let (kind, suffix) = match operation {
        Operation::Batch if contract.batch => ("Batch", "batch"),
        Operation::Fold if contract.fold => ("Fold", "fold"),
        _ => return (TokenStream::new(), TokenStream::new()),
    };
    let directory = format_ident!("{}Directory", kind);
    let entry_table = format_ident!("{}Entries", kind);
    let export = format_ident!("{}Export", kind);
    let name = &contract.name;
    let visibility = &contract.visibility;
    let private = format_ident!("__traitport_{}", name);
    let module = format_ident!("{}Module", name);
    let object = format_ident!("{}Object", name);
    let bulk_module = format_ident!("{}{}Module", name, kind);
    let bulk_object = format_ident!("{}{}Object", name, kind);
    let schema = format!("{}|traitport.{suffix}@1", contract.schema);
    let mut factory = TokenStream::new();
    let mut fields = Vec::new();
    let mut entries = Vec::new();
    let mut adapters = Vec::new();
    let mut methods = Vec::new();
    for (index, method) in contract.methods.iter().enumerate() {
        let business = &method.name;
        let ids: Vec<_> = (0..method.args.len())
            .map(|i| format_ident!("arg{i}"))
            .collect();
        let types: Vec<_> = method
            .args
            .iter()
            .map(|(_, value)| value.rust_type())
            .collect();
        if method.receiver == Receiver::Factory {
            factory = quote! {
                #[inline]
                pub fn #business(&self, #(#ids: #types),*) -> #bulk_object<'lib> {
                    #bulk_object { object: self.base.#business(#(#ids),*), entries: self.entries }
                }
            };
            continue;
        }
        let (borrow, access) = if method.receiver == Receiver::Exclusive {
            (quote!(&mut), quote!(get_mut))
        } else {
            (quote!(&), quote!(get))
        };
        let slot = format_ident!("slot_{index}");
        if matches!(operation, Operation::Fold) {
            if let Some(fold) = super::fold::generate(name, method, &slot, &borrow, &access) {
                fields.push(fold.field);
                entries.push(quote!(#slot: #entry_table::#slot::<Implementation>));
                adapters.push(fold.adapter);
                methods.push(fold.call);
                continue;
            }
        }
        if matches!(operation, Operation::Fold) || !scalar_arguments(method) {
            let result = method
                .result
                .as_ref()
                .map_or_else(|| quote!(()), |r| quote!(::core::primitive::#r));
            methods.push(quote! {
                #[inline]
                pub fn #business(#borrow self, #(#ids: #types),*) -> #result {
                    self.object.#business(#(#ids),*)
                }
            });
            continue;
        }

        let mut params: Vec<_> = ids
            .iter()
            .zip(&types)
            .map(|(id, ty)| quote!(#id: &[#ty]))
            .collect();
        let mut columns = ids.clone();
        let mut wires: Vec<_> = ids
            .iter()
            .zip(&types)
            .map(|(id, ty)| quote!(#id: *const #ty))
            .collect();
        let mut pointers: Vec<_> = ids.iter().map(|id| quote!(#id.as_ptr())).collect();
        let mut decode: Vec<_> = ids
            .iter()
            .map(|id| {
                quote! {
                    let #id = unsafe { ::core::slice::from_raw_parts(#id, count) };
                }
            })
            .collect();
        let mut write = TokenStream::new();
        if let Some(result) = &method.result {
            let output = format_ident!("output");
            columns.push(output.clone());
            params.push(quote!(#output: &mut [::core::primitive::#result]));
            wires.push(quote!(#output: *mut ::core::primitive::#result));
            pointers.push(quote!(#output.as_mut_ptr()));
            decode.push(
                quote!(let #output = unsafe { ::core::slice::from_raw_parts_mut(#output, count) };),
            );
            write = quote!(#output[i] =);
        }

        let column_params = params.clone();
        // All column lengths are checked before any call or write, including in the fallback.
        let lengths = if let Some((first, others)) = columns.split_first() {
            quote! { let count = #first.len(); #( ::core::assert_eq!(#others.len(), count, "batch column length mismatch"); )* }
        } else {
            params.push(quote!(count: usize));
            TokenStream::new()
        };
        let index = if columns.is_empty() {
            quote!(_)
        } else {
            quote!(i)
        };
        let state = quote!(#borrow ::traitport::__private::Storage);
        fields.push(quote!(#slot: unsafe extern "C" fn(#state, usize, #(#wires),*)));
        entries.push(quote!(#slot: #entry_table::#slot::<Implementation>));
        adapters.push(quote! {
            unsafe extern "C" fn #slot<Implementation: super::#name + 'static>(
                state: #state, count: usize, #(#wires),*
            ) {
                // Typed borrows carry the receiver and column aliasing rules into the loop.
                #[inline]
                fn apply<Implementation: super::#name + 'static>(
                    receiver: #borrow Implementation, count: usize, #(#column_params),*
                ) {
                    for #index in 0..count {
                        #write <Implementation as super::#name>::#business(receiver, #(#ids[i]),*);
                    }
                }
                // The matched factory created the receiver. The caller lends all columns for this call.
                let receiver = unsafe { state.#access::<Implementation>() };
                #(#decode)*
                apply::<Implementation>(receiver, count, #(#columns),*);
            }
        });
        methods.push(quote! {
            #[inline]
            pub fn #business(#borrow self, #(#params),*) {
                #lengths
                if count == 0 { return; }
                let state = #borrow self.object.state;
                if let Some(entries) = self.entries {
                    unsafe { (entries.#slot)(state, count, #(#pointers),*) };
                } else {
                    let invoke = self.object.table.#slot;
                    for #index in 0..count {
                        #write unsafe { invoke(state, #(#ids[i]),*) };
                    }
                }
            }
        });
    }
    let public = quote! {
        #[allow(unused_imports)]
        #visibility use #private::{#bulk_module, #bulk_object};
    };
    let items = quote! {
        #[repr(C)]
        struct #entry_table { #(#fields,)* }
        impl #entry_table { #(#adapters)* }
        #[repr(C)]
        struct #directory { base: Table, entries: #entry_table }

        /// Bind ordered calls on one provider, with scalar fallback for an ordinary export.
        #[derive(Clone, Copy)]
        pub struct #bulk_module<'lib> { base: #module<'lib>, entries: Option<&'lib #entry_table> }
        impl<'lib> ::core::convert::TryFrom<::traitport::Module<'lib>> for #bulk_module<'lib> {
            type Error = ::traitport::BindError;
            fn try_from(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, Self::Error> {
                if let Ok(raw) = module.resolve(#schema) {
                    // This single descriptor covers both the scalar factory and the ordered method entries.
                    let directory = unsafe { &*raw.cast::<#directory>() };
                    Ok(Self { base: #module { table: &directory.base }, entries: Some(&directory.entries) })
                } else {
                    Ok(Self { base: #module::bind(module)?, entries: None })
                }
            }
        }
        impl<'lib> #bulk_module<'lib> { #factory }
        /// The factory keeps the scalar owner and the ordered method entries paired with the same origin.
        pub struct #bulk_object<'lib> { object: #object<'lib>, entries: Option<&'lib #entry_table> }
        impl #bulk_object<'_> { #(#methods)* }
        impl<Implementation: super::#name + 'static> ::traitport::__private::#export<Implementation> for #module<'_> {
            const EXPORT: ::traitport::__private::Export = {
                let directory: &'static #directory = const { &#directory {
                    base: Table::for_implementation::<Implementation>(),
                    entries: #entry_table { #(#entries,)* },
                } };
                unsafe { ::traitport::__private::Export::new(#schema, (directory as *const #directory).cast()) }
            };
        }
    };
    (public, items)
}
