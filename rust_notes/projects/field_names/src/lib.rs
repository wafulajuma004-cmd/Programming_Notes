//! `#[derive(FieldNames)]` adds `field_names()` and `describe()` to a struct
//! with named fields.
//!
//! A procedural macro is a Rust function that runs at compile time. It
//! receives the tokens of the item it is attached to and returns new tokens,
//! which the compiler adds to the program.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields};

#[proc_macro_derive(FieldNames)]
pub fn derive_field_names(input: TokenStream) -> TokenStream {
    // 1. Parse the tokens into a syntax tree for the struct.
    let ast = parse_macro_input!(input as DeriveInput);
    let name = &ast.ident;

    // 2. Pull out the named fields, or report a compile error at the right place.
    let fields = match &ast.data {
        Data::Struct(s) => match &s.fields {
            Fields::Named(named) => named.named.iter().map(|f| f.ident.clone().unwrap()).collect::<Vec<_>>(),
            _ => {
                return syn::Error::new_spanned(name, "FieldNames needs a struct with named fields")
                    .to_compile_error()
                    .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(name, "FieldNames only works on structs")
                .to_compile_error()
                .into();
        }
    };
    let field_strings: Vec<String> = fields.iter().map(|f| f.to_string()).collect();

    // 3. Generate code with quote!: #name and #(...)* splice values in.
    let expanded = quote! {
        impl #name {
            /// The struct's field names, in declaration order.
            pub fn field_names() -> &'static [&'static str] {
                &[#(#field_strings),*]
            }

            /// Each field as `name = value`, using its Debug format.
            pub fn describe(&self) -> String {
                let parts: Vec<String> = vec![
                    #(format!("{} = {:?}", stringify!(#fields), self.#fields)),*
                ];
                format!("{} {{ {} }}", stringify!(#name), parts.join(", "))
            }
        }
    };
    expanded.into()
}
