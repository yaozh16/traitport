//! Generate a word-sized request when both bound codecs declare the same width.
use super::{Argument, Ident, Signature, TokenStream, Type, Visibility};
use quote::{format_ident, quote};

#[derive(Default)]
pub(super) struct WordMethods {
    proxies: Vec<TokenStream>,
    widths: Vec<TokenStream>,
    buffered: Vec<TokenStream>,
    scalars: Vec<TokenStream>,
}

impl WordMethods {
    pub fn forward(&mut self, sig: &Signature, fallback: &TokenStream) {
        self.widths.push(quote!(0));
        self.proxies.push(quote!(#sig { #fallback }));
    }

    pub fn add(
        &mut self,
        sig: &Signature,
        args: &[Argument],
        result: &Type,
        fallback: &TokenStream,
        eligible: &TokenStream,
        views: &[TokenStream],
        invoke: &TokenStream,
    ) {
        // A single field can already occupy a register. Combining several
        // fields would add packing and unpacking work to both sides of the call.
        let mut encoded = args
            .iter()
            .filter(|a| a.record_element.is_none() && !a.borrowed_text);
        let (Some(arg), None, [_]) = (encoded.next(), encoded.next(), views) else {
            return self.forward(sig, fallback);
        };
        let Some(value) = &arg.fixed_value else {
            return self.forward(sig, fallback);
        };
        let view = &views[0];
        let index = self.widths.len();
        let ty = &arg.codec;
        let width = quote!(const { if #eligible {
            ::traitport::__private::word_request_width::<#ty>()
        } else { 0u8 } });
        self.widths.push(width.clone());
        self.proxies.push(quote! {
            #sig {
                if (#width) == 0 { return #fallback; }
                let ::core::option::Option::Some(table) = ::traitport::__private::WordRecordBinding::method(&self.binding, #index) else { return #fallback; };
                let record = #view;
                let mut packed = [0u8; 8];
                ::traitport::__private::write_argument(#value, &mut packed[..(#width) as ::core::primitive::usize]);
                let request = ::core::primitive::u64::from_le_bytes(packed);
                let pointer = Self::__traitport_record_pointer(self);
                if let ::core::option::Option::Some((width, _)) = <#result as ::traitport::AbiValue>::SCALAR_RETURN {
                    let reply = unsafe { (table.call_scalar)(pointer, #index, request, record) };
                    return <#result as ::traitport::AbiValue>::decode(&mut &reply.to_le_bytes()[..width]);
                }
                let reply = unsafe { (table.call)(pointer, #index, request, record) };
                <#result as ::traitport::AbiValue>::decode(&mut ::traitport::__private::CallBuffer::as_slice(&reply))
            }
        });
        let decode = quote! {
            let bytes = request.to_le_bytes();
            let mut input = &bytes[..(#width) as ::core::primitive::usize];
            #invoke
        };
        self.buffered
            .push(quote!(#index => { #decode let output = ::traitport::__private::CallBuffer::encode_bytes(&result); ::traitport::__private::CallBuffer::new(output) }));
        self.scalars
            .push(quote!(#index => { #decode ::traitport::__private::encode_scalar(&result) }));
    }

    pub fn generate(
        self,
        interface: &Ident,
        vis: &Visibility,
        single_key: &str,
        base_table: &TokenStream,
        bind_single: &TokenStream,
    ) -> (TokenStream, TokenStream) {
        let Self {
            proxies,
            widths,
            buffered,
            scalars,
        } = self;
        let count = widths.len();
        let module = format_ident!("{interface}Module");
        let single_module = format_ident!("{interface}SingleRecordModule");
        let single_object = format_ident!("{interface}SingleRecordObject");
        let word_module = format_ident!("{interface}WordRecordModule");
        let word_object = format_ident!("{interface}WordRecordObject");
        let key = format!("{single_key}|word-requests@1");
        let params = quote!(pointer: *mut (), method: ::core::primitive::usize, request: ::core::primitive::u64, record: ::traitport::__private::RecordView<'_>);
        let export = quote! {
            const WORD_WIDTHS: [::core::primitive::u8; #count] = [#(#widths),*];
            pub const fn export_word_records<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::Export {
                extern "C" fn widths() -> ::traitport::__private::Slice<'static, ::core::primitive::u8> {
                    ::traitport::__private::Slice::new(&#module::WORD_WIDTHS)
                }
                unsafe extern "C" fn call<T: #interface>(#params) -> ::traitport::__private::CallBuffer {
                    let views = ::core::slice::from_ref(&record);
                    match method { #(#buffered)* _ => ::core::unreachable!("invalid record method index") }
                }
                unsafe extern "C" fn call_scalar<T: #interface>(#params) -> ::core::primitive::u64 {
                    let views = ::core::slice::from_ref(&record);
                    match method { #(#scalars)* _ => ::core::unreachable!("invalid record method index") }
                }
                let table = const { &::traitport::__private::WordRecordTable {
                    base: Self::single_record_table::<T>(), widths,
                    calls: ::traitport::__private::WordRecordCalls { call: call::<T>, call_scalar: call_scalar::<T> },
                }};
                unsafe { ::traitport::__private::Export::new(#key, (table as *const ::traitport::__private::WordRecordTable<#base_table>).cast()) }
            }
        };
        let binding = quote! {
            /// Bind a small fixed-width request and a borrowed record view by value.
            #vis struct #word_module<'lib> { binding: ::traitport::__private::WordRecordBinding<'lib, #single_module<'lib>, #count> }
            #vis struct #word_object<'lib> { binding: ::traitport::__private::WordRecordBinding<'lib, #single_object<'lib>, #count> }
            impl #word_object<'_> {
                fn __traitport_record_pointer(&self) -> *mut () {
                    #single_object::__traitport_record_pointer(::traitport::__private::WordRecordBinding::base(&self.binding))
                }
            }
            impl #interface for #word_object<'_> { #(#proxies)* }
            impl<'lib> #word_module<'lib> {
                pub fn bind(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, ::traitport::BindError> {
                    let (base, provider) = if let ::core::result::Result::Ok(pointer) = ::traitport::Module::resolve(module, #key) {
                        let table = unsafe { &*pointer.cast::<::traitport::__private::WordRecordTable<#base_table>>() };
                        let extended = &table.base;
                        let (record, calls) = { #bind_single };
                        let base = #single_module { binding: unsafe { ::traitport::__private::RecordBinding::new(record, calls) } };
                        let provider = ::core::option::Option::map(calls, |_| {
                            (&table.calls, ::traitport::__private::Slice::as_slice((table.widths)()))
                        });
                        (base, provider)
                    } else { (#single_module::bind(module)?, ::core::option::Option::None) };
                    ::core::result::Result::Ok(Self { binding: unsafe { ::traitport::__private::WordRecordBinding::new(base, &#module::WORD_WIDTHS, provider) } })
                }
                pub fn create(&self) -> #word_object<'lib> {
                    let object = #single_module::create(::traitport::__private::WordRecordBinding::base(&self.binding));
                    #word_object { binding: unsafe { ::traitport::__private::WordRecordBinding::for_object(&self.binding, object) } }
                }
            }
        };
        (export, binding)
    }
}
