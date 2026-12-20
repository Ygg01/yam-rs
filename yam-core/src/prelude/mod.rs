//! Use `yam_core::prelude::*` to import common components and traits.
pub use crate::emitter::YamEmitter;
pub use crate::node::YamlScalar;
pub use crate::node::span::SpanYam;
pub use crate::node::yaml::Yaml;
pub use crate::node::yaml_data::YamlData;

use alloc::borrow::Cow;
use alloc::collections::{BTreeMap, LinkedList};
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;
pub use loader::MappingLike;
pub use loader::SequenceLike;
pub use loader::YamLoader;

mod loader;

use yam_parser::ScalarType;
pub use yam_parser::{Marker, Span, Tag};

///
/// Represents the different types of nodes that can exist in a data structure or a parsing scenario.
///
/// Each variant of the `NodeType` enum corresponds to a specific type of node. See variants for details.
///
/// This enum is marked with the following traits:
/// - `Copy`: Allows the enum to be copied, rather than moved, when assigned or passed to a function.
/// - `Clone`: Allows for explicitly creating a copy of the enum instance.
/// - `Debug`: Enables formatting the enum for debugging purposes.
///
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NodeType {
    /// Represents an invalid or malformed node.
    Bad,
    /// Represents a node with a `null` value.
    Null,
    /// Represents a node that contains a string value.
    Text,
    /// Represents a node that contains a boolean value (`true` or `false`).
    Bool,
    /// Represents a node that contains a floating-point number.
    FloatingPoint,
    /// Represents a node that contains an integer value.
    Integer,
    /// Represents a node that contains a mapping (key-value pairs), similar to a dictionary or map.
    Mapping,
    /// Represents a node that contains a sequence (ordered list of elements), similar to an array or list.
    Sequence,
}

/// Error encountered when invoking [`as_mapping`](YamlDocAccess::as_mapping) or similar methods
/// on a node that isn't appropriate.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum YamlAccessError {
    /// Raised when calling methods like [`as_mapping_mut`](YamlDocAccess::as_mapping_mut) on a node that
    /// isn't mapping e.g. a null node or a sequence.
    ExpectedMapping,
    /// Raised when calling methods like [`as_sequence`](YamlDocAccess::as_sequence) on a node that
    /// isn't mapping e.g. a null node or a sequence.
    ExpectedSequence,
}

