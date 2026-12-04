//! Module dealing with parsing YAML documents into a series of events.
//!
pub(crate) mod char_utils;
mod parser;
pub mod parser_iter;
mod scanner;

use crate::ScalarType;
use alloc::borrow::Cow;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;
use core::fmt::{Display, Formatter};

pub use parser::{Event, EventReceiver, ScalarValue, SpanEventReceiver, YamParser};
pub use parser_iter::{YamEvent, YamParserIter};
pub(crate) use scanner::SkipTabs;

///
/// Represents the different types of tokens that can be encountered in the input stream.
///
/// This enum is designed for use in tokenizing structured data formats, particularly YAML.
/// Variants describe the specific types of tokens, including structural markers (`StreamStart`, `DocumentStart`),
/// compound structures (`BlockSequenceStart`, `FlowMappingStart`), and specific data values (`Scalar`, `Alias`).
///
/// Supports cloning, equality comparison, and debug printing.
///
/// # Type Parameters
/// - `'input`: Lifetime of the input data, used for borrowed data within certain token variants.
///
#[allow(dead_code)]
#[derive(Clone, PartialEq, Debug)]
pub enum TokenType<'input> {
    StreamStart,
    StreamEnd,
    DocumentStart,
    DocumentEnd,
    BlockSequenceStart,
    BlockMappingStart,
    BlockEnd,
    BlockEntry,
    FlowEntry,
    Key,
    Value,
    Comment(Cow<'input, str>),
    FlowSequenceStart,
    FlowSequenceEnd,
    FlowMappingStart,
    FlowMappingEnd,
    Alias(Cow<'input, str>),
    Anchor(Cow<'input, str>),
    VersionDirective {
        major: u8,
        minor: u8,
    },
    TagDirective {
        handle: Cow<'input, str>,
        prefix: Cow<'input, str>,
    },
    Tag {
        handle: Cow<'input, str>,
        suffix: Cow<'input, str>,
    },
    Scalar {
        scalar_type: ScalarType,
        value: Cow<'input, str>,
    },
}

impl<'input> TokenType<'input> {
    ///
    /// # Safety
    ///
    /// The passed `Vec<u8>` must contain only valid UTF-8.
    #[must_use]
    pub unsafe fn new_tag_unchecked(handle_raw: Vec<u8>, suffix_raw: Vec<u8>) -> TokenType<'input> {
        unsafe {
            TokenType::Tag {
                handle: Cow::Owned(String::from_utf8_unchecked(handle_raw)),
                suffix: Cow::Owned(String::from_utf8_unchecked(suffix_raw)),
            }
        }
    }
}

/// Chomp indicator of target block scalar
#[derive(PartialEq, Clone, Copy)]
pub enum ChompIndicator {
    /// `-` final line break and any trailing empty lines are excluded from the scalar’s content
    Strip,
    ///  ` ` final line break character is preserved in the scalar’s content
    Clip,
    /// `+` final line break and any trailing empty lines are considered to be part of the scalar’s content
    Keep,
}

/// Represents a YAML tag, which is typically used to denote the data type of a value.
///
/// A tag consists of two parts:
/// - `handle`: The handle of the tag, which includes the `!` character.
/// - `suffix`: The suffix of the tag, representing additional information.
///
/// # Derive Implementations:
/// This struct derives the following traits for convenience:
/// - `Clone`: Allows creating a duplicate instance of `Tag`.
/// - `Debug`: Enables formatting the `Tag` for debugging purposes.
/// - `PartialEq` and `Eq`: Allows equality comparisons between `Tag` instances.
/// - `PartialOrd` and `Ord`: Enables ordering and comparison based on lexicographical order of fields.
/// - `Hash`: Supports hashing the `Tag` for use in hashed collections like `HashMap` or `HashSet`.
///
/// # Example:
/// ```
/// use yam_core::parsing::Tag;
///
/// // Create a new tag with a handle and suffix.
/// let tag = Tag::new("!custom", "example");
///
/// // Accessing tag details.
/// assert_eq!(tag.handle, "!custom");
/// assert_eq!(tag.suffix, "example");
/// ```
#[derive(Clone, PartialEq, Debug, Eq, Ord, PartialOrd, Hash)]
pub struct Tag {
    /// Handle of the tag (`!` included).
    pub handle: String,
    /// The suffix of the tag.
    pub suffix: String,
}

const YAML_SCHEMA_HANDLE: &str = "tag:yaml.org,2002:";
const YAML_BINARY_SUFFIX: &str = "binary";
const YAML_NULL_SUFFIX: &str = "null";

impl Tag {
    ///
    /// Creates a new instance with the specified handle and suffix.
    ///
    /// # Parameters
    ///
    /// * `handle` - A `String` representing the main identifier or name to initialize.
    /// * `suffix` - A `String` value appended or associated with the `handle`.
    ///
    /// # Returns
    /// Will create a new tag instance
    ///
    /// # Example
    ///
    /// ```rust
    /// use yam_core::prelude::Tag;
    /// let instance = Tag::new("example_handle", "example_suffix");
    /// ```
    pub fn new<S: Into<String>>(handle: S, suffix: S) -> Self {
        let handle: String = handle.into();
        let suffix = suffix.into();
        Tag { handle, suffix }
    }

    #[must_use]
    pub fn empty() -> Self {
        let handle = String::new();
        let suffix = String::new();
        Tag { handle, suffix }
    }

    /// Returns whether the tag is a YAML tag from the core schema (`!!str`, `!!int`, ...).
    ///
    /// The YAML specification specifies [a list of
    /// tags](https://yaml.org/spec/1.2.2/#103-core-schema) for the Core Schema. This function
    /// checks whether _the handle_ (but not the suffix) is the handle for the YAML Core Schema.
    ///
    /// # Return
    /// Returns `true` if the handle is `tag:yaml.org,2002`, `false` otherwise.
    #[must_use]
    pub fn is_yaml_core_schema(&self) -> bool {
        self.handle == "tag:yaml.org,2002:"
    }

    /// Creates a new binary schema tag.
    #[must_use]
    pub fn binary_schema() -> Self {
        Tag {
            handle: YAML_SCHEMA_HANDLE.to_string(),
            suffix: YAML_BINARY_SUFFIX.to_string(),
        }
    }

    /// Creates a new binary schema tag.
    #[must_use]
    pub fn null_schema() -> Self {
        Tag {
            handle: YAML_SCHEMA_HANDLE.to_string(),
            suffix: YAML_NULL_SUFFIX.to_string(),
        }
    }

    /// Checks if the [`Tag`] is a binary schema. To make a binary schema use [`Tag::binary_schema()`]
    ///
    /// # Example
    /// ```rust
    /// use yam_core::parsing::Tag;
    ///
    /// let tag = Tag::binary_schema();
    /// assert!(tag.is_yaml_core_schema());
    /// assert!(tag.is_binary_schema());
    /// ```
    #[must_use]
    pub fn is_binary_schema(&self) -> bool {
        self.handle == YAML_SCHEMA_HANDLE && self.suffix == YAML_BINARY_SUFFIX
    }

    /// Checks if the [`Tag`] is a null schema. To make a null schema use [`Tag::null_schema()`]
    ///
    /// # Example
    /// ```rust
    /// use yam_core::parsing::Tag;
    ///
    /// let tag = Tag::binary_schema();
    /// assert!(tag.is_yaml_core_schema());
    /// assert!(tag.is_binary_schema());
    /// ```
    #[must_use]
    pub fn is_null(&self) -> bool {
        self.handle == YAML_SCHEMA_HANDLE && self.suffix == YAML_NULL_SUFFIX
    }
}

impl Display for Tag {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.handle == "!" {
            write!(f, "!{}", self.suffix)
        } else {
            write!(f, "{}!{}", self.handle, self.suffix)
        }
    }
}
