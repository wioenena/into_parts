/// A trait for decomposing a type into its constituent parts.
///
/// This is typically implemented for structs where you want to consume the struct
/// and get a tuple of its fields.
pub trait IntoParts {
    /// The resulting type after decomposition, usually a tuple.
    type Output;

    /// Consumes the type and returns its parts.
    fn into_parts(self) -> Self::Output;
}