///   Trait that provides access and utility functions for interacting with a YAML document's structure and nodes.
///
///  This trait establishes a unified interface for working with YAML nodes, allowing you to inspect,
///  access, and convert between different representations of the YAML components such as scalars,
///  collections, mappings, or sequences.
///
///  # Associated Types
///  - `Node`: A cloneable type that represents an individual node within the YAML document.
///
/// # Methods
/// ## Construction Methods
/// These methods construct the Node for given input.
/// - [`bad_value() -> Self`](YamlDocAccess::bad_value): Creates a node with bad value. If encountered it signals an error.
///   It serializes into an empty value much like [`YamlDocAccess::null`]
/// - [`null() -> Self`](YamlDocAccess::null): Creates a node with a missing value (i.e., null).
/// - [`from_bool(bool) -> Self`](YamlDocAccess::from_bool): Creates a node based on a [`bool`] value.
/// - [`from_char(bool) -> Self`](YamlDocAccess::from_char): Creates a node based on a [`char`] value. It serializes into a string.
/// - [`from_string(String) -> Self`](YamlDocAccess::from_string): Creates a node based on a [`String`]-like value. Value will be copied into the Node.
/// - [`from_str(&str) -> Self`](YamlDocAccess::from_str): Creates a node based on a [`str`] value. Value will be borrowed if possible. Useful for zero-copy parsing.
/// - [`from_integer(impl Into<i64>) -> Self`](YamlDocAccess::from_integer): Creates a node based on a [`i64`]-like value.
/// - [`from_float(impl Into<f64>) -> Self`](YamlDocAccess::from_float): Creates a node based on a [`f64`]-like value.
/// - [`with_start(Marker) -> Self`](YamlDocAccess::with_start): Creates a node new node from [`Marker`] representing the start of a Node's span.
/// - [`with_end(Marker) -> Self`](YamlDocAccess::with_start): Creates a node new node from [`Marker`] representing the end of a Node's  span.
/// - [`with_span(Span) -> Self`](YamlDocAccess::with_start): Creates a node new node from [`Span`] representing the Node's span.
///
///  ## Variant Checks
///  - [`is_bad_value(&self) -> bool`](YamlDocAccess::is_bad_value): Checks if the node represents an invalid value.
///  - [`is_null(&self) -> bool`](YamlDocAccess::is_null): Checks if the node is a null value.
///  - [`is_string(&self) -> bool`](YamlDocAccess::is_string): Checks if the node is a string.
///  - [`is_bool(&self) -> bool`](YamlDocAccess::is_bool): Checks if the node is a boolean.
///  - [`is_floating_point(&self) -> bool`](YamlDocAccess::is_floating_point): Checks if the node is a floating-point number.
///  - [`is_integer(&self) -> bool`](YamlDocAccess::is_integer): Checks if the node is an integer.
///  - [`is_non_empty_collection(&self) -> bool`](YamlDocAccess::is_non_empty_collection): Determines whether the node represents a non-empty collection.
///  - [`is_collection(&self) -> bool`](YamlDocAccess::is_collection): Determines whether the node represents a collection of either
///    a mapping or a sequence. The default implementation checks `is_mapping()` or `is_sequence()`.
///  - [`is_mapping(&self) -> bool`](YamlDocAccess::is_mapping): Determines whether the node represents a mapping.
///  - [`is_sequence(&self) -> bool`](YamlDocAccess::is_sequence): Determines whether the node represents a sequence.
///  - [`is_tagged(&self) -> bool`](YamlDocAccess::is_tagged): Determines whether the node represents has a tag.
///  - [`is_binary_schema(&self) -> bool`](YamlDocAccess::is_binary_schema): Determines whether the node represents has a `!!binary` tag.
///  ## Accessor Methods
///  These methods include both immutable and mutable access patterns to the underlying data types:
///  - [`as_bool(&self) -> Option<bool>`](YamlDocAccess::as_bool): Retrieves the value as a boolean if applicable.
///  - [`as_bool_mut(&mut self) -> Option<&mut bool>`](YamlDocAccess::as_bool_mut): Mutable access to the boolean value.
///  - [`as_i64(&self) -> Option<i64>`](YamlDocAccess::as_i64): Retrieves the value as a 64-bit integer if applicable.
///  - [`as_i64_mut(&mut self) -> Option<&mut i64>`](YamlDocAccess::as_i64_mut): Mutable access to the integer value.
///  - [`as_f64(&self) -> Option<f64>`](YamlDocAccess::as_f64): Retrieves the value as a 64-bit floating-point number if applicable.
///  - [`as_f64_mut(&mut self) -> Option<&mut f64>`](YamlDocAccess::as_f64_mut): Mutable access to the floating-point value.
///  - [`as_sequence(&self) -> Option<&NodeSequence<Self::Node>>`](YamlDocAccess::as_sequence): Retrieves a reference to the value as a sequence if applicable.
///  - [`as_sequence_mut(&mut self) -> Option<&mut NodeSequence<Self::Node>>`](YamlDocAccess::as_sequence_mut): Mutable access to the sequence value.
///  - [`as_mapping(&self) -> Option<&NodeMapping<'input, Self::Node>>`](YamlDocAccess::as_mapping): Retrieves a reference to the value as a mapping if applicable.
///  - [`as_mapping_mut(&mut self) -> Option<&NodeMapping<'input, Self::Node>>`](YamlDocAccess::as_mapping_mut): Mutable access to the mapping value.
///  - [`as_str(&self) -> Option<&str>`](YamlDocAccess::as_str): Retrieves the value as a string slice if applicable.
///  - [`as_str_mut(&mut self) -> Option<&mut str>`](YamlDocAccess::as_str_mut): Mutable access to the string value.
///  - [`get_tag(&self) -> Option<Tag>`](YamlDocAccess::get_tag): Retrieves the YAML tag associated with the node if applicable.
///  - [`get_type(&self) -> NodeType`](YamlDocAccess::get_type): Returns a simplified [`NodeType`] of the given node.
///  - [`get_size(&self) -> usize`](YamlDocAccess::get_size): Returns a size of node.
///
///  ## Conversion Methods
///  These methods consume the node and attempt to convert it into specific types:
///  - [`into_bool(self) -> Option<bool>`](YamlDocAccess::into_bool): Converts the node into a boolean if possible.
///  - [`into_string(self) -> Option<String>`](YamlDocAccess::into_string): Converts the node into a `String` if possible.
///  - [`into_cow(self) -> Option<Cow<'input, str>>`](YamlDocAccess::into_cow): Converts the node into a `Cow` string if possible.
///  - [`into_f64(self) -> Option<f64>`](YamlDocAccess::into_f64): Converts the node into a floating-point value if possible.
///  - [`into_i64(self) -> Option<i64>`](YamlDocAccess::into_f64): Converts the node into an integer value if possible.
///  - [`into_mapping(self) -> Option<NodeMapping<'input, Self::Node>>`](YamlDocAccess::into_mapping): Converts the node into a mapping if possible.
///  - [`into_sequence(self) -> Option<NodeSequence<Self::Node>>`](YamlDocAccess::into_sequence): Converts the node into a sequence if possible.
///  - [`take(&mut self) -> Self`](YamlDocAccess::take): Gets the node out and replaces it with a default value.
pub trait YamlDocAccess<'input>: Clone {
    /// Type of node used in Sequence or Mapping
    type OutNode: Clone;
    /// Type of sequence node being used.
    type SequenceNode;
    /// Type of mapping node being used.
    type MappingNode;

    /// Determines whether the current node is a bad value.
    ///
    /// # Example
    /// ```
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    /// let bad_value = Yaml::<f64>::bad_value();
    ///
    /// assert!(bad_value.is_bad_value());
    ///```
    fn is_bad_value(&self) -> bool {
        matches!(self.get_type(), NodeType::Bad)
    }

    /// Determines whether the current node is a null value.
    ///
    /// # Example
    /// ```
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    ///
    /// let nul = Yaml::<f64>::null();
    /// assert!(nul.is_null());
    ///```
    fn is_null(&self) -> bool {
        matches!(self.get_type(), NodeType::Null)
    }

    /// Determines whether the current node is a string.
    ///
    /// # Example
    /// ```
    /// use std::borrow::Cow;
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    /// let str = Yaml::from("yes.");
    ///
    /// assert!(str.is_string());
    ///```
    fn is_string(&self) -> bool {
        matches!(self.get_type(), NodeType::Text)
    }

    /// Determines whether the current node is a boolean value.
    ///
    /// # Example
    /// ```
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    /// let boolean = Yaml::from(false);
    ///
    /// assert!(boolean.is_bool());
    ///```
    fn is_bool(&self) -> bool {
        matches!(self.get_type(), NodeType::Bool)
    }
    /// Determines whether the current node is a floating point value.
    ///
    /// # Example
    /// ```
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    /// let fp = Yaml::from(3.14);
    ///
    /// assert!(fp.is_floating_point());
    ///```
    fn is_floating_point(&self) -> bool {
        matches!(self.get_type(), NodeType::FloatingPoint)
    }
    /// Determines whether the current node is an integer point value.
    ///
    /// # Example
    /// ```
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    /// let bad_value = Yaml::from(12);
    ///
    /// assert!(bad_value.is_integer());
    ///```
    fn is_integer(&self) -> bool {
        matches!(self.get_type(), NodeType::Integer)
    }

    ///
    /// Checks if the collection is non-empty.
    ///
    /// This method determines whether the collection contains
    /// at least one element. It will return false if the node is not a collection or an empty
    /// collection.
    fn is_non_empty_collection(&self) -> bool;

    /// Checks if the node is a collection (i.e. a mapping or a sequence).
    fn is_collection(&self) -> bool {
        matches!(self.get_type(), NodeType::Sequence | NodeType::Mapping)
    }

    ///
    /// Determines if the implementing object represents a mapping.
    ///
    /// # Example
    ///
    /// ```rust
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    ///
    /// let example = Yaml::from(true);
    /// assert!(!example.is_mapping());
    /// ```
    fn is_mapping(&self) -> bool {
        matches!(self.get_type(), NodeType::Mapping)
    }

    ///
    /// Determines if the implementing object represents a sequence.
    /// Returning `true` if it's a sequence, and `false` otherwise.
    ///
    /// # Example
    ///
    /// ```rust
    /// use yam_core::prelude::{Yaml, YamlData, YamlDocAccess, YamlScalar};
    ///
    /// let example = Yaml(YamlData::Sequence(vec![
    ///     Yaml::from(1), Yaml::from(2)
    /// ]));
    /// assert!(example.is_sequence());
    /// ```
    fn is_sequence(&self) -> bool {
        matches!(self.get_type(), NodeType::Sequence)
    }

    /// Determines if the implementing object is a tagged node.
    /// Returning `true` if node has a tag, and `false` otherwise.
    ///
    /// # Example
    /// ```rust
    /// use std::borrow::Cow;
    /// use yam_core::prelude::{Yaml, YamlDocAccess ,Tag, YamlData};
    ///
    /// let yaml : Yaml = Yaml(YamlData::Tagged(Cow::Owned(Tag::new("test", "???")), Box::new(Yaml::from_bool(true))));
    /// assert!(yaml.is_tagged());
    /// ```
    fn is_tagged(&self) -> bool;

    /// Determines if the implementing object is a `binary schema` node.
    /// Returning `true` if node has a binary schema tag, and `false` otherwise.
    /// # Example
    /// ```rust
    /// use std::borrow::Cow;
    /// use yam_core::prelude::{Yaml, YamlDocAccess ,Tag, YamlData};
    ///
    /// let yaml : Yaml = Yaml(
    ///     YamlData::Tagged(
    ///         Cow::Owned(Tag::binary_schema()),
    ///         Box::new(Yaml::from_str("atarst")),
    ///     )
    /// );
    /// assert!(yaml.is_binary_schema());
    /// ```
    fn is_binary_schema(&self) -> bool {
        matches!(self.get_tag(), Some(x) if x.is_binary_schema())
    }

    /// Attempts to interpret the current instance as a boolean value.
    fn as_bool(&self) -> Option<bool>;

    /// Provides a mutable reference to the inner boolean value if the type supports it.
    ///
    /// This method attempts to convert the current instance into a mutable reference
    /// to a boolean (`bool`) if the type allows such a conversion. If the conversion
    /// is not possible, it returns `None`.
    fn as_bool_mut(&mut self) -> Option<&mut bool>;

    /// Converts the value of the implementing type to an `i64`, if possible.
    fn as_i64(&self) -> Option<i64>;

    /// Provides a mutable reference to the inner `i64` value if the type supports it.
    ///
    /// This method attempts to convert the current instance into a mutable reference
    /// to an i64 if the type allows such a conversion. If the conversion
    /// is not possible, it returns `None`.
    fn as_i64_mut(&mut self) -> Option<&mut i64>;

    /// Converts the value of the implementing type to a `f64`, if possible. Otherwise, returns
    /// `None`.
    fn as_f64(&self) -> Option<f64>;

    /// Provides a mutable reference to the inner `f64` value if the type supports it.
    ///
    /// This method attempts to convert the current instance into a mutable reference
    /// to an `f64 ` if the type allows such a conversion. If the conversion
    /// is not possible, it returns `None`.
    fn as_f64_mut(&mut self) -> Option<&mut f64>;

    /// Returns an optional reference to the sequence of nodes (`NodeSequence`).
    ///
    /// This method provides a way to access the underlying sequence of nodes if it exists,
    /// for the current instance. If the instance does not contain a sequence of nodes,
    /// `None` is returned.
    ///
    /// # Errors
    /// If calling `as_sequence` on a non-mapping node.
    fn as_sequence(&self) -> Result<&Self::SequenceNode, YamlAccessError>;

    /// Returns a mutable reference to the sequence of nodes (`NodeSequence`).
    ///
    /// This method provides a way to access the underlying sequence of nodes if it exists,
    /// for the current instance. If the instance does not contain a sequence of nodes,
    /// `None` is returned.
    ///
    /// # Errors
    /// If calling `as_sequence_mut` on a non-sequence node.
    fn as_sequence_mut(&mut self) -> Result<&mut Self::SequenceNode, YamlAccessError>;

    /// Returns an optional reference to the mapping of nodes (`NodeMapping`).
    ///
    /// This method provides a way to access the underlying mapping of nodes if it exists,
    /// for the current instance. If the instance does not contain a sequence of nodes,
    /// `None` is returned.
    ///
    /// # Errors
    /// If calling `as_mapping` on a non-mapping node.
    fn as_mapping(&self) -> Result<&Self::MappingNode, YamlAccessError>;

    /// Returns a mutable reference to the mapping of nodes (`NodeMapping`).
    ///
    /// This method provides a way to access the underlying mapping of nodes if it exists,
    /// for the current instance. If the instance does not contain a sequence of nodes,
    /// `None` is returned.
    ///
    /// # Errors
    /// If calling `as_mapping_mut` on a non-mapping node.
    fn as_mapping_mut(&mut self) -> Result<&mut Self::MappingNode, YamlAccessError>;

    /// Converts the current instance into an `Option` containing a string slice (`&str`).
    fn as_str(&self) -> Option<&str>;

    /// Returns a mutable reference `Option` containing an underlying string slice (`&str`).
    fn as_str_mut(&mut self) -> Option<&mut str>;

    /// Provides mutable access to the sequence within the implementing type.
    ///
    /// # Safety
    /// Calling this on a non-sequence node is undefined-behavior.
    unsafe fn sequence_mut(&mut self) -> &mut Self::SequenceNode;

    #[doc(hidden)]
    /// Provides unsafe access to the sequence without checking the node.
    ///
    /// # Safety
    /// Calling this on a non-sequence node is undefined-behavior.
    unsafe fn sequence(&self) -> &Self::SequenceNode;

    #[doc(hidden)]
    /// Provides unsafe mutable access to the mapping without checking the node.
    ///
    /// # Safety
    /// Calling this on a non-mapping node is undefined-behavior.
    unsafe fn mapping_mut(&mut self) -> &mut Self::MappingNode;

    #[doc(hidden)]
    /// Provides unsafe access to the mapping without checking the node.
    ///
    /// # Safety
    /// Calling this on a non-mapping node is undefined-behavior.
    unsafe fn mapping(&self) -> &Self::MappingNode;

    /// Retrieves the `Tag` associated with the current instance, if it exists.
    ///
    /// # Returns
    ///
    /// * `Option<Tag>` - Returns `Some(Tag)` if a tag is present, otherwise `None`.
    ///
    /// This method is useful for checking or retrieving metadata or identifiers
    /// tied to the instance.
    ///
    fn get_tag(&self) -> Option<Tag>;

    /// Retrieves the type of the current node.
    ///
    /// This method returns the `NodeType` of the node on which it is called.
    /// The `NodeType` can represent different kinds of nodes, allowing
    /// consumers of this method to determine the specific type or purpose
    /// of the node.
    ///
    /// # Example
    /// ```rust
    /// use yam_core::prelude::{NodeType, Yaml, YamlDocAccess};
    ///
    /// let node = Yaml::from(32i64);
    /// let node_type = node.get_type();
    /// assert_eq!(node_type, NodeType::Integer);
    /// ```
    fn get_type(&self) -> NodeType;

    /// Retrieves the size of the current node.
    ///
    /// This method returns the size of node.
    fn get_size(&self) -> usize;

    /// Converts the value of the type implementing this method into an `Option<bool>`.
    ///
    /// # Returns
    /// - `Some(true)` or `Some(false)` if the conversion is successful,
    ///   depending on the implementation.
    /// - `None` if the conversion is not possible or represents an invalid state.
    ///
    fn into_bool(self) -> Option<bool> {
        self.as_bool()
    }

    /// Converts the value of the type implementing this method into an `Option<String>`.
    ///
    /// # Returns
    /// - `Some(String)` if the conversion is successful,
    ///   depending on the implementation.
    /// - `None` if the conversion is not possible or represents an invalid state.
    ///
    fn into_string(self) -> Option<String>;

    /// Converts the value of the type implementing this method into an `Option<String>`.
    ///
    /// # Returns
    /// - `Some(String)` if the conversion is successful,
    ///   depending on the implementation.
    /// - `None` if the conversion is not possible or represents an invalid state.
    ///
    fn into_cow(self) -> Option<Cow<'input, str>>;

    /// Converts the value of the implementing type into an `Option<f64>`.
    ///
    /// This function is particularly useful when working with types that may need
    /// to be represented as `f64` for numerical computations or interoperability.
    ///
    fn into_f64(self) -> Option<f64> {
        self.as_f64()
    }

    /// Converts the value of the implementing type into an `Option<i64>`.
    ///
    /// This function is particularly useful when working with types that may need
    /// to be represented as `f64` for numerical computations or interoperability.
    ///
    fn into_i64(self) -> Option<i64> {
        self.as_i64()
    }

    ///  Converts the current structure into a `NodeMapping`, if possible.
    ///
    ///  This function attempts to transform the current object into a `NodeMapping` type,
    ///  which is a specific representation of node data used within the system. If the
    ///  conversion is not possible, the function will return `None`.
    ///
    ///  # Usage
    ///   This function is typically invoked on types that implement the necessary
    ///   conversion logic to map their internal representation into a `NodeMapping`.
    ///   Ensure that the type supports the conversion before calling this method to
    ///   avoid receiving `None`.
    ///  # See also
    ///   [`YamlDocAccess::is_mapping`]
    fn into_mapping(self) -> Option<Self::MappingNode>;

    ///  Converts the current structure into a `NodeSequence`, if possible.
    ///
    ///  This function attempts to transform the current object into a `NodeSequence` type,
    ///  which is a specific representation of node data used within the system. If the
    ///  conversion is not possible, the function will return `None`.
    ///
    ///  # Usage
    ///   This function is typically invoked on types that implement the necessary
    ///   conversion logic to map their internal representation into a `NodeMapping`.
    ///   Ensure that the type supports the conversion before calling this method to
    ///   avoid receiving `None`.
    ///
    /// # See also
    ///   [`YamlDocAccess::is_sequence`]
    ///
    fn into_sequence(self) -> Option<Self::SequenceNode>;

    ///
    /// Converts the current instance into a tagged version of itself.
    ///
    /// This function associates the given `tag` with the instance and returns
    /// the new tagged instance. The tagged instance retains all the original
    /// properties along with the added tag.
    ///
    ///
    /// # Attributes
    /// - `#[must_use]`: This function is annotated with `#[must_use]`, meaning the
    ///   returned tagged instance must be used. Ignoring the returned value
    ///   will result in a compiler warning.
    #[must_use]
    fn into_tagged(self, tag: Cow<'input, Tag>) -> Self;

    ///
    /// Consumes the current value, leaving the object in an uninitialized or default state,
    /// and returns an instance of `Self` that represents the previous state of the object.
    ///
    /// # Returns
    /// A new instance of `Self` containing the previous state of the object.
    ///
    /// # Notes
    /// - This method has the `#[must_use]` attribute, meaning the return value must be used;
    ///   otherwise, a compiler warning will be issued.
    /// - After calling this method, the current instance may no longer hold meaningful data,
    ///   depending on the implementation.
    ///
    /// # Example
    /// ```rust
    /// use yam_core::prelude::*;
    ///
    /// let mut value = Yaml::from(true);
    /// let previous_value = value.take();
    ///
    /// assert_eq!(previous_value, Yaml(YamlData::Scalar(YamlScalar::Bool(true))));
    /// assert_eq!(value, Yaml::bad_value());
    /// ```
    #[must_use]
    fn take(&mut self) -> Self {
        core::mem::replace(self, Self::bad_value())
    }

    ///
    /// Constructs an instance of `Self` using a bad or default value.
    ///
    /// # Attributes
    /// - `#[must_use]`: Caller must use this return value or the warning will be emitted.
    ///
    /// # Parameters
    /// - `_span: Span`: A `Span` parameter that gives the bad element _span.
    ///
    /// # Returns
    /// An instance of `Self` created using the `Self::bad_value()` method,
    /// which represents a bad or default value.
    ///
    /// # Note
    /// Since the provided parameter `_: Span` is unused, this function might
    /// not utilize it for any meaningful computation.
    #[must_use]
    fn bad_span_value(_span: Span) -> Self;

    ///
    /// This method represents a constructor or initializer for creating an instance of `Self`
    /// that represents a "bad" or invalid value.
    ///
    /// # Attributes
    /// - `#[must_use]`: Caller must use this return value or the warning will be emitted.
    ///
    /// # Note
    /// The specific meaning of "bad" or "invalid" depends on the implementation
    /// within the type that provides this method.
    ///
    #[must_use]
    #[inline]
    fn bad_value() -> Self {
        Self::bad_span_value(Span::default())
    }

    /// Creates a new instance of the type with a "null" value.
    ///
    /// This function is typically used to indicate an empty value.
    ///
    /// # Example
    /// ```rust
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    ///
    /// let value : Yaml = Yaml::null();
    /// assert!(value.is_null())
    /// ```
    fn null() -> Self;

    #[must_use]
    /// Creates a new instance of the type from a `bool` value.
    ///
    /// This function is typically used to initialize the type to bool scalar.
    ///
    /// # Example
    /// ```rust
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    ///
    /// let value : Yaml = Yaml::from_bool(true);
    /// assert!(value.is_bool())
    /// ```
    fn from_bool(b: bool) -> Self;

    #[must_use]
    /// Creates a new string scalar from a char value.
    ///
    /// # Example
    /// ```rust
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    ///
    /// let value : Yaml = Yaml::from_char('b');
    /// assert!(value.is_string())
    /// ```
    fn from_char(chr: char) -> Self;

    #[must_use]
    /// Creates a new instance of the type from a char value.
    ///
    /// # Example
    /// ```rust
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    ///
    /// let value : Yaml = Yaml::from_string("32".to_string());
    /// assert!(value.is_string())
    /// ```
    fn from_string(input: impl Into<String>) -> Self;

    #[must_use]
    /// Creates a new string scalar from a slice.
    ///
    /// # Example
    /// ```rust
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    ///
    /// let value : Yaml = Yaml::from_str("32");
    /// assert!(value.is_string())
    /// ```
    fn from_str(input: &'input str) -> Self;

    #[must_use]
    /// Creates a new instance of the type from a float value.
    ///
    /// # Example
    /// ```rust
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    ///
    /// let value : Yaml = Yaml::from_str("32");
    /// assert!(value.is_string())
    /// ```
    fn from_float(input: impl Into<f64>) -> Self;

    #[must_use]
    /// Creates a new integer scalar from a value convertible into `i64`.
    ///
    /// # Example
    /// ```rust
    /// use yam_core::prelude::{Yaml, YamlDocAccess};
    ///
    /// let value : Yaml = Yaml::from_integer(32);
    /// assert!(value.is_integer())
    /// ```
    fn from_integer(input: impl Into<i64>) -> Self;

    ///
    /// Sets the starting marker for the current instance.
    ///
    /// # Parameters
    /// - `_marker: Marker`: A placeholder for a marker that signifies the starting point.
    ///   This parameter is currently unused in the method's implementation.
    ///
    /// # Returns
    /// - `Self`: Returns the instance of the current type unchanged.
    ///
    /// # Attributes
    /// - `#[must_use]`: Indicates that the return value of this method must be used,
    ///   as it likely holds significance in the context it is called.
    ///
    /// Note: While the `Marker` parameter is unused within the method, it might
    /// be included for future implementation or API design purposes.
    ///
    #[must_use]
    fn with_start(self, _marker: Marker) -> Self {
        self
    }

    ///
    /// Sets the ending marker for the current instance.
    ///
    /// # Parameters
    /// - `_marker: Marker`: A placeholder for a marker that signifies the ending point.
    ///   This parameter is currently unused in the method's implementation.
    ///
    /// # Returns
    /// - `Self`: Returns the instance of the current type unchanged.
    ///
    /// # Attributes
    /// - `#[must_use]`: Indicates that the return value of this method must be used,
    ///   as it likely holds significance in the context it is called.
    ///
    /// Note: While the `Marker` parameter is unused within the method, it might
    /// be included for future implementation or API design purposes.
    ///
    #[must_use]
    fn with_end(self, _marker: Marker) -> Self {
        self
    }

    ///
    /// Sets the ending marker for the current instance.
    ///
    /// # Parameters
    /// - `_marker: Marker`: A placeholder for a marker that signifies the ending point.
    ///   This parameter is currently unused in the method's implementation.
    ///
    /// # Returns
    /// - `Self`: Returns the instance of the current type unchanged.
    ///
    /// # Attributes
    /// - `#[must_use]`: Indicates that the return value of this method must be used,
    ///   as it likely holds significance in the context it is called.
    ///
    /// Note: While the `Marker` parameter is unused within the method, it might
    /// be included for future implementation or API design purposes.
    ///
    #[must_use]
    fn with_span(self, _span: Span) -> Self {
        self
    }
}

///
///
///  A data structure representing an entry in a YAML file, consisting of a key-value pair.
///
///  The `YamlEntry` struct is generic over the type `T`, which represents the type of the key and
///  value. The generic type `T` must implement the `Clone` trait to ensure the key and value
///  can be duplicated as needed.
///
///  The struct also includes a marker field, `_marker`, utilizing `PhantomData` to associate
///  a specific lifetime `'input` with the `YamlEntry`. This is useful for ensuring that any
///  references within the key or value maintain proper lifetimes.
///
///  # Type Parameters
///  - `'input`: Lifetime parameter used by the `_marker` field to link the `YamlEntry` instance
///    with a specific lifetime context.
///  - `T`: Generic type representing the key and value in the YAML entry. It must implement `Clone`.
#[derive(Debug, Clone, PartialEq)]
pub struct YamlEntry<'input, T> {
    /// Represents the key of the YAML entry. It is of type `T`.
    pub key: T,
    /// Represents the value of the YAML entry. It is of type `T`.
    pub value: T,
    _marker: PhantomData<&'input ()>,
}

