//! Generate ordinary trait proxies using a versioned, value-encoded C transport.
mod argument;
mod automatic;
pub mod derive;
mod record;
mod request;
mod text;
mod view;
use argument::Argument;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{parse::Parser, FnArg, ItemTrait, LitInt, LitStr, ReturnType, TraitItem, Type};

pub fn expand(
    args: TokenStream,
    mut item: ItemTrait,
    strategy: crate::Strategy,
    method_count: usize,
) -> syn::Result<TokenStream> {
    let storage = strategy.storage();
    let (bindings, own) = strategy.owned_binding(method_count);
    let (scope_binding, acquire) = strategy.scoped_binding(method_count);
    let mut id = None;
    let mut version = None;
    syn::meta::parser(|meta| {
        if meta.path.is_ident("id") {
            id = Some(meta.value()?.parse::<LitStr>()?.value());
        } else if meta.path.is_ident("version") {
            version = Some(meta.value()?.parse::<LitInt>()?.base10_parse::<u64>()?);
        } else {
            return Err(meta.error("expected id or version"));
        }
        Ok(())
    })
    .parse2(args)?;
    let key = format!(
        "{}@{}|traitport-values-le-v1",
        id.ok_or_else(|| syn::Error::new_spanned(&item.ident, "missing id"))?,
        version.ok_or_else(|| syn::Error::new_spanned(&item.ident, "missing version"))?
    );
    if !item.generics.params.is_empty()
        || item.generics.where_clause.is_some()
        || !item.supertraits.is_empty()
        || item.unsafety.is_some()
    {
        return Err(syn::Error::new_spanned(
            &item.ident,
            "value interfaces require a safe, concrete trait without supertraits",
        ));
    }
    let name = &item.ident;
    let vis = &item.vis;
    let module = format_ident!("{}Module", name);
    let bind = strategy.bind(&module, method_count);
    let object = format_ident!("{}Object", name);
    let scoped = format_ident!("{}ScopeObject", name);
    let scalar_module = format_ident!("{}ScalarModule", name);
    let scalar_object = format_ident!("{}ScalarObject", name);
    let mut payload_methods = view::payload::PayloadMethods::new(method_count);
    let mut forwards = Vec::new();
    let mut automatic = automatic::Methods::default();
    let automatic_key = format!("{key}|automatic@4");
    let addressed_key = format!("{key}|automatic@3");
    let mut dispatchers = automatic::dispatch::Dispatchers::default();
    let mut reply_views = view::ReplyViews::new(&item);
    let mut text_methods = text::TextMethods::default();
    let mut records = record::RecordMethods::default();
    let mut scalar_proxies = Vec::new();
    let mut descriptors = Vec::new();
    let mut proxies = Vec::new();
    let scalar_key = format!("{key}|scalar-returns@1");
    let mut arms = Vec::new();
    let mut scalar_arms = Vec::new();
    for (index, member) in item.items.iter_mut().enumerate() {
        let TraitItem::Fn(method) = member else {
            return Err(syn::Error::new_spanned(
                member,
                "only trait methods are supported",
            ));
        };
        let view_name = reply_views.take_name(&mut method.attrs)?;
        let markers = method
            .sig
            .inputs
            .iter_mut()
            .skip(1)
            .map(record::take_marker)
            .collect::<syn::Result<Vec<_>>>()?;
        let sig = &method.sig;
        if !method.attrs.iter().all(|a| a.path().is_ident("doc"))
            || method.default.is_some()
            || sig.asyncness.is_some()
            || sig.unsafety.is_some()
            || sig.abi.is_some()
            || !sig.generics.params.is_empty()
            || sig.generics.where_clause.is_some()
            || sig.variadic.is_some()
        {
            return Err(syn::Error::new_spanned(
                method,
                "expected an ordinary non-generic method declaration",
            ));
        }
        let Some(FnArg::Receiver(receiver)) = sig.inputs.first() else {
            return Err(syn::Error::new_spanned(
                sig,
                "construct plugins with Module::create; methods require &self or &mut self",
            ));
        };
        if receiver.reference.is_none() || receiver.colon_token.is_some() {
            return Err(syn::Error::new_spanned(
                receiver,
                "expected &self or &mut self",
            ));
        }
        // Proxy argument names are private implementation details. Rename them
        // so business arguments cannot shadow transport locals such as `bytes`.
        let mut proxy_signature = sig.clone();
        for (index, argument) in proxy_signature.inputs.iter_mut().skip(1).enumerate() {
            if let FnArg::Typed(argument) = argument {
                let name = format_ident!("__traitport_argument_{}", index);
                argument.pat = Box::new(syn::parse_quote!(#name));
            }
        }
        let args: Vec<_> = proxy_signature
            .inputs
            .iter()
            .skip(1)
            .zip(markers)
            .map(|(arg, marked)| Argument::parse(arg, marked))
            .collect::<syn::Result<_>>()?;
        let result: Type = match &sig.output {
            ReturnType::Default => syn::parse_quote!(()),
            ReturnType::Type(_, ty) => (**ty).clone(),
        };
        if matches!(result, Type::Reference(_)) {
            return Err(syn::Error::new_spanned(
                &result,
                "return an owned value; borrowed results cannot outlive the call buffer",
            ));
        }
        text_methods.add(index, &proxy_signature, &args, &result, name);
        records.add(index, &proxy_signature, &args, &result, name);
        let method_name = &sig.ident;
        let receiver_tag = if receiver.mutability.is_some() {
            "&mut:"
        } else {
            "&:"
        };
        let descriptions = args.iter().map(|a| &a.descriptor);
        descriptors.push(quote! {
            ::traitport::__private::String::push_str(&mut schema, ::core::concat!(#receiver_tag,::core::stringify!(#method_name),"("));
            #(#descriptions)*
            ::traitport::__private::String::push_str(&mut schema, ")->");
            ::traitport::__private::String::push_str(&mut schema, &<#result as ::traitport::AbiValue>::descriptor());
            ::traitport::__private::String::push(&mut schema, ';');
        });
        let decodes = args.iter().map(|a| &a.decode);
        let passes = args.iter().map(|a| &a.pass);
        let borrow = if receiver.mutability.is_some() {
            quote!(&mut *(pointer as *mut T))
        } else {
            quote!(&*(pointer as *const T))
        };
        let request = request::encode(args.iter());
        let call = quote! {
            #request
            let reply = unsafe { (self.owner.binding.table.call)(self.owner.pointer, #index, ::traitport::__private::Slice::new(&bytes)) };
        };
        let native_call = automatic.add(index, &proxy_signature, &args, &result, name, &module);
        proxies.push(dispatchers.add(
            index,
            &proxy_signature,
            &args,
            &result,
            &module,
            method_count,
            native_call,
        ));
        let names = args.iter().map(|arg| &arg.name);
        let object_borrow = if receiver.mutability.is_some() {
            quote!(&mut self.object)
        } else {
            quote!(&self.object)
        };
        let names: Vec<_> = names.collect();
        let payload_base = if receiver.mutability.is_some() {
            quote!(unsafe { ::traitport::__private::PayloadBinding::base_mut(&mut self.binding) })
        } else {
            quote!(::traitport::__private::PayloadBinding::base(&self.binding))
        };
        forwards.push(quote!(#proxy_signature {
            <#object as #name>::#method_name(#payload_base, #(#names),*)
        }));
        scalar_proxies.push(quote! {
            #proxy_signature {
                if let (::core::option::Option::Some((width, _)), ::core::option::Option::Some(call)) =
                    (<#result as ::traitport::AbiValue>::SCALAR_RETURN, self.call_scalar)
                {
                    #request
                    let word = unsafe { call(self.object.owner.pointer, #index, ::traitport::__private::Slice::new(&bytes)) };
                    return <#result as ::traitport::AbiValue>::decode(&mut &word.to_le_bytes()[..width]);
                }
                <#object as #name>::#method_name(#object_borrow, #(#names),*)
            }
        });
        let invoke = quote! {
            #(#decodes)*
            let result = <T as #name>::#method_name(unsafe { #borrow }, #(#passes),*);
        };
        if let Some(view_name) = view_name {
            let view_sig = reply_views.add(view_name, &proxy_signature, &result, &call);
            payload_methods.add(index, &object, &view_sig, &result, &args, &invoke);
        }
        arms.push(quote!(#index => { #invoke output = ::traitport::__private::CallBuffer::encode_bytes(&result); }));
        scalar_arms
            .push(quote!(#index => { #invoke ::traitport::__private::encode_scalar(&result) }));
    }
    let automatic_items = automatic.generate(&module, name, &automatic_key);
    let shared_dispatch = dispatchers.generate();
    let payloads = payload_methods.generate(name, vis, &key, &forwards);
    let views = reply_views.generate(&object, &scoped);
    let text = text_methods.generate(name, vis, &key);
    let records = records.generate(name, vis, &key, !text.is_empty());
    Ok(quote! {
        #item
        #text
        #records
        #views
        #payloads
        #automatic_items
        #vis struct #module<'lib> {
            binding: #bindings,
        }
        #vis struct #object<'lib> {
            owner: ::traitport::__private::BoundValue<'lib, #method_count, #bindings>,
        }
        // Keep the scope lifetime in the callback signature for all strategies.
        #[allow(dead_code)]
        #vis struct #scoped<'scope, 'lib> {
            owner: ::traitport::__private::BoundValue<'lib, #method_count, #scope_binding>,
            lifetime: ::core::marker::PhantomData<&'scope ()>,
        }
        impl #name for #scoped<'_, '_> { #(#proxies)* }
        impl #name for #object<'_> { #(#proxies)* }
        impl<'lib> #module<'lib> {
            #shared_dispatch
            fn descriptor() -> ::traitport::__private::String {
                let mut schema = ::traitport::__private::String::from(#key);
                #(#descriptors)*
                schema
            }
            pub fn bind(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, ::traitport::BindError> {
                ::core::result::Result::Ok(Self { binding: #bind })
            }
            fn resolve_binding(module: ::traitport::Module<'lib>) -> ::core::result::Result<::traitport::__private::ValueBinding<'lib, #method_count>, ::traitport::BindError> {
                if let ::core::result::Result::Ok(pointer) = module.resolve(#automatic_key) {
                    return Self::from_automatic(unsafe { &*pointer.cast::<::traitport::__private::AutomaticTable>() }, true);
                }
                if let ::core::result::Result::Ok(pointer) = module.resolve(#addressed_key) {
                    return Self::from_automatic(unsafe { &*pointer.cast::<::traitport::__private::AutomaticTable>() }, false);
                }
                if let ::core::result::Result::Ok(pointer) = module.resolve(#scalar_key) {
                    let table = unsafe { &*pointer.cast::<::traitport::__private::ScalarTable>() };
                    return Self::resolve_table(&table.base, ::core::option::Option::Some(table.call_scalar));
                }
                let pointer = module.resolve(#key)?;
                // The transport table is fixed. Compare recursive data and method
                // descriptors before constructing or invoking a user implementation.
                let table = unsafe { &*(pointer as *const ::traitport::__private::ValueTable) };
                Self::resolve_table(table, ::core::option::Option::None)
            }
            fn from_table(table: &'lib ::traitport::__private::ValueTable) -> ::core::result::Result<Self, ::traitport::BindError> {
                let value = Self::resolve_table(table, ::core::option::Option::None)?;
                ::core::result::Result::Ok(Self { binding: ::core::convert::From::from(value) })
            }
            fn resolve_table(table: &'lib ::traitport::__private::ValueTable, call_scalar: ::core::option::Option<::traitport::__private::ScalarCall>) -> ::core::result::Result<::traitport::__private::ValueBinding<'lib, #method_count>, ::traitport::BindError> {
                Self::check_table(table)?;
                ::core::result::Result::Ok(::traitport::__private::ValueBinding {
                    table,
                    native: [::core::option::Option::None; #method_count],
                    automatic: [::core::option::Option::None; #method_count],
                    call_scalar,
                })
            }
            fn check_table(table: &'lib ::traitport::__private::ValueTable) -> ::core::result::Result<(), ::traitport::BindError> {
                let description = (table.describe)();
                if !::traitport::__private::CallBuffer::matches(&description, ::core::primitive::str::as_bytes(&Self::descriptor())) {
                    return ::core::result::Result::Err(::traitport::BindError { expected: #key });
                }
                ::core::result::Result::Ok(())
            }
            pub fn create(&self) -> #object<'lib> {
                // A lightweight object copies the negotiated methods inline.
                // Every policy lets an object outlive its module binding.
                #object { owner: unsafe { ::traitport::__private::BoundValue::new(#own) } }
            }
            /// Create a fresh object for the callback and destroy it before returning.
            /// With automatic binding, the object borrows this module's method table.
            #[inline]
            pub fn with_object<R>(&self, run: impl ::core::ops::FnOnce(&mut #scoped<'_, 'lib>) -> R) -> R {
                // The owner uses the validated factory and its matching destructor.
                // Keeping it on the stack also releases the state during host unwind.
                let mut object = #scoped {
                    owner: unsafe { ::traitport::__private::BoundValue::new(#acquire) },
                    lifetime: ::core::marker::PhantomData,
                };
                run(&mut object)
            }
            /// Publish only the original encoded transport for legacy consumers.
            pub const fn export_legacy<T: #name + ::core::default::Default + 'static>() -> ::traitport::__private::Export {
                let table = const { &Self::value_table::<T>() };
                unsafe { ::traitport::__private::Export::new(#key, (table as *const ::traitport::__private::ValueTable).cast()) }
            }
            /// Export the value table with its optional scalar return entry.
            pub const fn export_scalar<T: #name + ::core::default::Default + 'static>() -> ::traitport::__private::Export {
                let table = const { &Self::scalar_table::<T>() };
                unsafe { ::traitport::__private::Export::new(#scalar_key, (table as *const ::traitport::__private::ScalarTable).cast()) }
            }
            const fn scalar_table<T: #name + ::core::default::Default + 'static>() -> ::traitport::__private::ScalarTable {
                unsafe extern "C" fn call<T: #name>(pointer: *mut (), method: ::core::primitive::usize, bytes: ::traitport::__private::Slice<'_, ::core::primitive::u8>) -> ::core::primitive::u64 {
                    let mut input = bytes.as_slice();
                    match method { #(#scalar_arms)* _ => unreachable!("invalid generated method index") }
                }
                ::traitport::__private::ScalarTable { base: Self::value_table::<T>(), call_scalar: call::<T> }
            }
            const fn value_table<T: #name + ::core::default::Default + 'static>() -> ::traitport::__private::ValueTable {
                extern "C" fn describe() -> ::traitport::__private::CallBuffer {
                    ::traitport::__private::CallBuffer::new(::traitport::__private::String::into_bytes(#module::descriptor()))
                }
                extern "C" fn create<T: #name + ::core::default::Default>() -> *mut () {
                    <#storage as ::traitport::__private::HeapStorage<T>>::store(<T as ::core::default::Default>::default()).cast()
                }
                unsafe extern "C" fn destroy<T>(pointer: *mut ()) {
                    unsafe { <#storage as ::traitport::__private::HeapStorage<T>>::destroy(pointer.cast()) };
                }
                unsafe extern "C" fn call<T: #name>(pointer: *mut (), method: ::core::primitive::usize, bytes: ::traitport::__private::Slice<'_, ::core::primitive::u8>) -> ::traitport::__private::CallBuffer {
                    let mut input = bytes.as_slice();
                    let output;
                    match method { #(#arms)* _ => unreachable!("invalid generated method index") }
                    ::traitport::__private::CallBuffer::new(output)
                }
                ::traitport::__private::ValueTable {
                    describe, create: create::<T>, destroy: destroy::<T>, call: call::<T>,
                }
            }
        }
        /// Value binding that can receive fixed-width scalar results directly.
        #vis struct #scalar_module<'lib> {
            base: #module<'lib>,
            call_scalar: ::core::option::Option<::traitport::__private::ScalarCall>,
        }
        #vis struct #scalar_object<'lib> {
            object: #object<'lib>,
            call_scalar: ::core::option::Option<::traitport::__private::ScalarCall>,
        }
        impl #name for #scalar_object<'_> { #(#scalar_proxies)* }
        impl<'lib> #scalar_module<'lib> {
            pub fn bind(module: ::traitport::Module<'lib>) -> ::core::result::Result<Self, ::traitport::BindError> {
                if let ::core::result::Result::Ok(pointer) = module.resolve(#scalar_key) {
                    // The separate descriptor identifies the extended table. Check its
                    // recursive value contract before using its factory or either call entry.
                    let table = unsafe { &*pointer.cast::<::traitport::__private::ScalarTable>() };
                    Self::from_table(table)
                } else {
                    ::core::result::Result::Ok(Self { base: #module::bind(module)?, call_scalar: ::core::option::Option::None })
                }
            }
            fn from_table(table: &'lib ::traitport::__private::ScalarTable) -> ::core::result::Result<Self, ::traitport::BindError> {
                let base = #module::from_table(&table.base)?;
                ::core::result::Result::Ok(Self { base, call_scalar: ::core::option::Option::Some(table.call_scalar) })
            }
            pub fn create(&self) -> #scalar_object<'lib> {
                #scalar_object { object: #module::create(&self.base), call_scalar: self.call_scalar }
            }
        }
    })
}
