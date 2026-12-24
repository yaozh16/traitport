//! Generate a factory whose concrete result can borrow a registered callback or a state region.
//! The scoped@1 directory contains one C factory returning state and method-table
//! pointers in that order. The method table starts with destruction, followed by
//! non-factory methods in declaration order. Every entry acts on that factory's
//! concrete state. Region-backed handles destroy the state without freeing its bytes.
use crate::model::{Contract, Receiver, Value};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

pub(super) fn generate(contract: Contract) -> TokenStream {
    let storage = contract.strategy.storage();
    let Contract {
        name,
        visibility,
        docs,
        schema,
        methods,
        ..
    } = contract;
    let schema = format!("{schema}|traitport.scoped@1");
    let provider = format_ident!("{}Provider", name);
    let module = format_ident!("{}Module", name);
    let object = format_ident!("{}Object", name);
    let private = format_ident!("__traitport_scoped_{}", name);
    let mut declarations = Vec::new();
    let mut fields = Vec::new();
    let mut adapters = Vec::new();
    let mut entries = Vec::new();
    let mut calls = Vec::new();
    let mut factory_field = TokenStream::new();
    let mut factory_adapter = TokenStream::new();
    let mut factory_call = TokenStream::new();
    let mut destroy_state = quote!(unsafe {
        <#storage as ::traitport::__private::HeapStorage<T>>::destroy(state.cast::<T>())
    });
    for (index, method) in methods.iter().enumerate() {
        let method_name = &method.name;
        let docs = &method.docs;
        let args: Vec<_> = method
            .args
            .iter()
            .map(|(id, ty)| {
                let rust = ty.rust_type();
                quote!(#id: #rust)
            })
            .collect();
        let ids: Vec<_> = (0..args.len()).map(|i| format_ident!("arg{i}")).collect();
        let types: Vec<&Value> = method.args.iter().map(|(_, ty)| ty).collect();
        let rust: Vec<_> = types.iter().map(|ty| ty.rust_type()).collect();
        let wire: Vec<_> = types.iter().map(|ty| ty.wire_type()).collect();
        let encoded = types.iter().zip(&ids).map(|(ty, id)| ty.encode(id));
        let decoded = types.iter().zip(&ids).map(|(ty, id)| ty.decode(id));
        if method.receiver == Receiver::Factory {
            declarations.push(quote!(#(#docs)* fn #method_name(#(#args),*) -> Self;));
            factory_field =
                quote!(create: for<'capture> unsafe extern "C" fn(#(#wire),*) -> Erased);
            let store = if let Some(index) =
                types.iter().position(|v| matches!(v, Value::StateRegion))
            {
                let region = &ids[index];
                destroy_state = quote!(unsafe { ::core::ptr::drop_in_place(state.cast::<T>()) });
                quote!(::traitport::__private::store_in_region(#region, value))
            } else {
                quote!(
                    <#storage as ::traitport::__private::HeapStorage<_>>::store(value).cast()
                )
            };
            factory_adapter = quote! {
                unsafe extern "C" fn create<'capture, P: super::#provider>(#(#ids: #wire),*) -> Erased {
                    let value = <P::Object<'capture> as super::#name<'capture>>::#method_name(#(#decoded),*);
                    // Select the destructor and methods for this specific factory result.
                    let table = Methods::of::<P::Object<'capture>>();
                    Erased { state: #store, table }
                }
            };
            factory_call = quote! {
                #(#docs)* #[inline]
                pub fn #method_name<'capture>(&self, #(#ids: #rust),*) -> #object<'capture> where 'lib: 'capture {
                    #object { erased: unsafe { (self.table.create)(#(#encoded),*) }, borrow: ::core::marker::PhantomData }
                }
            };
            continue;
        }

        let slot = format_ident!("slot_{index}");
        let bind = format_ident!("bind_{}", method_name);
        let (borrow, callable) = if method.receiver == Receiver::Exclusive {
            (quote!(&mut), quote!(FnMut))
        } else {
            (quote!(&), quote!(Fn))
        };
        let result = method
            .result
            .as_ref()
            .map_or_else(|| quote!(()), |ty| quote!(::core::primitive::#ty));
        declarations.push(quote!(#(#docs)* fn #method_name(#borrow self, #(#args),*) -> #result;));
        fields.push(quote!(#slot: unsafe extern "C" fn(*mut (), #(#wire),*) -> #result));
        entries.push(quote!(#slot: Self::#slot::<T>));
        adapters.push(quote! {
            unsafe extern "C" fn #slot<'capture, T: super::#name<'capture>>(state: *mut (), #(#ids: #wire),*) -> #result {
                <T as super::#name<'capture>>::#method_name(unsafe { #borrow *state.cast::<T>() }, #(#decoded),*)
            }
        });
        let bound_encoded = encoded.clone();
        calls.push(quote! {
            #(#docs)* #[inline]
            pub fn #method_name(#borrow self, #(#ids: #rust),*) -> #result {
                unsafe { ((*self.erased.table).#slot)(self.erased.state, #(#encoded),*) }
            }
            #[inline]
            pub fn #bind(#borrow self) -> impl ::core::ops::#callable(#(#rust),*) -> #result + '_ {
                let state = self.erased.state;
                let invoke = unsafe { (*self.erased.table).#slot };
                move |#(#ids),*| unsafe { invoke(state, #(#bound_encoded),*) }
            }
        });
    }
    quote! {
        #(#docs)* #visibility trait #name<'capture> { #(#declarations)* }
        /// Select the concrete plugin object for each incoming factory lifetime.
        #visibility trait #provider: 'static { type Object<'capture>: #name<'capture> + 'capture; }
        #[allow(unused_imports)]
        #visibility use #private::{#module, #object};
        #[allow(non_snake_case)]
        mod #private {
            #[repr(C)] struct Factory { #factory_field }
            #[repr(C)] struct Methods { destroy: unsafe extern "C" fn(*mut ()), #(#fields,)* }
            #[repr(C)] struct Erased { state: *mut (), table: *const Methods }
            impl Methods {
                const fn of<'capture, T: super::#name<'capture>>() -> &'static Methods {
                    const { &Methods { destroy: Self::destroy::<T>, #(#entries,)* } }
                }
                unsafe extern "C" fn destroy<T>(state: *mut ()) {
                    #destroy_state
                }
                #(#adapters)*
            }
            #[derive(Clone, Copy)] pub struct #module<'lib> { table: &'lib Factory }
            impl<'lib> ::core::convert::TryFrom<::traitport::Module<'lib>> for #module<'lib> {
                type Error = ::traitport::BindError;
                fn try_from(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, Self::Error> {
                    let raw = module.resolve(#schema)?;
                    Ok(Self { table: unsafe { &*raw.cast::<Factory>() } })
                }
            }
            impl<'lib> #module<'lib> {
                #factory_call
                #[doc(hidden)]
                pub const fn exports<P: super::#provider>() -> &'static [::traitport::__private::Export] {
                    const { &[Self::export::<P>()] }
                }
                pub const fn export<P: super::#provider>() -> ::traitport::__private::Export {
                    #factory_adapter
                    let table: &'static Factory = const { &Factory { create: create::<P> } };
                    unsafe { ::traitport::__private::Export::new(#schema, (table as *const Factory).cast()) }
                }
            }
            pub struct #object<'capture> {
                erased: Erased,
                borrow: ::core::marker::PhantomData<&'capture dyn Fn()>,
            }
            impl #object<'_> { #(#calls)* }
            impl ::core::ops::Drop for #object<'_> {
                fn drop(&mut self) { unsafe { ((*self.erased.table).destroy)(self.erased.state) } }
            }
        }
    }
}