impl<T: Clone> YamlEntry<'_, T> {
    /// Creates a new `YamlEntry` with the given key and value.
    ///
    /// # Parameters
    ///
    /// - `key`: The key for the YAML entry.
    /// - `value`: The value associated with the key in the YAML entry.
    ///
    /// # Returns
    ///
    /// A new instance of `YamlEntry` containing the specified key and value.
    pub fn new(key: T, value: T) -> Self {
        YamlEntry {
            key,
            value,
            _marker: PhantomData,
        }
    }
}

/// Trait shared by collection to determine if the container is empty.
pub trait IsEmpty: Clone {
    /// Returns `true` if the collection is empty. `false` otherwise.
    fn is_collection_empty(&self) -> bool;
}

/// Trait used to ensure same API access in [`YamlDocAccess`] for various
/// string representations.
pub trait ToMutStr<'a> {
    /// Returns current representation as a mutable [`str`] value
    fn as_mut_str(&mut self) -> &mut str;
    /// Returns current representation as an immutable [`str`] value
    fn as_str(&self) -> &str;
    /// Converts `input` that implements `Into<String>` into this.
    fn from_string(input: impl Into<String>) -> Self;
    /// Converts a borrowed [`&str`] into this.
    fn from_str(input: &'a str) -> Self;
    /// Converts current representation into a growable [`String`]
    fn into_string(self) -> String;
    /// Converts current representation into a Copy On Write value.
    fn into_cow(self) -> Cow<'a, str>;
}

