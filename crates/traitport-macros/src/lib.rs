//! Generate native bindings from a closed Rust interface grammar.

use proc_macro::TokenStream;
use syn::{parse_macro_input, ItemTrait};

mod buffered;
mod generate;
mod heap;
mod model;
mod packed;
mod transient;
mod value;

// Each expansion owns its policy. In particular, no feature of the proc-macro
// crate or global state can change a neighbouring interface.
#[derive(Clone, Copy)]
enum Strategy {
    Standard,
    Lightweight,
}

impl Strategy {
    // The interface macro consumes the attribute after cfg_attr expansion.
    // Keep an omitted strategy distinct from an explicit "std".
    fn take(item: &mut ItemTrait) -> syn::Result<Option<Self>> {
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
            _ => Err(syn::Error::new_spanned(
                name,
                "expected \"std\" or \"lightweight\"",
            )),
        }
    }

    fn storage(self) -> proc_macro2::TokenStream {
        match self {
            Self::Standard => quote::quote!(::traitport::__private::Boxed),
            Self::Lightweight => quote::quote!(::traitport::__private::Lightweight),
        }
    }

    fn bindings(self) -> proc_macro2::TokenStream {
        match self {
            Self::Standard => quote::quote!(::traitport::__private::ValueBindings),
            Self::Lightweight => quote::quote!(::traitport::__private::ValueBinding),
        }
    }
}

// Apply the same build-time policy to the runtime crate's optional destructor.
#[doc(hidden)]
#[proc_macro_attribute]
pub fn storage_destructor_layout(_args: TokenStream, item: TokenStream) -> TokenStream {
    heap::storage_destructor_layout(item.into()).into()
}

/// Generate a module binding and owned strategy object from a Rust trait.
///
/// A method-only trait generates an object implementing that trait. Its provider
/// implements Default, and Module::create constructs it in the plugin. Arguments
/// may be `AbiValue` values or shared borrows, including `&str` and `&[T]`. Matching
/// native contracts lend or move them directly.
/// Other representations use their codecs. Results are returned by value.
///
/// A trait with one factory returning Self uses native scalar entries. It accepts
/// integers up to 64 bits, usize, isize, f32, f64 and bool. Arguments also accept
/// scalar slices, mutable scalar slices, borrowed fixed arrays, TextVisitor and ByteVisitor.
/// Array lengths are integer literals, including zero. Use elided borrow lifetimes.
/// The native interface ID is nonempty ASCII letters, digits, '.', '_' or '-',
/// and its version is a u32. These identify the contract together with the ordered
/// method names, receivers, argument types and results.
///
/// Instance methods take &self or &mut self. Methods have no generics, async or
/// explicit ABI. Traits have no supertraits. A scoped native trait declares one
/// lifetime for factory callbacks or StateRegion and implements its generated
/// InterfaceProvider trait to select the concrete object for each lifetime.
///
/// # Batch and fold calls
///
/// Add `batch` or `fold` to the native interface attribute and the same option to
/// `traitport::export!`. Bind InterfaceBatchModule or InterfaceFoldModule on the host.
/// Batch methods take one input slice per scalar argument and an output slice for
/// a scalar result. Lengths must match. A method with no arguments or result takes
/// a call count. Rows execute in order on one object, and an empty batch makes no
/// calls. Methods with borrowed arguments keep their ordinary signatures.
///
/// Fold applies to two-scalar methods whose result type matches the first argument.
/// It takes an initial accumulator and an event slice, invoking the method once per
/// event in order. An empty slice returns the initial value. Both bindings can run
/// the same sequence through ordinary entries when the provider lacks a bulk entry.
///
/// # Provider operations
///
/// Mark an additional native method with `#[operation(version = 1)]`. It may have
/// a default body that calls ordinary methods. The provider implements the generated
/// InterfaceOperations trait and exports with `operations`. The host binds
/// InterfaceOperationsModule and calls both kinds of method on the same object.
/// A declaration without a body requires a provider implementation. Increment its
/// version when its behavioral contract changes. The full operation group must match.
#[proc_macro_attribute]
pub fn interface(args: TokenStream, item: TokenStream) -> TokenStream {
    expand_interface(args.into(), parse_macro_input!(item as ItemTrait))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand_interface(
    args: proc_macro2::TokenStream,
    mut item: ItemTrait,
) -> syn::Result<proc_macro2::TokenStream> {
    let strategy = Strategy::take(&mut item)?.unwrap_or(Strategy::Standard);
    let has_factory = item.items.iter().any(
        |member| matches!(member, syn::TraitItem::Fn(method) if method.sig.receiver().is_none()),
    );
    if has_factory {
        model::Contract::parse(args, item, strategy).map(generate::interface)
    } else {
        value::expand(args, item, strategy)
    }
}

/// Encode a concrete record by its fields, independent of Rust memory layout.
#[proc_macro_derive(AbiValue)]
pub fn abi_value(item: TokenStream) -> TokenStream {
    value::derive::expand(parse_macro_input!(item as syn::DeriveInput))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derive field-based encoding and the native layout for call-scoped record slices.
#[proc_macro_derive(AbiRecord)]
pub fn abi_record(item: TokenStream) -> TokenStream {
    value::derive::record(parse_macro_input!(item as syn::DeriveInput))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Derive a stable owning record with automatic native calls and encoded fallback.
/// Use repr(C) and TraitPort data containers for movable strings and vectors.
/// A record receives native capability only when every field supports it.
/// Custom record destructors are rejected, including on empty or Copy-only records.
#[proc_macro_derive(AbiOwned)]
pub fn abi_owned(item: TokenStream) -> TokenStream {
    value::derive::owned(parse_macro_input!(item as syn::DeriveInput))
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
