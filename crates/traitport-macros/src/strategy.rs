//! Resolve one interface's host binding and provider storage at macro expansion.
use proc_macro2::TokenStream;
use quote::quote;
use syn::{ItemTrait, TraitItem};

#[derive(Clone, Copy)]
pub(super) enum RequestedStrategy {
    Standard,
    Lightweight,
    Auto,
}

impl RequestedStrategy {
    // The interface macro consumes the attribute after cfg_attr expansion.
    // Keep an omitted strategy distinct from an explicit "std".
    pub(super) fn take(item: &mut ItemTrait) -> syn::Result<Option<Self>> {
        let Some(index) = item.attrs.iter().position(|attr| {
            let path = &attr.path().segments;
            path.len() == 2 && path[0].ident == "traitport" && path[1].ident == "binding_strategy"
        }) else {
            return Ok(None);
        };
        let attr = item.attrs.remove(index);
        let value = &attr.meta.require_name_value()?.value;
        let syn::Expr::Lit(syn::ExprLit {
            lit: syn::Lit::Str(name),
            ..
        }) = value
        else {
            return Err(syn::Error::new_spanned(value, "expected a string literal"));
        };
        match name.value().as_str() {
            "std" => Ok(Some(Self::Standard)),
            "lightweight" => Ok(Some(Self::Lightweight)),
            "auto" => Ok(Some(Self::Auto)),
            _ => Err(syn::Error::new_spanned(
                name,
                "expected \"std\", \"lightweight\" or \"auto\"",
            )),
        }
    }
}

// A native factory uses a table directly. A value interface generates two
// creation paths with different guarantees about the module's lifetime.
#[derive(Clone, Copy)]
pub(super) enum BindingFacts {
    NativeFactory,
    Value { method_count: usize },
}

#[derive(Clone, Copy)]
enum Ownership {
    Independent,
    Scoped,
}

impl BindingFacts {
    // The first conclusive rule wins for each creation path at macro expansion.
    const AUTO_RULES: &[fn(Self, Ownership) -> Option<HostBinding>] =
        &[Self::native_factory, Self::scoped_value, Self::image_value];

    pub(super) fn collect(item: &ItemTrait) -> Self {
        if item.items.iter().any(
            |member| matches!(member, TraitItem::Fn(method) if method.sig.receiver().is_none()),
        ) {
            Self::NativeFactory
        } else {
            Self::Value {
                method_count: item.items.len(),
            }
        }
    }

    fn native_factory(self, _: Ownership) -> Option<HostBinding> {
        matches!(self, Self::NativeFactory).then_some(HostBinding::Standard)
    }

    fn scoped_value(self, ownership: Ownership) -> Option<HostBinding> {
        // The callback finishes before the binding can be moved or dropped.
        matches!((self, ownership), (Self::Value { .. }, Ownership::Scoped))
            .then_some(HostBinding::Borrowed(BorrowFrom::Factory))
    }

    fn image_value(self, ownership: Ownership) -> Option<HostBinding> {
        // Independent objects may outlive the factory. The loader can lend
        // the negotiated metadata for the longer lifetime of its image.
        matches!(
            (self, ownership),
            (Self::Value { .. }, Ownership::Independent)
        )
        .then_some(HostBinding::Borrowed(BorrowFrom::Library))
    }

    fn infer(self, ownership: Ownership) -> HostBinding {
        // Method count cannot tell us how many independent objects will coexist.
        Self::AUTO_RULES
            .iter()
            .find_map(|rule| rule(self, ownership))
            .unwrap_or(HostBinding::Standard)
    }

    pub(super) fn resolve(self, request: Option<RequestedStrategy>) -> Strategy {
        match request.unwrap_or(RequestedStrategy::Standard) {
            RequestedStrategy::Standard => Strategy::STANDARD,
            RequestedStrategy::Lightweight => Strategy::LIGHTWEIGHT,
            RequestedStrategy::Auto => Strategy {
                owned: self.infer(Ownership::Independent),
                scoped: self.infer(Ownership::Scoped),
                provider: ProviderStorage::Boxed,
            },
        }
    }
}

#[derive(Clone, Copy)]
enum HostBinding {
    Standard,
    Inline,
    Borrowed(BorrowFrom),
}

#[derive(Clone, Copy)]
enum BorrowFrom {
    Library,
    Factory,
}

impl HostBinding {
    fn binding_type(self, methods: usize) -> TokenStream {
        match self {
            Self::Standard => quote!(::traitport::__private::ValueBindings<'lib, #methods>),
            Self::Inline => quote!(::traitport::__private::ValueBinding<'lib, #methods>),
            Self::Borrowed(BorrowFrom::Library) => {
                quote!(::traitport::__private::ImageBinding<'lib, #methods>)
            }
            Self::Borrowed(BorrowFrom::Factory) => {
                quote!(&'scope ::traitport::__private::ValueBinding<'lib, #methods>)
            }
        }
    }

    fn acquire(self) -> TokenStream {
        match self {
            Self::Standard | Self::Inline | Self::Borrowed(BorrowFrom::Library) => {
                quote!(::core::clone::Clone::clone(&self.binding))
            }
            Self::Borrowed(BorrowFrom::Factory) => {
                quote!(::core::borrow::Borrow::borrow(&self.binding))
            }
        }
    }
}

#[derive(Clone, Copy)]
enum ProviderStorage {
    Boxed,
    Lightweight,
}

// Host layout and provider allocation are independent compile-time choices.
#[derive(Clone, Copy)]
pub(crate) struct Strategy {
    owned: HostBinding,
    scoped: HostBinding,
    provider: ProviderStorage,
}

impl Strategy {
    const STANDARD: Self = Self {
        owned: HostBinding::Standard,
        scoped: HostBinding::Standard,
        provider: ProviderStorage::Boxed,
    };
    const LIGHTWEIGHT: Self = Self {
        owned: HostBinding::Inline,
        scoped: HostBinding::Inline,
        provider: ProviderStorage::Lightweight,
    };

    pub(crate) fn storage(self) -> TokenStream {
        match self.provider {
            ProviderStorage::Boxed => quote!(::traitport::__private::Boxed),
            ProviderStorage::Lightweight => quote!(::traitport::__private::Lightweight),
        }
    }

    pub(crate) fn bind(self, module: &syn::Ident, methods: usize) -> TokenStream {
        match self.owned {
            HostBinding::Borrowed(BorrowFrom::Library) => quote! {
                // The nominal module identifies this interface and the resolver
                // obtains every table from the very same image.
                unsafe { module.bind_image::<#module<'static>,#methods>(|| Self::resolve_binding(module))? }
            },
            _ => quote! { ::core::convert::From::from(Self::resolve_binding(module)?) },
        }
    }

    pub(crate) fn owned_binding(self, methods: usize) -> (TokenStream, TokenStream) {
        (self.owned.binding_type(methods), self.owned.acquire())
    }

    pub(crate) fn scoped_binding(self, methods: usize) -> (TokenStream, TokenStream) {
        (self.scoped.binding_type(methods), self.scoped.acquire())
    }
}