impl<'a> ToMutStr<'a> for Cow<'a, str> {
    fn as_mut_str(&mut self) -> &mut str {
        self.to_mut()
    }

    fn as_str(&self) -> &str {
        self.as_ref()
    }

    fn from_string(input: impl Into<String>) -> Self {
        Cow::Owned(input.into())
    }

    fn from_str(input: &'a str) -> Self {
        Cow::Borrowed(input)
    }

    fn into_string(self) -> String {
        Cow::into_owned(self)
    }

    fn into_cow(self) -> Cow<'a, str> {
        self
    }
}

impl ToMutStr<'static> for String {
    fn as_mut_str(&mut self) -> &mut str {
        self
    }

    fn as_str(&self) -> &str {
        self
    }

    fn from_string(input: impl Into<String>) -> Self {
        input.into()
    }

    fn from_str(input: &'static str) -> Self {
        String::from(input)
    }

    fn into_string(self) -> String {
        self
    }

    fn into_cow(self) -> Cow<'static, str> {
        Cow::Owned(self)
    }
}

impl<T> IsEmpty for Vec<T>
where
    T: Clone,
{
    fn is_collection_empty(&self) -> bool {
        self.is_empty()
    }
}

impl<T> IsEmpty for LinkedList<T>
where
    T: Clone,
{
    fn is_collection_empty(&self) -> bool {
        self.is_empty()
    }
}

