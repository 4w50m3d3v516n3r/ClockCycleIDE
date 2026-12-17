//! `t!` and `s!`: a message in English and, from the crate's `de.toml`, in German. A message without its German is an
//! error when the crate is compiled, as a text without its translation is in the window (`strings.de.ts`).
//!
//! `de.toml` lies beside the crate's `Cargo.toml`: `"English" = "German"`, the English exactly as in the source. The German
//! has the same `{…}` as the English; `format!` checks them.

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use syn::LitStr;
use syn::parse::{Parse, ParseStream};

struct Message {
    english: LitStr,
    rest: proc_macro2::TokenStream,
}

impl Parse for Message {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let english: LitStr = input.parse()?;
        let rest: proc_macro2::TokenStream = input.parse()?;
        if !rest.is_empty() {
            let mut look = rest.clone().into_iter();
            if !matches!(look.next(), Some(proc_macro2::TokenTree::Punct(p)) if p.as_char() == ',') {
                return Err(syn::Error::new(Span::call_site(), "a comma comes after the text"));
            }
        }
        Ok(Message { english, rest })
    }
}

/// The crate's table: its path and its texts. Read once in each compiler process.
fn table() -> Result<(String, &'static HashMap<String, String>), String> {
    static TABLES: OnceLock<Mutex<HashMap<PathBuf, &'static HashMap<String, String>>>> = OnceLock::new();
    let dir = std::env::var("CARGO_MANIFEST_DIR").map_err(|_| "CARGO_MANIFEST_DIR is not set".to_string())?;
    let path = PathBuf::from(dir).join("de.toml");
    let mut tables = TABLES.get_or_init(Default::default).lock().unwrap();
    if let Some(t) = tables.get(&path) {
        return Ok((path.display().to_string(), t));
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let parsed: HashMap<String, String> = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let leaked: &'static HashMap<String, String> = Box::leak(Box::new(parsed));
    tables.insert(path.clone(), leaked);
    Ok((path.display().to_string(), leaked))
}

fn german(english: &LitStr) -> syn::Result<(String, LitStr)> {
    let (path, table) = table().map_err(|e| syn::Error::new(english.span(), e))?;
    let en = english.value();
    match table.get(&en) {
        Some(de) => Ok((path, LitStr::new(de, english.span()))),
        None => Err(syn::Error::new(english.span(), format!("no German for {en:?} in {path}"))),
    }
}

/// A message, as `format!` makes it: in German when the IDE speaks German.
#[proc_macro]
pub fn t(input: TokenStream) -> TokenStream {
    let Message { english, rest } = syn::parse_macro_input!(input as Message);
    match german(&english) {
        Ok((path, de)) => quote! {{
            const _: &[u8] = include_bytes!(#path);
            if ::cc_lang::german() { ::std::format!(#de #rest) } else { ::std::format!(#english #rest) }
        }}
        .into(),
        Err(e) => e.to_compile_error().into(),
    }
}

/// A constant text in both languages, for tables: `cc_lang::Text`. Its braces are text, not places for values.
#[proc_macro]
pub fn s(input: TokenStream) -> TokenStream {
    let english = syn::parse_macro_input!(input as LitStr);
    match german(&english) {
        Ok((path, de)) => quote! {{
            const _: &[u8] = include_bytes!(#path);
            ::cc_lang::Text::new(#english, #de)
        }}
        .into(),
        Err(e) => e.to_compile_error().into(),
    }
}
