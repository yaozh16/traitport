//! Fold an event slice through the same scalar method on one provider object.
//! Each C entry takes the ordinary receiver, initial scalar and borrowed event
//! slice, and returns the final scalar. Every event observes the previous result
//! and receiver effects. The empty slice returns the initial scalar unchanged.
use crate::model::{Method, Value};
use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

pub(super) struct FoldMethod {
    pub field: TokenStream,
    pub adapter: TokenStream,
    pub call: TokenStream,
}

pub(super) fn generate(
    interface: &Ident,
    method: &Method,
    slot: &Ident,
    borrow: &TokenStream,
    access: &TokenStream,
) -> Option<FoldMethod> {
    let [(_, Value::Scalar(accumulator)), (_, Value::Scalar(event))] = method.args.as_slice()
    else {
        return None;
    };
    let result = method.result.as_ref()?;
    if result != accumulator {
        return None;
    }
    let name = &method.name;
    let a = quote!(::core::primitive::#result);
    let e = quote!(::core::primitive::#event);
    let state = quote!(#borrow ::traitport::__private::Storage);
    let events = quote!(::traitport::__private::Slice<'_, #e>);
    Some(FoldMethod {
        field: quote!(#slot: unsafe extern "C" fn(#state, #a, #events) -> #a),
        adapter: quote! {
            unsafe extern "C" fn #slot<Implementation: super::#interface + 'static>(
                state: #state, initial: #a, events: #events,
            ) -> #a {
                #[inline]
                fn apply<Implementation: super::#interface + 'static>(
                    receiver: #borrow Implementation, mut accumulator: #a, events: &[#e],
                ) -> #a {
                    for &event in events {
                        accumulator = <Implementation as super::#interface>::#name(receiver, accumulator, event);
                    }
                    accumulator
                }
                // This directory's factory owns the receiver, and the host lends the event slice.
                let receiver = unsafe { state.#access::<Implementation>() };
                apply::<Implementation>(receiver, initial, events.as_slice())
            }
        },
        call: quote! {
            #[inline]
            pub fn #name(#borrow self, mut accumulator: #a, events: &[#e]) -> #a {
                if events.is_empty() { return accumulator; }
                let state = #borrow self.object.state;
                if let Some(entries) = self.entries {
                    return unsafe { (entries.#slot)(state, accumulator, ::traitport::__private::Slice::new(events)) };
                }
                // Older providers receive the exact same sequence of individual calls.
                let invoke = self.object.table.#slot;
                for &event in events {
                    accumulator = unsafe { invoke(state, accumulator, event) };
                }
                accumulator
            }
        },
    })
}