impl<K, V> IsEmpty for BTreeMap<K, V>
where
    K: Clone,
    V: Clone,
{
    fn is_collection_empty(&self) -> bool {
        self.is_empty()
    }
}

/// Trait used to handle integer and float conversions in [`YamlDocAccess`].
pub trait ToMut<T>
where
    T: Copy,
{
    /// Converts this representation into a mutable instance.
    fn as_mut_val(&mut self) -> &mut T;
    /// Converts this representation into an owned instance.
    fn as_owned(&self) -> T;
    /// Turns this representation into an instance.
    fn into_owned(input: T) -> Self;
}

impl ToMut<i64> for i64 {
    #[inline]
    fn as_mut_val(&mut self) -> &mut i64 {
        self
    }

    #[inline]
    fn as_owned(&self) -> i64 {
        *self
    }

    #[inline]
    fn into_owned(input: i64) -> Self {
        input
    }
}

impl ToMut<f64> for f64 {
    #[inline]
    fn as_mut_val(&mut self) -> &mut f64 {
        self
    }

    #[inline]
    fn as_owned(&self) -> f64 {
        *self
    }

    #[inline]
    fn into_owned(input: f64) -> Self {
        input
    }
}

/// Structure for formatting `YamSerializer` into string
#[derive(Debug, PartialEq)]
pub struct YamFormatter {
    /// Limit depth
    ///
    /// Once reached the doc will default for `flow`.
    pub block_depth_limit: u32,

