//! This crate provides the `IntoParts` trait, which allows decomposing a type into its parts.
//!
//! Typically, this is used in conjunction with the `IntoParts` derive macro
//! to easily convert a struct into a tuple of its fields.

mod into_parts;

/// Re-export of the `IntoParts` trait.
pub use into_parts::IntoParts;

/// Re-export of the `IntoParts` derive macro.
#[cfg(feature = "derive")]
pub use into_parts_derive::IntoParts;
