#![deny(missing_docs)]
//! YAML 1.2 parser based on [Saphyr-rs](https://docs.rs/saphyr/latest/saphyr/)
//!
//! # Usage
//! To add [yam-parser](https://docs.rs/yam-parser/latest/yam_parser/) to your project’s `Cargo.toml`:
//!
//! ```sh
//! cargo add yam-parser
//! ```
//!
#![no_std]
extern crate alloc;
extern crate core;

use alloc::string::{String, ToString};
use core::fmt;
use core::fmt::{Display, Formatter};
use core::str::Utf8Error;

pub use crate::parsing::{Event, ScalarValue, Tag};

/// A specialized `Result` type where the error is hard-wired to [`ErrorCode`].
pub type YamlResult<T> = Result<T, ErrorCode>;
/// A result often returned by the `YamlScanner`. It's hard-wired to [`ErrorCode`].
pub type ScanResult = Result<(), ErrorCode>;

/// Check if the string can be expressed a valid literal block scalar.
/// The YAML spec supports all literals except `#xFEFF`:
/// ```no_compile
///     #x9 | #xA | [#x20-#x7E]                /* 8 bit */
///   | #x85 | [#xA0-#xD7FF] | [#xE000-#xFFFD] /* 16 bit */
///   | [#x10000-#x10FFFF]                     /* 32 bit */
/// ```
#[inline]
#[doc(hidden)]
#[must_use]
pub fn is_valid_literal_block_scalar(string: &str) -> bool {
    string.chars().all(|character: char|
        matches!(character, '\t' | '\n' | '\x20'..='\x7e' | '\u{0085}' | '\u{00a0}'..='\u{d7fff}'))
}

use crate::binary::DecodeError;
pub use parsing::{EventReceiver, SpanEventReceiver, YamEvent, YamParser, YamParserIter};

pub(crate) mod parsing;
pub mod source;

pub mod binary;

/// Represents the different types of scalar values in YAML with distinct formatting styles.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Default)]
pub enum ScalarType {
    #[default]
    /// Unquoted string type like:
    /// ```yaml
    ///   multiline
    ///   string
    /// ```
    Plain,
    /// Folded string type like:
    /// ```yaml
    ///   >
    ///     folded
    ///     string
    /// ```
    Folded,
    /// Folded string type like:
    /// ```yaml
    ///   |
    ///     folded
    ///     string
    /// ```
    Literal,
    /// Single quote string that permits any symbol inside
    /// E.g. :
    /// ```yaml
    /// ' This is a quoted string
    ///    with ''quoted'' string within.'
    /// ```
    SingleQuote,
    /// Single quote string that permits any symbol inside
    /// E.g. :
    /// ```yaml
    /// "This is a quoted string
    ///    with \"double quoted\" string within."
    /// ```
    DoubleQuote,
}

impl Display for ScalarType {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ScalarType::Plain => write!(f, ":"),
            ScalarType::Folded => write!(f, ">"),
            ScalarType::Literal => write!(f, "|"),
            ScalarType::SingleQuote => write!(f, "'"),
            ScalarType::DoubleQuote => write!(f, "\""),
        }
    }
}

/// Enumeration representing all YAML errors
#[derive(Debug, Clone, PartialEq)]
pub enum ErrorCode {
    /// Error when decoding to UTF8
    Utf8(Utf8Error),
    /// Io error when accessing the input.
    Io(String),
    /// Didn't expect and end of file at that position.
    UnexpectedEof,
    /// Input decoding error. If `encoding` feature is disabled, contains `None`,
    /// otherwise contains the UTF-8 decoding error
    NonDecodable(Option<Utf8Error>),
    ///
    /// Represents an error encountered during scanning or parsing operations.
    ///
    /// `ScannerErr` includes information about the location of the error and a
    /// description of what went wrong.
    ScannerErr {
        /// Indicates the location or position in the scanned input where the error occurred.
        /// This provides context for debugging or fixing the issue by pointing out where
        /// the problem lies.
        mark: Marker,
        /// A description or message detailing the nature of the error. This provides a human-readable
        /// explanation of what caused the error, aiding in understanding and resolving the issue.
        info: String,
    },
    /// Expected a document but found none.
    NoDocument,
    /// Expected to find an event but found another event instead.
    UnExpectedEvent {
        /// Event that was expected to be found.
        expected: &'static str,
        /// Event that was actually found.
        found: &'static str,
    },
    /// Custom error for Serde custom message
    Custom(String),
    /// Error decoding base64
    Base64DecodeErr(DecodeError),
    /// Expected base64 bytes
    Base64ExpectedBytes,
    /// Expected null but got something else instead.
    ExpectedNull,
    /// Expected a variant key
    ExpectedVariantKey,
}