    /// Preferred string length
    ///
    /// Once exceeded the doc will turn into multi-line string.
    pub pref_string_length: u32,

    /// Preferred indent length
    indent_len: u32,

    /// How to format null
    pub(crate) null_format: Cow<'static, str>,

    /// How to format a string in block style
    pub block_preferred_style: ScalarType,

    /// How to format a string in a root
    pub root_preferred_style: ScalarType,

    /// How to format a string in block style
    pub flow_string_style: FlowStyle,

    /// How to format the string keys in maps.
    pub key_preferred_style: ScalarType,

    /// Whether to prefer string to fit in a single line
    pub compact_strings: bool,

    /// What is the default style for the Root element
    pub root_style: YamlStyle,
}

impl Default for YamFormatter {
    fn default() -> Self {
        Self {
            block_depth_limit: 0,
            pref_string_length: 80,
            indent_len: 2,
            null_format: Cow::Borrowed(""),
            block_preferred_style: ScalarType::Plain,
            root_preferred_style: ScalarType::DoubleQuote,
            flow_string_style: FlowStyle::DoubleQuote,
            key_preferred_style: ScalarType::Plain,
            compact_strings: false,
            root_style: YamlStyle::default(),
        }
    }
}
impl YamFormatter {
    #[must_use]
    /// Returns the pretty YAML formatting that looks like standard
    /// YAML documents.
    pub fn pretty() -> Self {
        Self {
            block_depth_limit: 10,
            pref_string_length: 80,
            indent_len: 2,
            null_format: Cow::Borrowed("null"),
            block_preferred_style: ScalarType::Plain,
            root_preferred_style: ScalarType::DoubleQuote,
            flow_string_style: FlowStyle::DoubleQuote,
            key_preferred_style: ScalarType::Plain,
            compact_strings: false,
            root_style: YamlStyle::default(),
        }
    }

