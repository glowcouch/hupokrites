use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Fields, Type, Variant, parse_macro_input};

/// Generates a constructor for every `#[question]` variant. The constructor
/// takes all fields except the `Question<_>` one and returns a closure that
/// fills it in, suitable for `Actor::ask`.
#[proc_macro_derive(Question, attributes(question))]
pub fn derive_question(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

fn expand(input: DeriveInput) -> syn::Result<TokenStream2> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`#[derive(Question)]` only supports enums",
        ));
    };

    let ctors = data
        .variants
        .iter()
        .filter(|v| v.attrs.iter().any(|a| a.path().is_ident("question")))
        .map(ctor)
        .collect::<syn::Result<Vec<_>>>()?;

    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    Ok(quote! {
        impl #impl_generics #name #ty_generics #where_clause {
            #(#ctors)*
        }
    })
}

fn ctor(variant: &Variant) -> syn::Result<TokenStream2> {
    let vname = &variant.ident;
    let fn_name = format_ident!("{}", to_snake_case(&vname.to_string()), span = vname.span());

    let (fields, named) = match &variant.fields {
        Fields::Named(f) => (&f.named, true),
        Fields::Unnamed(f) => (&f.unnamed, false),
        Fields::Unit => {
            return Err(syn::Error::new_spanned(
                variant,
                "`#[question]` variant must contain a `Question<_>` field",
            ));
        }
    };

    // Find the single `Question<_>` field.
    let mut question_idx = None;
    for (i, f) in fields.iter().enumerate() {
        if is_question(&f.ty) {
            if question_idx.is_some() {
                return Err(syn::Error::new_spanned(
                    f,
                    "`#[question]` variant must have exactly one `Question<_>` field",
                ));
            }
            question_idx = Some(i);
        }
    }
    let question_idx = question_idx.ok_or_else(|| {
        syn::Error::new_spanned(variant, "`#[question]` variant has no `Question<_>` field")
    })?;
    let question_ty = &fields[question_idx].ty;

    // Parameter names: real names for struct variants, `arg{i}` for tuple variants.
    let q_ident = format_ident!("__question");
    let idents: Vec<_> = fields
        .iter()
        .enumerate()
        .map(|(i, f)| {
            if i == question_idx {
                q_ident.clone()
            } else if named {
                f.ident.clone().unwrap()
            } else {
                format_ident!("arg{}", i)
            }
        })
        .collect();

    let params = fields
        .iter()
        .zip(&idents)
        .enumerate()
        .filter(|(i, _)| *i != question_idx)
        .map(|(_, (f, id))| {
            let ty = &f.ty;
            quote! { #id: #ty }
        });

    let construct = if named {
        let names = fields.iter().map(|f| f.ident.as_ref().unwrap());
        quote! { Self::#vname { #(#names: #idents),* } }
    } else {
        quote! { Self::#vname(#(#idents),*) }
    };

    Ok(quote! {
        /// Shorthand constructor.
        #[allow(clippy::too_many_arguments)]
        pub fn #fn_name(#(#params),*) -> impl ::core::ops::FnOnce(#question_ty) -> Self {
            move |#q_ident| #construct
        }
    })
}

fn is_question(ty: &Type) -> bool {
    matches!(ty, Type::Path(p) if p.qself.is_none()
        && p.path.segments.last().is_some_and(|s| s.ident == "Question"))
}

/// `GetCat` -> `get_cat`, `HTTPGet` -> `http_get`
fn to_snake_case(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() {
            let prev_lower =
                i > 0 && (chars[i - 1].is_lowercase() || chars[i - 1].is_ascii_digit());
            let acronym_end = i > 0
                && chars[i - 1].is_uppercase()
                && chars.get(i + 1).is_some_and(|n| n.is_lowercase());
            if prev_lower || acronym_end {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}