impl Display for ErrorCode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ErrorCode::Utf8(utf8_error) => write!(f, "UTF-8 decoding error: {utf8_error}"),
            ErrorCode::Io(io_error) => write!(f, "IO error: {io_error}"),
            ErrorCode::UnexpectedEof => write!(f, "Unexpected end of file"),
            ErrorCode::NonDecodable(utf8_error) => {
                write!(f, "Non-decodable input: {utf8_error:?}")
            }
            ErrorCode::ScannerErr { mark, info } => {
                write!(f, "Scanner error at marker {mark:?}: {info}")
            }
            ErrorCode::NoDocument => write!(f, "No document found"),
            ErrorCode::UnExpectedEvent { expected, found } => {
                write!(f, "Expected event '{expected}' but found '{found}' instead")
            }
            ErrorCode::Custom(str) => {
                write!(f, "{str}")
            }
            ErrorCode::Base64DecodeErr(b64) => write!(f, "Error decoding base64 bytes: {}", b64),
            ErrorCode::Base64ExpectedBytes => write!(f, "Expected valid base64 bytes"),

            ErrorCode::ExpectedNull => write!(f, "Expected a null!"),
            ErrorCode::ExpectedVariantKey => write!(f, "Expected a variant key"),
        }
    }
}

impl ErrorCode {
    /// Creates a new `YamlError::ScannerErr` instance with the provided marker and informational string.
    ///
    /// # Parameters
    /// - `marker`: A `Marker` value that indicates the position or context of the error.
    /// - `info`: A string slice containing descriptive information about the error.
    ///
    /// # Returns
    /// A new instance of `YamlError` with the variant `ScannerErr`.
    ///
    /// # Attributes
    /// - `#[must_use]`: Caller must use the return value.
    ///
    /// # Example
    /// ```
    /// use yam_parser::{Marker, ErrorCode};
    /// let marker = Marker { pos: 0, col: 1, line: 1}; // Example Marker initialization
    /// let error = ErrorCode::new_str(marker, "Unexpected token in YAML.");
    /// ```
    #[must_use]
    pub fn new_str(marker: Marker, info: &str) -> Self {
        ErrorCode::ScannerErr {
            mark: marker,
            info: info.to_string(),
        }
    }
}

impl From<Utf8Error> for ErrorCode {
    /// Creates a new `Error::NonDecodable` from the given error
    #[inline]
    fn from(error: Utf8Error) -> ErrorCode {
        ErrorCode::NonDecodable(Some(error))
    }
}

/// Represents a marker within an input string for tracking position.
///
/// The `Marker` struct is often used to store information about a
/// specific location in text-based data. It keeps track of the byte
/// index, as well as the one-indexed column and line numbers.
///
#[derive(Default, Debug, Clone, Copy, Eq, PartialEq)]
pub struct Marker {
    /// The zero-based index in bytes of the input string.
    pub pos: usize,
    ///  The one-indexed column number corresponding to the marker's position.
    ///  This is useful for reporting the horizontal location of the marker.
    pub col: u32,
    /// The one-indexed line number corresponding to the marker's position.
    /// This is often used when tracking the vertical location of the marker.
    pub line: u32,
}

/// Span that denotes a start and end of a token
#[derive(Clone, Copy, PartialEq, Debug, Eq, Default)]
pub struct Span {
    /// Start of the `Span`.
    pub start: Marker,
    /// End of the `Span`.
    pub end: Marker,
}

impl Display for Span {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Span [{}..{}] From (row: {}, col {}) To (row: {}, col {})",
            self.start.pos,
            self.end.pos,
            self.start.line,
            self.start.col,
            self.end.line,
            self.end.col,
        )
    }
}

impl Span {
    /// Creates a new Span from `start` and `end` [`Marker`].
    #[must_use]
    pub fn new(start: Marker, end: Marker) -> Self {
        Span { start, end }
    }

    /// Creates a span that `start` and `end` on the same [`Marker`].
    #[must_use]
    pub fn empty(mark: Marker) -> Self {
        Span {
            start: mark,
            end: mark,
        }
    }
}

impl Marker {
    /// Creates a new instance of the struct with the specified position, column, and line.
    ///
    /// # Parameters
    /// - `pos`: The position of the item, typically representing a character index in the source.
    /// - `col`: The column number associated with the position, starting from 1.
    /// - `line`: The line number associated with the position, starting from 1.
    ///
    /// # Returns
    /// A new instance of the struct initialized with the provided `pos`, `col`, and `line` values.
    ///
    /// # Example
    /// ```
    /// use yam_parser::Marker;
    /// let instance = Marker::new(42, 5, 3);
    /// assert_eq!(instance.pos, 42);
    /// assert_eq!(instance.col, 5);
    /// assert_eq!(instance.line, 3);
    /// ```
    #[must_use]
    pub fn new(pos: usize, col: u32, line: u32) -> Self {
        Self { pos, col, line }
    }
}