    #[must_use]
    /// Returns the pretty YAML formatting that looks like standard
    /// a JSON-like documents. It will still serialize tags and aliases.
    pub fn json() -> Self {
        Self {
            block_depth_limit: 0,
            pref_string_length: 80,
            indent_len: 2,
            null_format: Cow::Borrowed("null"),
            block_preferred_style: ScalarType::DoubleQuote,
            root_preferred_style: ScalarType::DoubleQuote,
            flow_string_style: FlowStyle::DoubleQuote,
            key_preferred_style: ScalarType::DoubleQuote,
            compact_strings: true,
            root_style: YamlStyle::Flow,
        }
    }

    /// Chooses how the null will be formatted.
    #[inline]
    pub fn set_null_format(&mut self, fmt: NullFormat) {
        self.null_format = fmt.to_null_string();
    }
}

/// Styles that are usable in YAML flow context.
#[derive(Debug, Copy, Clone, PartialEq)]
pub enum FlowStyle {
    /// Unquoted flow strings e.g. `[foo, bar]`
    Plain,
    /// Double-quoted flow strings e.g. `["foo", "bar"]`. Default for JSON.
    DoubleQuote,
    /// Single-quoted flow strings e.g. `['foo', 'bar']`.
    SingleQuote,
}

impl FlowStyle {
    pub(crate) fn to_scalar_type(self) -> ScalarType {
        match self {
            FlowStyle::Plain => ScalarType::Plain,
            FlowStyle::DoubleQuote => ScalarType::DoubleQuote,
            FlowStyle::SingleQuote => ScalarType::SingleQuote,
        }
    }
}

