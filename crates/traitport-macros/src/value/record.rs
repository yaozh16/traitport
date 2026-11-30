//! Generate transport for explicitly borrowed shared record slices.
mod word;
use super::Argument;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, Ident, Signature, Type, Visibility};

pub fn take_marker(arg: &mut FnArg) -> syn::Result<bool> {
    let FnArg::Typed(arg) = arg else {
        return Ok(false);
    };
    let mut selected = false;
    for attr in arg.attrs.iter().filter(|a| a.path().is_ident("traitport")) {
        if attr.parse_args::<Ident>()? != "borrow" || selected {
            return Err(syn::Error::new_spanned(
                attr,
                "expected one #[traitport(borrow)]",
            ));
        }
        selected = true;
    }
    arg.attrs.retain(|a| !a.path().is_ident("traitport"));
    Ok(selected)
}

#[derive(Default)]
pub struct RecordMethods {
    proxies: Vec<TokenStream>,
    single_proxies: Vec<TokenStream>,
    buffered: Vec<TokenStream>,
    scalars: Vec<TokenStream>,
    single_buffered: Vec<TokenStream>,
    single_scalars: Vec<TokenStream>,
    layout: Vec<TokenStream>,
    words: word::WordMethods,
}

impl RecordMethods {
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
        let fallback_for = |binding: TokenStream| {
            let base = if mutable.is_some() {
                quote!(unsafe { #binding::base_mut(&mut self.binding) })
            } else {
                quote!(#binding::base(&self.binding))
            };
            let names = args.iter().map(|a| &a.name);
            quote!(#interface::#method(#base, #(#names),*))
        };
        let fallback = fallback_for(quote!(::traitport::__private::RecordBinding));
        let word_fallback = fallback_for(quote!(::traitport::__private::WordRecordBinding));
        let encoded = || {
            args.iter()
                .filter(|a| a.record_element.is_none() && !a.borrowed_text)
        };
        let codecs = encoded().map(|a| &a.codec);
        let eligible = quote!(true #(&& <#codecs as ::traitport::AbiValue>::INDEPENDENT_ENCODING)*);
        let count = args.len();
        let exclusive = mutable.is_some();
        let has_views = args.iter().any(|a| a.record_element.is_some());
        let roles = args.iter().map(|a| match &a.record_element {
            Some(ty) => {
                quote!(::traitport::__private::RecordLayout::slice_argument::<#ty>(&mut layout);)
            }
            None if has_views && a.borrowed_text => {
                quote!(::traitport::__private::RecordLayout::text_argument(&mut layout);)
            }
            None => quote!(::traitport::__private::RecordLayout::encoded_argument(&mut layout);),
        });
        let enabled = if has_views {
            eligible.clone()
        } else {
            quote!(false)
        };
        self.layout
            .push(quote!(::traitport::__private::RecordLayout::method(&mut layout, #count, #exclusive, #enabled); #(#roles)*));
        if !has_views {
            self.words.forward(sig, &word_fallback);
            let proxy = quote!(#sig { #fallback });
            self.single_proxies.push(proxy.clone());
            self.proxies.push(proxy);
            return;
        }

        let request = super::request::encode(encoded());
        let mut views = Vec::new();
        let mut decodes = Vec::new();
        let mut passes = Vec::new();
        for arg in args {
            let name = &arg.name;
            if let Some(ty) = &arg.record_element {
                let slot = views.len();
                views.push(quote!(::traitport::__private::RecordView::new(#name)));
                decodes.push(quote!(let #name = unsafe { ::traitport::__private::RecordView::as_slice::<#ty>(&views[#slot]) };));
                passes.push(quote!(#name));
            } else if arg.borrowed_text {
                let slot = views.len();
                views.push(quote!(::traitport::__private::RecordView::new(::core::primitive::str::as_bytes(#name))));
                decodes.push(quote!(let #name = unsafe { ::traitport::__private::RecordView::as_str(&views[#slot]) };));
                passes.push(quote!(#name));
            } else {
                decodes.push(arg.decode.clone());
                passes.push(arg.pass.clone());
            }
        }
        let proxy = |prepare: TokenStream| {
            quote! {
                #sig {
                    if !(#eligible) { return #fallback; }
                    let ::core::option::Option::Some(table) = ::traitport::__private::RecordBinding::table(&self.binding) else { return #fallback; };
                    #request
                    #prepare
                    let bytes = ::traitport::__private::Slice::new(&bytes);
                    let pointer = Self::__traitport_record_pointer(self);
                    if let ::core::option::Option::Some((width, _)) = <#result as ::traitport::AbiValue>::SCALAR_RETURN {
                        let word = unsafe { (table.call_scalar)(pointer, #index, bytes, views) };
                        return <#result as ::traitport::AbiValue>::decode(&mut &word.to_le_bytes()[..width]);
                    }
                    let reply = unsafe { (table.call)(pointer, #index, bytes, views) };
                    <#result as ::traitport::AbiValue>::decode(&mut ::traitport::__private::CallBuffer::as_slice(&reply))
                }
            }
        };
        self.proxies.push(proxy(quote! {
            let views = [#(#views),*];
            let views = ::traitport::__private::Slice::new(&views);
        }));
        self.single_proxies.push(if let [view] = views.as_slice() {
            proxy(quote!(let views = #view;))
        } else {
            quote!(#sig { #fallback })
        });
        let invoke = quote! {
            #(#decodes)*
            let result = <T as #interface>::#method(unsafe { &#mutable *pointer.cast::<T>() }, #(#passes),*);
        };
        self.words.add(
            sig,
            args,
            result,
            &word_fallback,
            &eligible,
            &views,
            &invoke,
        );
        let buffered = quote!(#index => { #invoke output = ::traitport::__private::CallBuffer::encode_bytes(&result); });
        let scalar = quote!(#index => { #invoke ::traitport::__private::encode_scalar(&result) });
        if views.len() == 1 {
            self.single_buffered.push(buffered.clone());
            self.single_scalars.push(scalar.clone());
        }
        self.buffered.push(buffered);
        self.scalars.push(scalar);
    }

    pub fn generate(
        self,
        interface: &Ident,
        vis: &Visibility,
        key: &str,
        has_text: bool,
    ) -> TokenStream {
        if self.buffered.is_empty() {
            return TokenStream::new();
        }
        let Self {
            proxies,
            single_proxies,
            buffered,
            scalars,
            single_buffered,
            single_scalars,
            layout,
            words,
        } = self;
        let module = format_ident!("{}Module", interface);
        // Each header has its own lookup key. Its embedded base owns the object
        // and preserves older transports when an individual call falls back.
        let (kind, base_table, base_factory, owner) = if has_text {
            (
                "Text",
                quote!(::traitport::__private::TextTable),
                quote!(text_table),
                quote!(object.object.owner),
            )
        } else {
            (
                "Scalar",
                quote!(::traitport::__private::ScalarTable),
                quote!(scalar_table),
                quote!(object.owner),
            )
        };
        let base_module = format_ident!("{interface}{kind}Module");
        let base_object = format_ident!("{interface}{kind}Object");
        let record_module = format_ident!("{}RecordModule", interface);
        let record_object = format_ident!("{}RecordObject", interface);
        let key = format!("{key}|record-slices@1|{kind}");
        let entries = |view: TokenStream,
                       unpack: TokenStream,
                       buffered: &[TokenStream],
                       scalars: &[TokenStream]| {
            let params = quote!(pointer: *mut (), method: ::core::primitive::usize,
                bytes: ::traitport::__private::Slice<'_, ::core::primitive::u8>, records: #view);
            let unpack = quote!(let mut input = ::traitport::__private::Slice::as_slice(bytes); let views = #unpack;);
            quote! {
                unsafe extern "C" fn call<T: #interface>(#params) -> ::traitport::__private::CallBuffer {
                    #unpack
                    let output;
                    match method { #(#buffered)* _ => ::core::unreachable!("invalid record method index") }
                    ::traitport::__private::CallBuffer::new(output)
                }
                unsafe extern "C" fn call_scalar<T: #interface>(#params) -> ::core::primitive::u64 {
                    #unpack
                    match method { #(#scalars)* _ => ::core::unreachable!("invalid record method index") }
                }
            }
        };
        let directory = entries(
            quote!(::traitport::__private::Slice<'_, ::traitport::__private::RecordView<'_>>),
            quote!(::traitport::__private::Slice::as_slice(records)),
            &buffered,
            &scalars,
        );
        // Both revisions validate the base factory and layout from their own
        // header before retaining any call entry from it.
        let bind_base = quote! {
            let base = #base_module::from_table(&table.base)?;
            let compatible = ::traitport::__private::CallBuffer::matches(&(table.records.layout)(), &#module::record_layout());
            (base, compatible.then_some(&table.records))
        };
        let (single_export, single_binding) = if single_scalars.is_empty() {
            (TokenStream::new(), TokenStream::new())
        } else {
            let single_module = format_ident!("{interface}SingleRecordModule");
            let single_object = format_ident!("{interface}SingleRecordObject");
            let single_key = format!("{key}|single-view@1");
            let single = entries(
                quote!(::traitport::__private::RecordView<'_>),
                quote!(::core::slice::from_ref(&records)),
                &single_buffered,
                &single_scalars,
            );
            let bind_single = quote! {
                let table = &extended.base;
                let (base, directory) = { #bind_base };
                let calls = ::core::option::Option::map(directory, |_| &extended.single);
                let binding = unsafe { ::traitport::__private::RecordBinding::new(base, directory) };
                (#record_module { binding }, calls)
            };
            let (word_export, word_binding) =
                words.generate(interface, vis, &single_key, &base_table, &bind_single);
            (
                quote! {
                    const fn single_record_table<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::SingleRecordTable<#base_table> {
                        #single
                        ::traitport::__private::SingleRecordTable {
                            base: Self::record_table::<T>(),
                            single: ::traitport::__private::SingleRecordCalls { call: call::<T>, call_scalar: call_scalar::<T> },
                        }
                    }
                    pub const fn export_single_record<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::Export {
                        let table = const { &Self::single_record_table::<T>() };
                        unsafe { ::traitport::__private::Export::new(#single_key, (table as *const ::traitport::__private::SingleRecordTable<#base_table>).cast()) }
                    }
                    #word_export
                },
                quote! {
                    #word_binding
                    /// Bind a record view directly for methods with one borrowed view.
                    #vis struct #single_module<'lib> {
                        binding: ::traitport::__private::RecordBinding<'lib, #record_module<'lib>, ::traitport::__private::SingleRecordCalls>,
                    }
                    #vis struct #single_object<'lib> {
                        binding: ::traitport::__private::RecordBinding<'lib, #record_object<'lib>, ::traitport::__private::SingleRecordCalls>,
                    }
                    impl #single_object<'_> {
                        fn __traitport_record_pointer(&self) -> *mut () {
                            #record_object::__traitport_record_pointer(::traitport::__private::RecordBinding::base(&self.binding))
                        }
                    }
                    impl #interface for #single_object<'_> { #(#single_proxies)* }
                    impl<'lib> #single_module<'lib> {
                        pub fn bind(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, ::traitport::BindError> {
                            let (base, calls) = if let ::core::result::Result::Ok(pointer) = ::traitport::Module::resolve(module, #single_key) {
                                let extended = unsafe { &*pointer.cast::<::traitport::__private::SingleRecordTable<#base_table>>() };
                                #bind_single
                            } else { (#record_module::bind(module)?, ::core::option::Option::None) };
                            ::core::result::Result::Ok(Self { binding: unsafe { ::traitport::__private::RecordBinding::new(base, calls) } })
                        }
                        pub fn create(&self) -> #single_object<'lib> {
                            let base = #record_module::create(::traitport::__private::RecordBinding::base(&self.binding));
                            let table = ::traitport::__private::RecordBinding::table(&self.binding);
                            #single_object { binding: unsafe { ::traitport::__private::RecordBinding::new(base, table) } }
                        }
                    }
                },
            )
        };
        quote! {
            impl #module<'_> {
                fn record_layout() -> ::traitport::__private::Vec<::core::primitive::u8> {
                    let mut layout = <::traitport::__private::RecordLayout as ::core::default::Default>::default();
                    #(#layout)*
                    ::traitport::__private::RecordLayout::into_bytes(layout)
                }
                const fn record_table<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::RecordTable<#base_table> {
                    extern "C" fn layout() -> ::traitport::__private::CallBuffer {
                        ::traitport::__private::CallBuffer::new(#module::record_layout())
                    }
                    #directory
                    ::traitport::__private::RecordTable {
                        base: Self::#base_factory::<T>(), records: ::traitport::__private::RecordCalls {
                            layout, call: call::<T>, call_scalar: call_scalar::<T>,
                        },
                    }
                }
                pub const fn export_records<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::Export {
                    let table = const { &Self::record_table::<T>() };
                    unsafe { ::traitport::__private::Export::new(#key, (table as *const ::traitport::__private::RecordTable<#base_table>).cast()) }
                }
                #single_export
            }
            /// Bind shared record slices with an exact layout check and ordinary value fallback.
            #vis struct #record_module<'lib> { binding: ::traitport::__private::RecordBinding<'lib, #base_module<'lib>> }
            #vis struct #record_object<'lib> { binding: ::traitport::__private::RecordBinding<'lib, #base_object<'lib>> }
            impl #record_object<'_> {
                fn __traitport_record_pointer(&self) -> *mut () { ::traitport::__private::RecordBinding::base(&self.binding).#owner.pointer }
            }
            impl #interface for #record_object<'_> { #(#proxies)* }
            impl<'lib> #record_module<'lib> {
                pub fn bind(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, ::traitport::BindError> {
                    let (base, table) = if let ::core::result::Result::Ok(pointer) = ::traitport::Module::resolve(module, #key) {
                        let table = unsafe { &*pointer.cast::<::traitport::__private::RecordTable<#base_table>>() };
                        #bind_base
                    } else { (#base_module::bind(module)?, ::core::option::Option::None) };
                    ::core::result::Result::Ok(Self { binding: unsafe { ::traitport::__private::RecordBinding::new(base, table) } })
                }
                pub fn create(&self) -> #record_object<'lib> {
                    let object = #base_module::create(::traitport::__private::RecordBinding::base(&self.binding));
                    #record_object { binding: unsafe { ::traitport::__private::RecordBinding::new(object, ::traitport::__private::RecordBinding::table(&self.binding)) } }
                }
            }
            #single_binding
        }
    }
}
