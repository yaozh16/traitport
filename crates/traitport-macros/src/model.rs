//! Parse only types and receivers with a specified revision 1 representation.

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::{
    parse::Parser, Attribute, Error, FnArg, Ident, ItemTrait, LitInt, LitStr, Pat, Result,
    ReturnType, TraitItem, TraitItemFn, Type, Visibility,
};

pub struct Contract {
    pub strategy: crate::Strategy,
    pub scoped: bool,
    pub batch: bool,
    pub fold: bool,
    pub u64_state: bool,
    pub docs: Vec<Attribute>,
    pub visibility: Visibility,
    pub name: Ident,
    pub methods: Vec<Method>,
    pub operations: Vec<Operation>,
    // The native descriptor starts with id@version and appends methods in declaration
    // order. Optional table forms append their own versioned suffix to this contract.
    pub schema: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Receiver {
    Factory,
    Shared,
    Exclusive,
}

pub struct Method {
    pub docs: Vec<Attribute>,
    pub name: Ident,
    pub receiver: Receiver,
    pub args: Vec<(Ident, Value)>,
    pub result: Option<Ident>,
}

pub struct Operation {
    pub declaration: TraitItemFn,
    pub method: Method,
    pub version: u32,
}

pub enum Value {
    Scalar(Ident),
    Slice(Ident),
    MutSlice(Ident),
    Array(Ident, usize),
    TextVisitor,
    ByteVisitor,
    Callback,
    PairCallback,
    StateRegion,
}

fn error(at: impl ToTokens, message: &str) -> Error {
    Error::new_spanned(at, message)
}

fn docs_only(attrs: &[Attribute]) -> Result<()> {
    if let Some(attr) = attrs.iter().find(|attr| !attr.path().is_ident("doc")) {
        return Err(error(
            attr,
            "only doc attributes are supported inside an interface",
        ));
    }
    Ok(())
}

fn simple_type(ty: &Type) -> Option<&Ident> {
    match ty {
        Type::Path(p) if p.qself.is_none() => p.path.get_ident(),
        _ => None,
    }
}

fn scalar(ty: &Type) -> Result<Ident> {
    if let Some(name) = simple_type(ty) {
        if matches!(
            name.to_string().as_str(),
            "u8" | "u16"
                | "u32"
                | "u64"
                | "usize"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "isize"
                | "f32"
                | "f64"
                | "bool"
        ) {
            return Ok(name.clone());
        }
    }
    Err(error(
        ty,
        "expected an ABI scalar (integer up to 64 bits, usize, isize, float or bool)",
    ))
}

// Recognize only TraitPort's unqualified or crate-qualified native carriers.
fn carrier<'a>(ty: &'a Type, name: &str) -> Option<&'a syn::PathArguments> {
    let Type::Path(path) = ty else { return None };
    let mut segments = path.path.segments.iter();
    let last = segments.next_back()?;
    if path.qself.is_some() || last.ident != name {
        return None;
    }
    match (segments.next(), segments.next()) {
        (None, None) if path.path.leading_colon.is_none() => Some(&last.arguments),
        (Some(root), None) if root.ident == "traitport" && root.arguments.is_empty() => {
            Some(&last.arguments)
        }
        _ => None,
    }
}

fn carrier_lifetime(args: &syn::PathArguments) -> Option<&syn::Lifetime> {
    let syn::PathArguments::AngleBracketed(args) = args else {
        return None;
    };
    match args.args.first()? {
        syn::GenericArgument::Lifetime(life) if args.args.len() == 1 => Some(life),
        _ => None,
    }
}

impl Value {
    fn parse(ty: &Type, capture: Option<&syn::Lifetime>) -> Result<Self> {
        if let Type::Reference(r) = ty {
            if r.lifetime.is_none() {
                if let Type::Slice(s) = &*r.elem {
                    let element = scalar(&s.elem)?;
                    return Ok(if r.mutability.is_some() {
                        Self::MutSlice(element)
                    } else {
                        Self::Slice(element)
                    });
                }
                if let Type::Array(a) = &*r.elem {
                    if r.mutability.is_some() {
                        return Err(error(ty, "use &mut [scalar] for a writable buffer"));
                    }
                    let syn::Expr::Lit(length) = &a.len else {
                        return Err(error(&a.len, "array length must be an integer literal"));
                    };
                    let syn::Lit::Int(length) = &length.lit else {
                        return Err(error(&a.len, "array length must be an integer literal"));
                    };
                    return Ok(Self::Array(scalar(&a.elem)?, length.base10_parse()?));
                }
            }
            return Err(error(
                ty,
                "a borrowed argument must be &[scalar], &mut [scalar] or &[scalar; length]",
            ));
        }
        for (name, value) in [
            ("TextVisitor", Self::TextVisitor),
            ("ByteVisitor", Self::ByteVisitor),
        ] {
            if let Some(args) = carrier(ty, name) {
                if args.is_empty() || carrier_lifetime(args).is_some_and(|l| l.ident == "_") {
                    return Ok(value);
                }
            }
        }
        for (name, value) in [
            ("U64Callback", Self::Callback),
            ("U64PairCallback", Self::PairCallback),
            ("StateRegion", Self::StateRegion),
        ] {
            let Some(args) = carrier(ty, name) else {
                continue;
            };
            if capture.is_some() && carrier_lifetime(args) == capture {
                return Ok(value);
            }
            return Err(error(
                ty,
                "use the interface lifetime for this factory argument",
            ));
        }
        Ok(Self::Scalar(scalar(ty)?))
    }
}