#[derive(Eq, PartialEq, Copy, Clone, Debug, Default)]
#[repr(u8)]
/// Style of the document
pub enum YamlStyle {
    /// Block style of the overall YAML document
    /// ```yaml
    /// - a: b
    ///   c: d
    /// ```
    #[default]
    Block = 1,
    /// Flow style of the overall YAML document. Roughly corresponds to JSON
    /// ```yaml
    /// [a: b, c: d]
    /// ```
    Flow = 2,
    /// Explicit block style where most nodes will be Block and Keys of Maps are in explicit form.
    /// ```yaml
    /// - ? a
    ///   : b
    ///   ? c
    ///   : d
    Explicit = 3,
}

/// NullFormat represents ways how to format `null`.
#[derive(Debug, Copy, Clone, Default)]
pub enum NullFormat {
    #[default]
    /// Null that has corresponds to JSON null
    /// ```yaml
    /// example: null
    /// ```
    JsonNull,
    /// Null that has a schema built in.
    /// ```yaml
    /// example: !!null null
    /// ```
    TaggedYaml,
    /// Null that's just an empty YAML.
    /// ```yaml
    /// example: # the value of null key is null.
    /// ```
    Plain,
    /// Null used in Yaml 1.1 i.e.
    /// ```yaml
    /// example: ~
    /// ```
    OldYaml,
}

impl NullFormat {
    #[must_use]
    pub(crate) fn to_null_string(self) -> Cow<'static, str> {
        match self {
            NullFormat::JsonNull => Cow::Borrowed("null"),
            NullFormat::TaggedYaml => Cow::Borrowed("!!null null"),
            NullFormat::Plain => Cow::Borrowed(""),
            NullFormat::OldYaml => Cow::Borrowed("~"),
        }
    }
}
