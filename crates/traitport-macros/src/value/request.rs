//! Generate caller storage for the arguments carried in one encoded request.
use super::Argument;
use proc_macro2::TokenStream;
use quote::quote;

pub fn encode<'a>(args: impl Iterator<Item = &'a Argument>) -> TokenStream {
    let args: Vec<_> = args.collect();
    if args.is_empty() {
        return quote!(let bytes: [::core::primitive::u8; 0] = [];);
    }
    let encodes = args.iter().map(|arg| &arg.encode);
    let mut heap = quote! {
        let mut bytes = ::traitport::__private::Vec::new();
        #(#encodes)*
    };
    let Some(values) = args
        .iter()
        .map(|arg| arg.fixed_value.as_ref())
        .collect::<Option<Vec<_>>>()
    else {
        return heap;
    };
    let widths = args.iter().map(|arg| &arg.codec);
    // Exact sizes are optional. Unknown codecs retain ordinary buffer growth.
    let reserve = quote! {
        let __traitport_size = (|| -> ::core::option::Option<usize> {
            let mut size = 0usize;
            #(size = size.checked_add(::traitport::__private::argument_width::<#widths>()
                .or_else(|| ::traitport::AbiValue::reply_size(#values))?)?;)*
            ::core::option::Option::Some(size)
        })();
        if let ::core::option::Option::Some(size) = __traitport_size {
            let _ = bytes.try_reserve_exact(size);
        }
    };
    let encodes = args.iter().map(|arg| &arg.encode);
    heap = quote! {
        let mut bytes = ::traitport::__private::Vec::new();
        #reserve
        #(#encodes)*
    };
    let types = args.iter().map(|arg| &arg.codec);
    let size = quote! {
        ::traitport::__private::request_stack_size(&[#(::traitport::__private::argument_width::<#types>()),*])
    };
    quote! {
        let mut __traitport_stack;
        let __traitport_heap;
        let bytes: &[::core::primitive::u8] = if const { #size.is_some() } {
            __traitport_stack = [0u8; match #size {
                ::core::option::Option::Some(size) => size,
                ::core::option::Option::None => 0,
            }];
            let rest = &mut __traitport_stack[..];
            #(let rest = ::traitport::__private::write_argument(#values, rest);)*
            let _ = rest;
            &__traitport_stack
        } else {
            #heap
            __traitport_heap = bytes;
            &__traitport_heap
        };
    }
}
