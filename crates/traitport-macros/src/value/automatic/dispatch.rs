//! Share host dispatch by complete method signature and isolate encoded fallbacks.
use crate::value::{request, Argument};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::collections::BTreeMap;
use syn::{FnArg, Ident, Signature, Type};

#[derive(Default)]
pub struct Dispatchers {
    groups: BTreeMap<String, Group>,
}

struct Group {
    name: Ident,
    slow: Ident,
    signature: Signature,
    fast: TokenStream,
    encoded: TokenStream,
    arguments: Vec<Ident>,
    inline: bool,
}

impl Dispatchers {
    pub fn add(
        &mut self,
        index: usize,
        sig: &Signature,
        args: &[Argument],
        result: &Type,
        module: &Ident,
        method_count: usize,
        fast: TokenStream,
    ) -> TokenStream {
        let mut normalized = sig.clone();
        normalized.ident = format_ident!("__traitport_signature");
        let descriptors = args.iter().map(|arg| &arg.descriptor);
        let encoders = args.iter().map(|arg| &arg.encode);
        // Conservative syntactic grouping includes receiver mutability, every type,
        // result, and codec policy. Distinct signatures never share a dispatcher.
        let key = quote!(#normalized #(#descriptors)* #(#encoders)*).to_string();
        let arguments: Vec<_> = args.iter().map(|arg| arg.name.clone()).collect();
        // Repeated signatures share a call site so selection can use one indexed load.
        let group = self.groups.entry(key).and_modify(|group| group.inline = false).or_insert_with(|| {
            // Keep the transport branch out of loops that pass only borrowed inputs.
            // The dispatcher can tail-call the native entry with the same arguments.
            let borrowed = !args.is_empty() && sig.inputs.iter().skip(1).all(|input| {
                matches!(input, FnArg::Typed(arg) if matches!(*arg.ty, Type::Reference(_)))
            });
            let name = format_ident!("__traitport_dispatch_{}", index);
            let slow = format_ident!("__traitport_fallback_{}", index);
            let mut signature = sig.clone();
            signature.ident = name.clone();
            // Keep the state and user arguments in native call order. Only the
            // host needs the trailing binding and index to select an entry.
            signature.unsafety = Some(syn::parse_quote!(unsafe));
            signature.inputs[0] = FnArg::Typed(syn::parse_quote!(__traitport_state: *mut ()));
            signature.inputs.push(syn::parse_quote!(__traitport_binding: &::traitport::__private::ValueBinding<'_, #method_count>));
            signature.inputs.push(syn::parse_quote!(__traitport_method: ::core::primitive::usize));
            let request = request::encode(args.iter());
            let encoded = quote! {
                #request
                if let ::core::option::Option::Some(binding) = __traitport_binding.automatic[__traitport_method] {
                    return unsafe { binding.receive::<#result>(|output, mode| {
                        (binding.encoded)(__traitport_state, ::traitport::__private::Slice::new(&bytes), output, mode)
                    }) };
                }
                if let (::core::option::Option::Some((width, _)), ::core::option::Option::Some(call)) =
                    (<#result as ::traitport::AbiValue>::SCALAR_RETURN, __traitport_binding.call_scalar) {
                    let word = unsafe { call(__traitport_state, __traitport_method, ::traitport::__private::Slice::new(&bytes)) };
                    return <#result as ::traitport::AbiValue>::decode(&mut &word.to_le_bytes()[..width]);
                }
                let reply = unsafe { (__traitport_binding.table.call)(__traitport_state, __traitport_method, ::traitport::__private::Slice::new(&bytes)) };
                <#result as ::traitport::AbiValue>::decode(&mut reply.as_slice())
            };
            Group { name, slow, signature, fast, encoded, arguments: arguments.clone(), inline: !borrowed }
        });
        let name = &group.name;
        quote! {
            #[inline(always)]
            #sig {
                // The receiver borrow protects this state for the entire call.
                // The index belongs to this signature in the same binding.
                unsafe { #module::#name(self.owner.pointer, #(#arguments,)* &self.owner.binding, #index) }
            }
        }
    }

    pub fn generate(self) -> TokenStream {
        let groups = self.groups.into_values().map(|group| {
            let Group {
                slow,
                signature,
                fast,
                encoded,
                arguments,
                inline,
                ..
            } = group;
            let mut fallback = signature.clone();
            fallback.ident = slow.clone();
            let inline = if inline {
                quote!(#[inline(always)])
            } else {
                quote!(#[inline(never)])
            };
            quote! {
                #inline
                #signature {
                    #fast
                    unsafe { Self::#slow(__traitport_state, #(#arguments,)* __traitport_binding, __traitport_method) }
                }
                #[inline(never)]
                #[cold]
                #fallback { #encoded }
            }
        });
        quote!(#(#groups)*)
    }
}
