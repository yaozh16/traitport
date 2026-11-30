//! Generate value calls with separate UTF-8 views in declaration order.
use super::Argument;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, Signature, Type};

struct Entry {
    index: usize,
    buffered: TokenStream,
    scalar: TokenStream,
}

#[derive(Default)]
pub struct TextMethods {
    proxies: Vec<TokenStream>,
    method_proxies: Vec<TokenStream>,
    entries: Vec<Entry>,
    layout: Vec<TokenStream>,
}

impl TextMethods {
    pub fn add(
        &mut self,
        index: usize,
        sig: &Signature,
        args: &[Argument],
        result: &Type,
        interface: &Ident,
    ) {
        let method = &sig.ident;
        let mutable = sig.receiver().unwrap().mutability;
        let names = args.iter().map(|a| &a.name);
        let fallback = quote!(#interface::#method(&#mutable self.object, #(#names),*));
        // Distinguish method boundaries, argument positions and codec opt-in.
        // The byte roles are 0 for an encoded argument and 1 for borrowed text.
        let roles = args.iter().map(|arg| u8::from(arg.borrowed_text));
        let codecs = args.iter().filter(|a| !a.borrowed_text).map(|a| &a.codec);
        let eligible = quote!(true #(&& <#codecs as ::traitport::AbiValue>::INDEPENDENT_ENCODING)*);
        if !args.iter().any(|a| a.borrowed_text) {
            self.layout.push(quote!(2u8, #(#roles,)*));
            let proxy = quote!(#sig { #fallback });
            self.method_proxies.push(proxy.clone());
            self.proxies.push(proxy);
            return;
        }
        self.layout
            .push(quote!(if #eligible { 3u8 } else { 2u8 }, #(#roles,)*));
        let slot = self.entries.len();
        let request = super::request::encode(args.iter().filter(|a| !a.borrowed_text));
        let views: Vec<_> = args
            .iter()
            .filter(|a| a.borrowed_text)
            .map(|a| {
                let name = &a.name;
                quote!(::traitport::__private::Utf8View::new(#name))
            })
            .collect();
        let proxy = |entry: TokenStream, pointer: TokenStream| {
            quote! {
                #sig {
                    if !(#eligible) { return #fallback; }
                    #entry
                    #request
                    let views = [#(#views),*];
                    let bytes = ::traitport::__private::Slice::new(&bytes);
                    let views = ::traitport::__private::Slice::new(&views);
                    let pointer = #pointer;
                    if let ::core::option::Option::Some((width, _)) = <#result as ::traitport::AbiValue>::SCALAR_RETURN {
                        let word = unsafe { (table.call_scalar)(pointer, #index, bytes, views) };
                        return <#result as ::traitport::AbiValue>::decode(&mut &word.to_le_bytes()[..width]);
                    }
                    let reply = unsafe { (table.call)(pointer, #index, bytes, views) };
                    <#result as ::traitport::AbiValue>::decode(&mut reply.as_slice())
                }
            }
        };
        self.proxies.push(proxy(
            quote! { let ::core::option::Option::Some(table) = self.table else { return #fallback }; },
            quote!(self.object.object.owner.pointer),
        ));
        self.method_proxies.push(proxy(
            quote! {
                let ::core::option::Option::Some(methods) = self.methods else { return #fallback };
                let table = &methods[#slot];
            },
            quote!(self.object.object.object.owner.pointer),
        ));
        let mut position = 0usize;
        let decodes = args.iter().map(|arg| {
            if arg.borrowed_text {
                let name = &arg.name;
                let index = position;
                position += 1;
                quote!(let #name = views[#index].as_str();)
            } else {
                arg.decode.clone()
            }
        });
        let passes = args.iter().map(|a| &a.pass);
        let invoke = quote! {
            #(#decodes)*
            let result = <T as #interface>::#method(unsafe { &#mutable *pointer.cast::<T>() }, #(#passes),*);
        };
        self.entries.push(Entry {
            index,
            buffered: quote!(#invoke output = ::traitport::__private::CallBuffer::encode_bytes(&result);),
            scalar: quote!(#invoke ::traitport::__private::encode_scalar(&result)),
        });
    }

    pub fn generate(
        self,
        interface: &Ident,
        visibility: &syn::Visibility,
        key: &str,
    ) -> TokenStream {
        if self.entries.is_empty() {
            return TokenStream::new();
        }
        let module = format_ident!("{}Module", interface);
        let scalar_module = format_ident!("{}ScalarModule", interface);
        let scalar_object = format_ident!("{}ScalarObject", interface);
        let module_name = format_ident!("{}TextModule", interface);
        let object_name = format_ident!("{}TextObject", interface);
        let methods_module = format_ident!("{}TextMethodsModule", interface);
        let methods_object = format_ident!("{}TextMethodsObject", interface);
        let key = format!("{key}|borrowed-text@1");
        let methods_key = format!("{key}|method-entries@1");
        let Self {
            proxies,
            method_proxies,
            entries,
            layout,
        } = self;
        let count = entries.len();
        let args = |method: TokenStream| {
            quote! {
                pointer: *mut (), #method: ::core::primitive::usize, bytes: ::traitport::__private::Slice<'_, u8>,
                text: ::traitport::__private::Slice<'_, ::traitport::__private::Utf8View<'_>>
            }
        };
        let params = args(quote!(method));
        let method_params = args(quote!(_));
        let decode = quote! { let mut input = bytes.as_slice(); let views = text.as_slice(); };
        let mut buffered_arms = Vec::new();
        let mut scalar_arms = Vec::new();
        let mut wrappers = Vec::new();
        let mut fields = Vec::new();
        for Entry {
            index,
            buffered,
            scalar,
        } in entries
        {
            buffered_arms.push(quote!(#index => { #buffered }));
            scalar_arms.push(quote!(#index => { #scalar }));
            let call = format_ident!("__traitport_text_call_{}", index);
            let word = format_ident!("__traitport_text_scalar_{}", index);
            wrappers.push(quote! {
                unsafe extern "C" fn #call<T: #interface>(#method_params) -> ::traitport::__private::CallBuffer {
                    #decode
                    let output;
                    #buffered
                    ::traitport::__private::CallBuffer::new(output)
                }
                unsafe extern "C" fn #word<T: #interface>(#method_params) -> u64 {
                    #decode
                    #scalar
                }
            });
            fields.push(quote!(::traitport::__private::TextMethod { call: #call::<T>, call_scalar: #word::<T> }));
        }
        quote! {
            impl #module<'_> {
                fn text_layout() -> &'static [u8] {
                    const { &[#(#layout)*] }
                }
                const fn text_table<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::TextTable {
                    extern "C" fn layout() -> ::traitport::__private::Slice<'static, u8> {
                        ::traitport::__private::Slice::new(#module::text_layout())
                    }
                    unsafe extern "C" fn call<T: #interface>(#params) -> ::traitport::__private::CallBuffer {
                        #decode
                        let output;
                        match method { #(#buffered_arms)* _ => unreachable!("invalid text method index") }
                        ::traitport::__private::CallBuffer::new(output)
                    }
                    unsafe extern "C" fn call_scalar<T: #interface>(#params) -> u64 {
                        #decode
                        match method { #(#scalar_arms)* _ => unreachable!("invalid text method index") }
                    }
                    ::traitport::__private::TextTable {
                        base: Self::scalar_table::<T>(), layout, call: call::<T>, call_scalar: call_scalar::<T>,
                    }
                }
                pub const fn export_text<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::Export {
                    let table = const { &Self::text_table::<T>() };
                    unsafe { ::traitport::__private::Export::new(#key, (table as *const ::traitport::__private::TextTable).cast()) }
                }
                pub const fn export_text_methods<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::Export {
                    // Reuse each shared dispatch arm's decoder, business call and reply encoder.
                    #(#wrappers)*
                    extern "C" fn methods<T: #interface>() -> ::traitport::__private::Slice<'static, ::traitport::__private::TextMethod> {
                        ::traitport::__private::Slice::new(const { &[#(#fields),*] })
                    }
                    let table = const { &::traitport::__private::TextMethodTable { base: Self::text_table::<T>(), methods: methods::<T> } };
                    unsafe { ::traitport::__private::Export::new(#methods_key, (table as *const ::traitport::__private::TextMethodTable).cast()) }
                }
            }
            /// Bind value methods that can borrow the host's UTF-8 arguments during a call.
            #visibility struct #module_name<'lib> {
                base: #scalar_module<'lib>,
                table: ::core::option::Option<&'lib ::traitport::__private::TextTable>,
            }
            #visibility struct #object_name<'lib> {
                object: #scalar_object<'lib>,
                table: ::core::option::Option<&'lib ::traitport::__private::TextTable>,
            }
            impl #interface for #object_name<'_> { #(#proxies)* }
            impl<'lib> #module_name<'lib> {
                pub fn bind(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, ::traitport::BindError> {
                    if let ::core::result::Result::Ok(pointer) = module.resolve(#key) {
                        // Verify the full interface on this table before creating its state.
                        let table = unsafe { &*pointer.cast::<::traitport::__private::TextTable>() };
                        Self::from_table(table)
                    } else {
                        ::core::result::Result::Ok(Self { base: #scalar_module::bind(module)?, table: ::core::option::Option::None })
                    }
                }
                fn from_table(table: &'lib ::traitport::__private::TextTable) -> ::core::result::Result<Self, ::traitport::BindError> {
                    let base = #scalar_module::from_table(&table.base)?;
                    let compatible = (table.layout)().as_slice() == #module::text_layout();
                    ::core::result::Result::Ok(Self { base, table: compatible.then_some(table) })
                }
                pub fn create(&self) -> #object_name<'lib> {
                    #object_name { object: #scalar_module::create(&self.base), table: self.table }
                }
            }
            /// Bind a separate entry for each borrowed-text method.
            #visibility struct #methods_module<'lib> {
                base: #module_name<'lib>,
                methods: ::core::option::Option<&'lib [::traitport::__private::TextMethod; #count]>,
            }
            #visibility struct #methods_object<'lib> {
                object: #object_name<'lib>,
                methods: ::core::option::Option<&'lib [::traitport::__private::TextMethod; #count]>,
            }
            impl #interface for #methods_object<'_> { #(#method_proxies)* }
            impl<'lib> #methods_module<'lib> {
                pub fn bind(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, ::traitport::BindError> {
                    let ::core::result::Result::Ok(pointer) = module.resolve(#methods_key) else {
                        return ::core::result::Result::Ok(Self { base: #module_name::bind(module)?, methods: ::core::option::Option::None });
                    };
                    // Verify the fixed header and layout before accepting signature-ordered entries.
                    let table = unsafe { &*pointer.cast::<::traitport::__private::TextMethodTable>() };
                    let base = #module_name::from_table(&table.base)?;
                    let methods = if base.table.is_some() {
                        ::core::option::Option::Some(::core::convert::TryInto::try_into((table.methods)().as_slice())
                            .map_err(|_| ::traitport::BindError { expected: #methods_key })?)
                    } else { ::core::option::Option::None };
                    ::core::result::Result::Ok(Self { base, methods })
                }
                pub fn create(&self) -> #methods_object<'lib> {
                    #methods_object { object: #module_name::create(&self.base), methods: self.methods }
                }
            }
        }
    }
}
