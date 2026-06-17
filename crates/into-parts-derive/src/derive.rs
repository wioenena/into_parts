//! Internal implementation of the `IntoParts` derive macro.

use proc_macro2::TokenStream;
use quote::quote;
use syn::DeriveInput;

/// Internal function to generate the `IntoParts` implementation.
///
/// This function handles the parsing of the `DeriveInput` and generates
/// the corresponding `quote::TokenStream`.
pub fn impl_into_parts(input: DeriveInput) -> syn::Result<TokenStream> {
    let name = &input.ident;

    let fields = match &input.data {
        syn::Data::Struct(s) => match &s.fields {
            syn::Fields::Named(f) => &f.named,
            _ => {
                return Err(syn::Error::new(
                    name.span(),
                    "Only named fields are supported",
                ));
            }
        },
        _ => return Err(syn::Error::new(name.span(), "Only structs are supported")),
    };

    let field_types = fields.iter().map(|f| &f.ty);
    let field_names = fields.iter().map(|f| &f.ident);

    Ok(quote! {
        impl ::into_parts::IntoParts for #name {
            type Output = (#(#field_types,)*);

            fn into_parts(self) -> Self::Output {
                (#(self.#field_names,)*)
            }
        }
    })
}