impl Method {
    fn parse(item: TraitItemFn, capture: Option<&syn::Lifetime>) -> Result<Self> {
        let sig = &item.sig;
        docs_only(&item.attrs)?;
        if item.default.is_some()
            || sig.asyncness.is_some()
            || sig.constness.is_some()
            || sig.abi.is_some()
            || sig.unsafety.is_some()
            || sig.variadic.is_some()
            || !sig.generics.params.is_empty()
            || sig.generics.where_clause.is_some()
        {
            return Err(error(
                sig,
                "expected an ordinary method declaration without generics or a body",
            ));
        }
        let receiver = match sig.receiver() {
            None => Receiver::Factory,
            Some(r) => {
                docs_only(&r.attrs)?;
                if r.colon_token.is_some() || !matches!(r.reference, Some((_, None))) {
                    return Err(error(r, "methods must borrow &self or &mut self"));
                }
                if r.mutability.is_some() {
                    Receiver::Exclusive
                } else {
                    Receiver::Shared
                }
            }
        };
        let mut args = Vec::new();
        for input in &sig.inputs {
            if let FnArg::Typed(arg) = input {
                docs_only(&arg.attrs)?;
                let Pat::Ident(pat) = &*arg.pat else {
                    return Err(error(arg, "expected a named argument"));
                };
                if pat.by_ref.is_some() || pat.mutability.is_some() || pat.subpat.is_some() {
                    return Err(error(pat, "expected a plain argument name"));
                }
                let value = Value::parse(&arg.ty, capture)?;
                if matches!(
                    value,
                    Value::Callback | Value::PairCallback | Value::StateRegion
                ) && receiver != Receiver::Factory
                {
                    return Err(error(arg, "declare retained arguments on the factory"));
                }
                args.push((pat.ident.clone(), value));
            }
        }
        let result = match (&sig.output, receiver) {
            (ReturnType::Type(_, ty), Receiver::Factory)
                if simple_type(ty).is_some_and(|n| n == "Self") =>
            {
                None
            }
            (_, Receiver::Factory) => return Err(error(sig, "the factory must return Self")),
            (ReturnType::Default, _) => None,
            (ReturnType::Type(_, ty), _) if matches!(&**ty, Type::Tuple(t) if t.elems.is_empty()) => {
                None
            }
            (ReturnType::Type(_, ty), _) => Some(scalar(ty)?),
        };
        Ok(Self {
            docs: item.attrs,
            name: sig.ident.clone(),
            receiver,
            args,
            result,
        })
    }

    // Type spelling comes from the same parsed values that generate the C table.
    // Receiver mode, method name, ordered types and result participate in matching.
    // Argument names and private state layout do not. Array lengths use decimal notation.
    pub(crate) fn descriptor(&self) -> String {
        let kind = match self.receiver {
            Receiver::Factory => "new",
            Receiver::Shared => "&",
            Receiver::Exclusive => "&mut",
        };
        let args = self
            .args
            .iter()
            .map(|(_, v)| match v {
                Value::MutSlice(t) => format!("&mut[{t}]"),
                Value::Slice(t) => format!("&[{t}]"),
                Value::Array(t, n) => format!("&[{t};{n}]"),
                Value::Scalar(t) => t.to_string(),
                Value::TextVisitor => "traitport.text-visitor@1".to_owned(),
                Value::ByteVisitor => "traitport.byte-visitor@1".to_owned(),
                Value::Callback => "traitport.u64-callback@2".to_owned(),
                Value::StateRegion => "traitport.state-region@1".to_owned(),
                Value::PairCallback => "traitport.u64-pair-callback@1".to_owned(),
            })
            .collect::<Vec<_>>()
            .join(",");
        let result = self
            .result
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_default();
        format!("|{kind}:{}({args})>{result}", self.name)
    }
}

