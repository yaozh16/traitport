//! Generate an optional shared dispatch entry for plugin-owned byte payloads.
use super::super::{request, Argument};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, Signature, Type, Visibility};

pub struct PayloadMethods {
    kinds: Vec<TokenStream>,
    dispatch: Vec<TokenStream>,
    string_entries: Vec<TokenStream>,
    string_dispatch: Vec<TokenStream>,
    views: Vec<TokenStream>,
}

impl PayloadMethods {
    pub fn new(count: usize) -> Self {
        Self {
            kinds: vec![quote!(0u8); count],
            dispatch: Vec::new(),
            string_entries: vec![quote!(::core::option::Option::None); count],
            string_dispatch: Vec::new(),
            views: Vec::new(),
        }
    }

    pub fn add(
        &mut self,
        index: usize,
        object: &Ident,
        sig: &Signature,
        result: &Type,
        args: &[Argument],
        invoke: &TokenStream,
    ) {
        let codec = quote!(<#result as ::traitport::AbiValueView>::PAYLOAD);
        self.kinds[index] = quote!(match #codec {
            ::core::option::Option::Some(codec) => codec.kind as ::core::primitive::u8,
            ::core::option::Option::None => 0u8,
        });
        self.dispatch.push(quote!(#index => {
            #invoke
            ::traitport::__private::PayloadBuffer::new((#codec.unwrap().into_bytes)(result))
        }));
        let string_codec = quote!(<#result as ::traitport::AbiValueView>::STRING_PAYLOAD);
        self.string_entries[index] = quote!(if #string_codec.is_some() {
            ::core::option::Option::Some(call::<T> as ::traitport::__private::StringPayloadCall)
        } else { ::core::option::Option::None });
        self.string_dispatch.push(quote!(#index => {
            #invoke
            ::traitport::__private::StringPayload::new((#string_codec.unwrap().into_string)(result))
        }));
        let method = &sig.ident;
        let request = request::encode(args.iter());
        let names = args.iter().map(|arg| &arg.name);
        let base = if sig.receiver().unwrap().mutability.is_some() {
            quote!(unsafe { ::traitport::__private::PayloadBinding::base_mut(&mut self.binding) })
        } else {
            quote!(::traitport::__private::PayloadBinding::base(&self.binding))
        };
        self.views.push(quote! {
            /// Read the provider's original payload when both codecs support the same representation.
            pub #sig {
                if let ::core::option::Option::Some(codec) = #string_codec {
                    if let ::core::option::Option::Some(call) = ::traitport::__private::StringPayloadBinding::string_method(&self.binding, #index) {
                        #request
                        let reply = unsafe { call(::traitport::__private::PayloadBinding::base(&self.binding).owner.pointer, #index, ::traitport::__private::Slice::new(&bytes)) };
                        return consume((codec.view)(::traitport::__private::StringPayload::as_str(&reply)));
                    }
                }
                if let ::core::option::Option::Some(codec) = #codec {
                    if let ::core::option::Option::Some(call) = ::traitport::__private::PayloadBinding::method(&self.binding, #index, codec.kind) {
                        #request
                        let reply = unsafe { call(::traitport::__private::PayloadBinding::base(&self.binding).owner.pointer, #index, ::traitport::__private::Slice::new(&bytes)) };
                        return consume((codec.view)(::traitport::__private::PayloadBuffer::as_slice(&reply)));
                    }
                }
                #object::#method(#base, #(#names,)* consume)
            }
        });
    }

    pub fn generate(
        self,
        interface: &Ident,
        vis: &Visibility,
        key: &str,
        forwards: &[TokenStream],
    ) -> TokenStream {
        if self.views.is_empty() {
            return TokenStream::new();
        }
        let Self {
            kinds,
            dispatch,
            string_entries,
            string_dispatch,
            views,
        } = self;
        let count = kinds.len();
        let string_key = format!("{key}|string-payloads@1");
        let key = format!("{key}|byte-payloads@1");
        let base = format_ident!("{interface}Module");
        let object = format_ident!("{interface}Object");
        let module = format_ident!("{interface}PayloadModule");
        let proxy = format_ident!("{interface}PayloadObject");
        quote! {
            impl #base<'_> {
                const fn __traitport_payload_table<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::PayloadTable {
                    extern "C" fn kinds() -> ::traitport::__private::Slice<'static, ::core::primitive::u8> {
                        static KINDS: [::core::primitive::u8; #count] = [#(#kinds),*];
                        ::traitport::__private::Slice::new(&KINDS)
                    }
                    unsafe extern "C" fn call<T: #interface>(pointer: *mut (), method: ::core::primitive::usize, bytes: ::traitport::__private::Slice<'_, ::core::primitive::u8>) -> ::traitport::__private::PayloadBuffer {
                        let mut input = ::traitport::__private::Slice::as_slice(bytes);
                        match method { #(#dispatch)* _ => ::core::unreachable!("invalid payload method index") }
                    }
                    ::traitport::__private::PayloadTable { base: Self::value_table::<T>(), kinds, call: call::<T> }
                }
                pub const fn export_payloads<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::Export {
                    let table = const { &Self::__traitport_payload_table::<T>() };
                    unsafe { ::traitport::__private::Export::new(#key, (table as *const ::traitport::__private::PayloadTable).cast()) }
                }
                pub const fn export_string_payloads<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::Export {
                    extern "C" fn methods<T: #interface + 'static>() -> ::traitport::__private::Slice<'static, ::core::option::Option<::traitport::__private::StringPayloadCall>> {
                        ::traitport::__private::Slice::new(const { &[#(#string_entries),*] })
                    }
                    unsafe extern "C" fn call<T: #interface>(pointer: *mut (), method: ::core::primitive::usize, bytes: ::traitport::__private::Slice<'_, ::core::primitive::u8>) -> ::traitport::__private::StringPayload {
                        let mut input = ::traitport::__private::Slice::as_slice(bytes);
                        match method { #(#string_dispatch)* _ => ::core::unreachable!("invalid string payload method index") }
                    }
                    let table = const { &::traitport::__private::StringPayloadTable {
                        base: Self::__traitport_payload_table::<T>(), methods: methods::<T>,
                    }};
                    unsafe { ::traitport::__private::Export::new(#string_key, (table as *const ::traitport::__private::StringPayloadTable).cast()) }
                }
            }
            #vis struct #module<'lib> { binding: ::traitport::__private::StringPayloadBinding<'lib, #base<'lib>, #count> }
            #vis struct #proxy<'lib> { binding: ::traitport::__private::StringPayloadBinding<'lib, #object<'lib>, #count> }
            impl #interface for #proxy<'_> { #(#forwards)* }
            impl #proxy<'_> { #(#views)* }
            impl<'lib> #module<'lib> {
                pub fn bind(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, ::traitport::BindError> {
                    if let ::core::result::Result::Ok(ptr) = ::traitport::Module::resolve(module, #string_key) {
                        let table = unsafe { &*ptr.cast::<::traitport::__private::StringPayloadTable>() };
                        let base = #base::from_table(&table.base.base)?;
                        return ::core::result::Result::Ok(Self { binding: unsafe { ::traitport::__private::StringPayloadBinding::with_strings(base, table) } });
                    }
                    let (base, table) = if let ::core::result::Result::Ok(ptr) = ::traitport::Module::resolve(module, #key) {
                        let table = unsafe { &*ptr.cast::<::traitport::__private::PayloadTable>() };
                        let base = #base::from_table(&table.base)?;
                        (base, ::core::option::Option::Some(table))
                    } else {
                        (#base::bind(module)?, ::core::option::Option::None)
                    };
                    ::core::result::Result::Ok(Self { binding: unsafe { ::traitport::__private::StringPayloadBinding::from_byte_table(base, table) } })
                }
                pub fn create(&self) -> #proxy<'lib> {
                    let obj = #base::create(::traitport::__private::PayloadBinding::base(&self.binding));
                    #proxy { binding: unsafe { ::traitport::__private::PayloadBinding::for_object(&self.binding, obj) } }
                }
            }
        }
    }
}
