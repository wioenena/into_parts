//! Derive macro for the `IntoParts` trait.

use proc_macro::TokenStream;
use syn::{DeriveInput, parse_macro_input};

mod derive;

/// Derive macro for the `IntoParts` trait.
///
/// This macro implements `IntoParts` for a struct with named fields.
/// The `Output` type will be a tuple containing the types of the fields
/// in the order they are defined.
///
/// # Example
///
/// ```ignore
/// use into_parts::IntoParts;
///
/// #[derive(IntoParts)]
/// struct Point {
///     x: i32,
///     y: i32,
/// }
///
/// let p = Point { x: 1, y: 2 };
/// let (x, y) = p.into_parts();
/// ```
#[proc_macro_derive(IntoParts)]
pub fn derive_into_parts(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    derive::impl_into_parts(input)
        .unwrap_or_else(|e| e.to_compile_error())
        .into()
}
