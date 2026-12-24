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

fn attribute_index(item: &ItemTrait, name: &str) -> Option<usize> {
    item.attrs.iter().position(|attr| {
        let path = attr.path();
        path.is_ident(name)
            || (path.segments.len() == 2
                && path.segments[0].ident == "traitport"
                && path.segments[1].ident == name)
    })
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
    let mut item = parse_macro_input!(item as ItemTrait);
    // Attribute expansion is ordered. Consume a modifier written below interface
    // here, before generating the trait and its adapters.
    let strategy = if let Some(index) = attribute_index(&item, "lightweight") {
        let attr = item.attrs.remove(index);
        if let Err(error) = attr.meta.require_path_only() {
            return error.into_compile_error().into();
        }
        Strategy::Lightweight
    } else {
        Strategy::Standard
    };
    expand_interface(args.into(), item, strategy)
}

// When cfg_attr places lightweight first, the interface attribute still holds
// the contract. Use the same expansion as the reverse attribute order.
#[proc_macro_attribute]
pub fn lightweight(args: TokenStream, item: TokenStream) -> TokenStream {
    parse_macro_input!(args as syn::parse::Nothing);
    let mut item = parse_macro_input!(item as ItemTrait);
    let Some(index) = attribute_index(&item, "interface") else {
        return syn::Error::new_spanned(item.ident, "expected #[traitport::interface(...)]")
            .into_compile_error()
            .into();
    };
    let attribute = item.attrs.remove(index);
    match attribute.meta.require_list() {
        Ok(list) => expand_interface(list.tokens.clone(), item, Strategy::Lightweight),
        Err(error) => error.into_compile_error().into(),
    }
}

fn expand_interface(
    args: proc_macro2::TokenStream,
    item: ItemTrait,
    strategy: Strategy,
) -> TokenStream {
    let has_factory = item.items.iter().any(
        |member| matches!(member, syn::TraitItem::Fn(method) if method.sig.receiver().is_none()),
    );
    if !has_factory {
        return value::expand(args, item, strategy)
            .unwrap_or_else(syn::Error::into_compile_error)
            .into();
    }
    model::Contract::parse(args, item, strategy)
        .map(generate::interface)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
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
