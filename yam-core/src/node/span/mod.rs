pub mod eq;
pub mod from;
pub mod yam_access;

use crate::YamErr;
use crate::prelude::{Span, YamLoader, YamlData};
use alloc::borrow::Cow;
use alloc::vec::Vec;
use yam_parser::ErrorCode;

///
/// A structure representing a YAML node with an associated source code span.
///
/// The [`SpanYam`] structure encapsulates a YAML node along with its
/// corresponding span information from the source. This allows for accurate
/// location tracing in the original source file, which can be useful for
/// error reporting or debugging purposes.
///
/// # Type Parameters
/// - `'a`: The lifetime associated with the YAML data. This ensures that
///   the [`SpanYam`] does not outlive the underlying YAML structure it references.
/// - `FP` (default: `f64`): The floating-point type used for representing
///   numerical data within the YAML. By default, this is `f64`, but it can
///   be customized for specialized use cases.
///
/// # Fields
/// - `span`: A `Span` representing the location of this YAML node
///   in the source code. The `Span` typically includes start and end
///   positions that enable precise error messages or parsing diagnostics.
/// - `yaml`: A `YamlData` instance that represents the structured data
///   of this YAML node. It is capable of holding information such as
///   mappings, sequences, scalars, and more. The `YamlData` is parameterized
///   to support recursive structures and type customization.
///
/// # Example Usage
/// ```rust
/// use yam_core::prelude::{YamlData, SpanYam, Span, Marker, YamlScalar};
///
/// let span = Span::new(Marker::new(0, 1, 1), Marker::new(5, 6, 1)); // Represents a span from 0 to 10 in the source.
/// let yaml_data = YamlData::Scalar(YamlScalar::Bool(false));
///
/// let span_yaml : SpanYam<'_> = SpanYam {
///     span,
///     yaml: yaml_data,
/// };
///
/// println!("Span: {:?}", span_yaml.span);
/// ```
///
/// This type is particularly useful when working with parsers or tools
/// that need to process YAML documents while keeping track of their
/// original source locations.
#[derive(PartialEq, Debug)]
pub struct SpanYam<'a, FP = f64, INT = i64, STR = Cow<'a, str>> {
    pub span: Span,
    pub yaml: YamlData<'a, SpanYam<'a, FP, INT, STR>, FP, INT, STR>,
}

impl<'a> SpanYam<'a> {
    ///
    /// Loads a vector of YAML document from the given input string.
    ///
    /// # Type Parameters
    /// - `S`: A type that can be converted into a string slice (`&str`)
    ///   using the `AsRef<str>` trait, typically `String` or `&str`.
    ///
    /// # Parameters
    /// - `input`: The YAML input as a string-like object. This is the source from
    ///   which the function attempts to parse a single YAML document.
    ///
    /// # Returns
    /// - `Ok(Node)`: On success, returns the first YAML document (`Node`) parsed from the input string.
    /// - `Err(YamlError)`: Returns an error if:
    ///   - The input is invalid or cannot be parsed due to syntax or structural issues.
    ///   - No YAML document is found within the input (`YamlError::NoDocument`).
    ///
    /// # Errors
    /// - `YamlError::NoDocument`: Returned if no valid YAML documents are found in the input.
    /// - Any other error encountered during parsing, as propagated from the parser.
    ///
    /// # Example
    /// ```
    /// use yam_core::prelude::{SpanYam, YamLoader};
    ///
    /// let yaml_input = r#"
    /// key: value
    /// array:
    ///   - item1
    ///   - item2
    /// "#;
    ///
    /// match SpanYam::load_all(&yaml_input) {
    ///     Ok(node) => println!("Parsed Node: {node:?}"),
    ///     Err(e) => eprintln!("Error loading YAML: {e}"),
    /// }
    /// ```
    ///
    ///
    pub fn load_all<S: AsRef<str>>(input: S) -> Result<Vec<SpanYam<'a>>, YamErr> {
        let mut loader = YamLoader::default();
        loader.load_all(input)?;
        Ok(loader.into_documents())
    }

    ///
    /// Loads a single YAML document from the given input string.
    ///
    /// # Type Parameters
    /// - `S`: A type that can be converted into a string slice (`&str`)
    ///   using the `AsRef<str>` trait, typically `String` or `&str`.
    ///
    /// # Parameters
    /// - `input`: The YAML input as a string-like object. This is the source from
    ///   which the function attempts to parse a single YAML document.
    ///
    /// # Returns
    /// - `Ok(Node)`: On success, returns the first YAML document (`Node`) parsed from the input string.
    /// - `Err(YamlError)`: Returns an error if:
    ///   - The input is invalid or cannot be parsed due to syntax or structural issues.
    ///   - No YAML document is found within the input (`YamlError::NoDocument`).
    ///
    /// # Errors
    /// - `YamlError::NoDocument`: Returned if no valid YAML documents are found in the input.
    /// - Any other error encountered during parsing, as propagated from the parser.
    ///
    /// # Example
    /// ```
    /// use yam_core::prelude::{SpanYam, YamLoader};
    ///
    /// let yaml_input = r#"
    /// key: value
    /// array:
    ///   - item1
    ///   - item2
    /// "#;
    ///
    /// match SpanYam::load_single(&yaml_input) {
    ///     Ok(node) => println!("Parsed Node: {:?}", node),
    ///     Err(e) => eprintln!("Error loading YAML: {}", e),
    /// }
    /// ```
    ///
    /// # Notes
    /// This function expects only a single YAML document in the input. Any additional
    /// documents beyond the first will be ignored.
    ///
    pub fn load_single<S: AsRef<str>>(input: S) -> Result<SpanYam<'a>, ErrorCode> {
        let mut loader = YamLoader::default();
        loader.load_single(input)
    }
}

impl<FP, INT, STR> Clone for SpanYam<'_, FP, INT, STR>
where
    FP: Copy,
    STR: Clone,
    INT: Copy,
{
    fn clone(&self) -> Self {
        SpanYam {
            span: self.span,
            yaml: self.yaml.clone(),
        }
    }
}
