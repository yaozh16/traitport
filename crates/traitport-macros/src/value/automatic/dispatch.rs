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
    uses: usize,
}

impl Dispatchers {
    pub fn add(
        &mut self,
        index: usize,
        sig: &Signature,
        args: &[Argument],
        result: &Type,
        module: &Ident,
        object: &Ident,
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
        let group = self.groups.entry(key).or_insert_with(|| {
            let name = format_ident!("__traitport_dispatch_{}", index);
            let slow = format_ident!("__traitport_fallback_{}", index);
            let mut signature = sig.clone();
            signature.ident = name.clone();
            let mutable = sig.receiver().unwrap().mutability;
            signature.inputs[0] = FnArg::Typed(syn::parse_quote!(__traitport_object: &#mutable #object<'_>));
            signature.inputs.insert(1, syn::parse_quote!(__traitport_method: ::core::primitive::usize));
            let request = request::encode(args.iter());
            let encoded = quote! {
                #request
                let owner = &__traitport_object.owner;
                if let ::core::option::Option::Some(binding) = owner.binding.automatic[__traitport_method] {
                    return unsafe { binding.receive::<#result>(|output, mode| {
                        (binding.encoded)(owner.pointer, ::traitport::__private::Slice::new(&bytes), output, mode)
                    }) };
                }
                if let (::core::option::Option::Some((width, _)), ::core::option::Option::Some(call)) =
                    (<#result as ::traitport::AbiValue>::SCALAR_RETURN, owner.binding.call_scalar) {
                    let word = unsafe { call(owner.pointer, __traitport_method, ::traitport::__private::Slice::new(&bytes)) };
                    return <#result as ::traitport::AbiValue>::decode(&mut &word.to_le_bytes()[..width]);
                }
                let reply = unsafe { (owner.binding.table.call)(owner.pointer, __traitport_method, ::traitport::__private::Slice::new(&bytes)) };
                <#result as ::traitport::AbiValue>::decode(&mut reply.as_slice())
            };
            Group { name, slow, signature, fast, encoded, arguments: arguments.clone(), uses: 0 }
        });
        group.uses += 1;
        let name = &group.name;
        quote! {
            #[inline(always)]
            #sig { #module::#name(self, #index, #(#arguments),*) }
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
                uses,
                ..
            } = group;
            let mut fallback = signature.clone();
            fallback.ident = slow.clone();
            // A single method needs no shared call site. Multiple matching methods
            // share one entry so their selection can collapse to an indexed call.
            let inline = if uses == 1 {
                quote!(#[inline(always)])
            } else {
                quote!(#[inline(never)])
            };
            quote! {
                #inline
                #signature {
                    #fast
                    Self::#slow(__traitport_object, __traitport_method, #(#arguments),*)
                }
                #[inline(never)]
                #fallback { #encoded }
            }
        });
        quote!(#(#groups)*)
    }
}