impl Contract {
    pub fn parse(args: TokenStream, item: ItemTrait, strategy: crate::Strategy) -> Result<Self> {
        let mut batch = false;
        let mut fold = false;
        let mut u64_state = false;
        let mut id = None;
        let mut version = None;
        syn::meta::parser(|meta| {
            if meta.path.is_ident("batch") && !batch {
                batch = true;
            } else if meta.path.is_ident("fold") && !fold {
                fold = true;
            } else if meta.path.is_ident("u64_state") && !u64_state {
                u64_state = true;
            } else if meta.path.is_ident("id") && id.is_none() {
                id = Some(meta.value()?.parse::<LitStr>()?);
            } else if meta.path.is_ident("version") && version.is_none() {
                version = Some(meta.value()?.parse::<LitInt>()?.base10_parse::<u32>()?);
            } else {
                return Err(meta.error(
                    "expected one id, one version and optional batch, fold or u64_state flags",
                ));
            }
            Ok(())
        })
        .parse2(args)?;
        let id = id.ok_or_else(|| error(&item.ident, "missing interface id"))?;
        if id.value().is_empty()
            || !id
                .value()
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(error(
                id,
                "use letters, digits, '.', '_' or '-' in the interface id",
            ));
        }
        let version = version.ok_or_else(|| error(&item.ident, "missing interface version"))?;
        docs_only(&item.attrs)?;
        let capture = match item.generics.params.first() {
            None => None,
            Some(syn::GenericParam::Lifetime(life))
                if item.generics.params.len() == 1
                    && life.bounds.is_empty()
                    && life.attrs.is_empty() =>
            {
                Some(&life.lifetime)
            }
            _ => {
                return Err(error(
                    &item.generics,
                    "a scoped interface takes one unbounded lifetime",
                ))
            }
        };
        if capture.is_some() && (batch || fold || u64_state) {
            return Err(error(&item, "scoped factories use the scoped object ABI"));
        }
        if item.unsafety.is_some()
            || item.auto_token.is_some()
            || item.generics.where_clause.is_some()
            || !item.supertraits.is_empty()
        {
            return Err(error(
                &item,
                "expected a plain trait without bounds or supertraits",
            ));
        }
        let mut methods = Vec::new();
        let mut operations = Vec::new();
        let mut schema = format!("{}@{version}", id.value());
        for member in item.items {
            let TraitItem::Fn(mut f) = member else {
                return Err(error(member, "expected a factory or method"));
            };
            if let Some(i) = f.attrs.iter().position(|a| a.path().is_ident("operation")) {
                let attr = f.attrs.remove(i);
                if capture.is_some() || f.sig.receiver().is_none() {
                    return Err(error(
                        attr,
                        "an operation borrows an ordinary provider object",
                    ));
                }
                let version = match &attr.meta {
                    syn::Meta::Path(_) => 1,
                    syn::Meta::List(_) => {
                        let arg: syn::MetaNameValue = attr.parse_args()?;
                        let syn::Expr::Lit(value) = &arg.value else {
                            return Err(error(arg, "expected version = integer"));
                        };
                        let syn::Lit::Int(number) = &value.lit else {
                            return Err(error(value, "expected an integer operation version"));
                        };
                        if !arg.path.is_ident("version") {
                            return Err(error(arg.path, "expected an operation version"));
                        }
                        number.base10_parse::<u32>()?
                    }
                    _ => {
                        return Err(error(
                            attr,
                            "expected #[operation] or #[operation(version = 1)]",
                        ))
                    }
                };
                let mut signature = f.clone();
                signature.default = None;
                let method = Method::parse(signature, None)?;
                operations.push(Operation {
                    declaration: f,
                    method,
                    version,
                });
                continue;
            }
            let method = Method::parse(f, capture)?;
            if capture.is_some()
                && method.receiver == Receiver::Factory
                && !method.args.iter().any(|(_, v)| {
                    matches!(
                        v,
                        Value::Callback | Value::PairCallback | Value::StateRegion
                    )
                })
            {
                return Err(error(
                    &method.name,
                    "a scoped factory takes a callback or state region with the interface lifetime",
                ));
            }
            if method
                .args
                .iter()
                .filter(|(_, v)| matches!(v, Value::StateRegion))
                .count()
                > 1
            {
                return Err(error(
                    &method.name,
                    "choose one state region for the factory result",
                ));
            }
            if u64_state && method.receiver == Receiver::Exclusive {
                return Err(error(
                    &method.name,
                    "u64_state methods must take a shared receiver",
                ));
            }
            schema.push_str(&method.descriptor());
            methods.push(method);
        }
        if methods
            .iter()
            .filter(|m| m.receiver == Receiver::Factory)
            .count()
            != 1
        {
            return Err(error(
                &item.ident,
                "declare one associated factory returning Self",
            ));
        }
        Ok(Self {
            strategy,
            scoped: capture.is_some(),
            batch,
            fold,
            u64_state,
            docs: item.attrs,
            visibility: item.vis,
            name: item.ident,
            methods,
            operations,
            schema,
        })
    }
}
