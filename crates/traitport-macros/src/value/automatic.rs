//! Generate versioned native entries and negotiate argument and result contracts.
pub mod dispatch;
mod wire;
use super::Argument;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Signature, Type};
use wire::Wire;

#[derive(Default)]
pub struct Methods {
    descriptors: Vec<TokenStream>,
    adapters: Vec<TokenStream>,
    entries: Vec<TokenStream>,
    bindings: Vec<TokenStream>,
}

impl Methods {
    pub fn add(
        &mut self,
        index: usize,
        sig: &Signature,
        args: &[Argument],
        result: &Type,
        interface: &syn::Ident,
        module: &syn::Ident,
    ) -> TokenStream {
        let encoded_adapter = format_ident!("__traitport_encoded_call_{}", index);
        let describe_result = format_ident!("__traitport_result_{}", index);
        let describe = format_ident!("__traitport_native_descriptor_{}", index);
        let adapter = format_ident!("__traitport_native_call_{}", index);
        let inline_adapter = format_ident!("__traitport_inline_call_{}", index);
        let word_adapter = format_ident!("__traitport_word_call_{}", index);
        let describe_entry = format_ident!("__traitport_native_describe_{}", index);
        let wire = Wire::new(sig, args);
        let Wire {
            types,
            sources,
            names,
            decode,
            description,
            capable,
            ..
        } = &wire;
        self.descriptors.push(quote! {
            fn #describe() -> ::core::option::Option<::traitport::__private::String> {
                let mut schema = ::traitport::__private::String::from("native-method-v3;");
                // Return capability changes the C prototype, so it participates in
                // native negotiation even when canonical result codecs agree.
                if <#result as ::traitport::AbiValue>::SCALAR_RETURN.is_some() {
                    schema.push_str("word-reply;");
                } else if <#result as ::traitport::AbiValue>::INLINE_RETURN.is_some() {
                    ::traitport::__private::InlineReply::describe::<#result>(&mut schema);
                } else {
                    schema.push_str("adapted-reply;");
                }
                #(#description)*
                ::core::option::Option::Some(schema)
            }
            extern "C" fn #describe_result() -> ::traitport::__private::CallBuffer {
                let description = <#result as ::traitport::AbiValue>::NATIVE.map(|native| native.descriptor()).unwrap_or_default();
                ::traitport::__private::CallBuffer::new(description.into_bytes())
            }
            extern "C" fn #describe_entry() -> ::traitport::__private::CallBuffer {
                ::traitport::__private::CallBuffer::new(Self::#describe().unwrap_or_default().into_bytes())
            }
        });
        let method = &sig.ident;
        let receiver = if sig.receiver().unwrap().mutability.is_some() {
            quote!(&mut *pointer.cast::<T>())
        } else {
            quote!(&*pointer.cast::<T>())
        };
        let decodes = args.iter().map(|arg| &arg.decode);
        let passes = args.iter().map(|arg| &arg.pass);
        self.adapters.push(quote! {
            unsafe extern "C" fn #word_adapter<T: #interface>(pointer: *mut (), #(#sources: #types,)*) -> ::core::primitive::u64 {
                #(#decode)*
                let result = <T as #interface>::#method(unsafe { #receiver }, #(#names),*);
                ::traitport::__private::encode_scalar(&result)
            }
            unsafe extern "C" fn #inline_adapter<T: #interface>(pointer: *mut (), #(#sources: #types,)*) -> ::traitport::__private::InlineReply {
                #(#decode)*
                let result = <T as #interface>::#method(unsafe { #receiver }, #(#names),*);
                ::traitport::__private::InlineReply::encode(&result)
            }
            unsafe extern "C" fn #adapter<T: #interface>(pointer: *mut (), #(#sources: #types,)* output: *mut (), mode: ::traitport::__private::ReplyMode) -> ::core::primitive::u64 {
                #(#decode)*
                let result = <T as #interface>::#method(unsafe { #receiver }, #(#names),*);
                unsafe { ::traitport::__private::send_reply(result, output, mode) }
            }
            unsafe extern "C" fn #encoded_adapter<T: #interface>(pointer: *mut (), bytes: ::traitport::__private::Slice<'_, u8>, output: *mut (), mode: ::traitport::__private::ReplyMode) -> ::core::primitive::u64 {
                let mut input = bytes.as_slice();
                #(#decodes)*
                let result = <T as #interface>::#method(unsafe { #receiver }, #(#passes),*);
                unsafe { ::traitport::__private::send_reply(result, output, mode) }
            }
        });
        self.entries.push(quote! {
            ::traitport::__private::AutomaticMethod {
                arguments: #module::#describe_entry,
                result: if <#result as ::traitport::AbiValue>::NATIVE.is_some() {
                    ::core::option::Option::Some(#module::#describe_result)
                } else { ::core::option::Option::None },
                native: if true #(&& #capable)* {
                    ::core::option::Option::Some(if <#result as ::traitport::AbiValue>::SCALAR_RETURN.is_some() {
                        unsafe { ::core::mem::transmute::<
                            unsafe extern "C" fn(*mut (), #(#types,)*) -> ::core::primitive::u64,
                            unsafe extern "C" fn(),
                        >(#module::#word_adapter::<T>) }
                    } else if <#result as ::traitport::AbiValue>::INLINE_RETURN.is_some() {
                        unsafe { ::core::mem::transmute::<
                            unsafe extern "C" fn(*mut (), #(#types,)*) -> ::traitport::__private::InlineReply,
                            unsafe extern "C" fn(),
                        >(#module::#inline_adapter::<T>) }
                    } else {
                        unsafe { ::core::mem::transmute::<
                            unsafe extern "C" fn(*mut (), #(#types,)* *mut (), ::traitport::__private::ReplyMode) -> ::core::primitive::u64,
                            unsafe extern "C" fn(),
                        >(#module::#adapter::<T>) }
                    })
                } else { ::core::option::Option::None },
                encoded: #module::#encoded_adapter::<T>,
            }
        });
        self.bindings.push(quote! {
            methods.get(#index).map(|entry| entry.bind::<#result>(if direct { Self::#describe() } else { None }, &mut native[#index]))
        });
        wire.call(result)
    }

    pub fn generate(&self, module: &syn::Ident, interface: &syn::Ident, key: &str) -> TokenStream {
        let Self {
            descriptors,
            adapters,
            entries,
            bindings,
        } = self;
        let count = bindings.len();
        quote! {
            impl<'lib> #module<'lib> {
                #(#descriptors)*
                #(#adapters)*
                fn from_automatic(table: &'lib ::traitport::__private::AutomaticTable, direct: bool) -> ::core::result::Result<Self, ::traitport::BindError> {
                    Self::check_table(&table.base.base)?;
                    let methods = (table.methods)().as_slice();
                    // Version 3 uses its existing encoded argument entry. Only version
                    // 4's complete native descriptor authorizes the new C prototypes.
                    let mut native = [::core::option::Option::None; #count];
                    let automatic = [#(#bindings),*];
                    ::core::result::Result::Ok(Self {
                        binding: ::core::convert::From::from(::traitport::__private::ValueBinding {
                            table: &table.base.base,
                            native,
                            automatic,
                            call_scalar: ::core::option::Option::Some(table.base.call_scalar),
                        }),
                    })
                }
                const fn automatic_table<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::AutomaticTable {
                    fn methods<T: #interface + ::core::default::Default + 'static>() -> &'static [::traitport::__private::AutomaticMethod] {
                        const { &[#(#entries),*] }
                    }
                    extern "C" fn directory<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::Slice<'static, ::traitport::__private::AutomaticMethod> {
                        ::traitport::__private::Slice::new(methods::<T>())
                    }
                    ::traitport::__private::AutomaticTable { base: Self::scalar_table::<T>(), methods: directory::<T> }
                }
                pub const fn export<T: #interface + ::core::default::Default + 'static>() -> ::traitport::__private::Export {
                    let table = const { &Self::automatic_table::<T>() };
                    unsafe { ::traitport::__private::Export::new(#key, (table as *const ::traitport::__private::AutomaticTable).cast()) }
                }
                /// Publish native, scalar-codec and original value entries for compatible consumers.
                #[doc(hidden)]
                pub const fn exports<T: #interface + ::core::default::Default + 'static>() -> &'static [::traitport::__private::Export] {
                    const { &[Self::export::<T>(), Self::export_scalar::<T>(), Self::export_legacy::<T>()] }
                }
            }
        }
    }
}
