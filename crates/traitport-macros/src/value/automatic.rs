//! Generate native argument transfer and negotiate it through ordinary bindings.
use super::Argument;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{FnArg, Signature, Type};

#[derive(Default)]
pub struct Methods {
    descriptors: Vec<TokenStream>,
    adapters: Vec<TokenStream>,
    entries: Vec<TokenStream>,
    bindings: Vec<TokenStream>,
}

impl Methods {
    pub fn storage_type(&self) -> TokenStream {
        let count = self.bindings.len();
        let array = quote!([::core::option::Option<::traitport::__private::MethodBinding>; #count]);
        // Copying one entry avoids an allocation and atomic reference counts for
        // small interfaces. Larger interfaces share their method array. This is
        // chosen during macro expansion, independently of runtime value sizes.
        if count <= 1 {
            array
        } else {
            quote!(::traitport::__private::MethodBindings<#count>)
        }
    }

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
        let describe_entry = format_ident!("__traitport_native_describe_{}", index);
        let mut description = Vec::new();
        let mut capable = Vec::new();
        let mut prepare = Vec::new();
        let mut addresses = Vec::new();
        let mut decode = Vec::new();
        let mut passes = Vec::new();
        let mut sources = Vec::new();
        let mut pointer_types = Vec::new();
        for (i, (input, argument)) in sig.inputs.iter().skip(1).zip(args).enumerate() {
            let FnArg::Typed(input) = input else {
                unreachable!()
            };
            let name = &argument.name;
            let ty = &input.ty;
            // Each wire value has its own address in the generated C signature.
            let source = format_ident!("__traitport_source_{}", i);
            sources.push(source.clone());
            pointer_types.push(quote!(*mut ()));
            match &**ty {
                Type::Reference(reference) => match &*reference.elem {
                    Type::Path(path) if path.path.is_ident("str") => {
                        description.push(quote!(schema.push_str("utf8-borrow-v1;");));
                        prepare
                            .push(quote!(let #name = ::traitport::__private::Utf8View::new(#name);));
                        addresses.push(quote!((& #name as *const ::traitport::__private::Utf8View<'_>).cast_mut().cast()));
                        decode.push(quote!(let #name = unsafe { &*#source.cast::<::traitport::__private::Utf8View<'_>>() }.as_str();));
                    }
                    Type::Slice(slice) => {
                        let element = &slice.elem;
                        description.push(quote! {
                            schema.push_str("slice-borrow-v1:");
                            ::traitport::__private::native_field::<#element>(&mut schema)?;
                        });
                        capable.push(quote!(<#element as ::traitport::AbiValue>::NATIVE.is_some()));
                        prepare.push(quote!(let #name = ::traitport::__private::Slice::new(#name);));
                        addresses.push(quote!((& #name as *const ::traitport::__private::Slice<'_, #element>).cast_mut().cast()));
                        decode.push(quote!(let #name = unsafe { &*#source.cast::<::traitport::__private::Slice<'_, #element>>() }.as_slice();));
                    }
                    ty => {
                        description.push(quote! {
                            schema.push_str("borrow:");
                            ::traitport::__private::native_field::<#ty>(&mut schema)?;
                        });
                        capable.push(quote!(<#ty as ::traitport::AbiValue>::NATIVE.is_some()));
                        addresses.push(quote!((#name as *const #ty).cast_mut().cast()));
                        decode.push(quote!(let #name = unsafe { &*#source.cast::<#ty>() };));
                    }
                },
                _ => {
                    description.push(quote! {
                        schema.push_str("owned:");
                        ::traitport::__private::native_field::<#ty>(&mut schema)?;
                    });
                    capable.push(quote!(<#ty as ::traitport::AbiValue>::NATIVE.is_some()));
                    // The provider consumes this value exactly once. The caller must not drop it again.
                    prepare.push(quote!(let mut #name = ::core::mem::ManuallyDrop::new(#name);));
                    addresses.push(quote!((&mut *#name as *mut #ty).cast()));
                    decode.push(quote!(let #name = unsafe { #source.cast::<#ty>().read() };));
                }
            }
            passes.push(quote!(#name));
        }
        self.descriptors.push(quote! {
            fn #describe() -> ::core::option::Option<::traitport::__private::String> {
                let mut schema = ::traitport::__private::String::from("native-method-v2;");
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
        let encoded_passes = args.iter().map(|arg| &arg.pass);
        self.adapters.push(quote! {
            unsafe extern "C" fn #adapter<T: #interface>(pointer: *mut (), #(#sources: #pointer_types,)* output: *mut (), mode: ::traitport::__private::ReplyMode) -> u64 {
                #(#decode)*
                let result = <T as #interface>::#method(unsafe { #receiver }, #(#passes),*);
                unsafe { ::traitport::__private::send_reply(result, output, mode) }
            }
            unsafe extern "C" fn #encoded_adapter<T: #interface>(pointer: *mut (), bytes: ::traitport::__private::Slice<'_, u8>, output: *mut (), mode: ::traitport::__private::ReplyMode) -> u64 {
                let mut input = bytes.as_slice();
                #(#decodes)*
                let result = <T as #interface>::#method(unsafe { #receiver }, #(#encoded_passes),*);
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
                    // Store the entry without its method-specific prototype. Binding
                    // checks the complete argument contract before restoring that type.
                    ::core::option::Option::Some(unsafe {
                        ::core::mem::transmute::<
                            unsafe extern "C" fn(*mut (), #(#pointer_types,)* *mut (), ::traitport::__private::ReplyMode) -> u64,
                            unsafe extern "C" fn(),
                        >(#module::#adapter::<T>)
                    })
                } else { ::core::option::Option::None },
                encoded: #module::#encoded_adapter::<T>,
            }
        });
        self.bindings.push(
            quote!(methods.get(#index).map(|entry| entry.bind::<#result>(Self::#describe()))),
        );
        let request = super::request::encode(args.iter());
        quote! {
            if let ::core::option::Option::Some(binding) = self.automatic[#index] {
                if let ::core::option::Option::Some(call) = binding.native {
                    #(#prepare)*
                    // The matched interface and native descriptors establish this C
                    // prototype, including argument order, borrows and moved values.
                    let call = unsafe { ::core::mem::transmute::<
                        unsafe extern "C" fn(),
                        unsafe extern "C" fn(*mut (), #(#pointer_types,)* *mut (), ::traitport::__private::ReplyMode) -> u64,
                    >(call) };
                    return unsafe { binding.receive::<#result>(|output, mode| {
                        call(self.owner.pointer, #(#addresses,)* output, mode)
                    }) };
                }
                #request
                return unsafe { binding.receive::<#result>(|output, mode| {
                    (binding.encoded)(self.owner.pointer, ::traitport::__private::Slice::new(&bytes), output, mode)
                }) };
            }
        }
    }

    pub fn generate(&self, module: &syn::Ident, interface: &syn::Ident, key: &str) -> TokenStream {
        let Self {
            descriptors,
            adapters,
            entries,
            bindings,
        } = self;
        quote! {
            impl<'lib> #module<'lib> {
                #(#descriptors)*
                #(#adapters)*
                fn from_automatic(table: &'lib ::traitport::__private::AutomaticTable) -> ::core::result::Result<Self, ::traitport::BindError> {
                    Self::check_table(&table.base.base)?;
                    let methods = (table.methods)().as_slice();
                    // Match once per binding and share the immutable result with
                    // its objects. No host allocation crosses the plugin ABI.
                    ::core::result::Result::Ok(Self {
                        table: &table.base.base,
                        automatic: ::core::convert::From::from([#(#bindings),*]),
                        call_scalar: ::core::option::Option::Some(table.base.call_scalar),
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
                /// Publish both the automatic transport and the original value transport.
                #[doc(hidden)]
                pub const fn exports<T: #interface + ::core::default::Default + 'static>() -> &'static [::traitport::__private::Export] {
                    const { &[Self::export::<T>(), Self::export_legacy::<T>()] }
                }
            }
        }
    }
}
