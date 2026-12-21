#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]
//! # Yam Core
//! `yam-core` is the integration for the [Saphyr-rs](https://docs.rs/saphyr/latest/saphyr/) derived parser
//! that brings with it goodies like Serde integration and various YAML nodes.
//!
//! YAML is frequently used open-standard format that is meant to be easily readable
//! and editable by humans - making it very popular for configuration files.
//! It consists of scalar values, lists or maps and looks like this:
//!
//! ```yaml
//! message: "Hello World"
//! frobnication: 3.02
//! frobnication_curve: [2, 11, 13]
//! tuning: true
//! ```
//!
//! This crate allows you to deal with YAML in few ways.
//! - *Strongly typed Rust structure.* You have a Rust structure to which the YAML should correspond to,
//!   more or less.
//! - *Loosely typed definition.* You need to check YAML data for validity before conversion it. Or the
//!   structure is not known at compile time. Alternatively you need to fix the YAML data before proper conversion.
//!
//! ## Strongly typed data
//!
//! This should be the default usage when possible. To use it, just ensure your input YAML string corresponds
//! to your structure.
//!
//! ```rust
//! use yam_core::from_str;
//! use serde::{Serialize, Deserialize};
//!
//! #[derive(Serialize, Deserialize)]
//! pub struct Person {
//!     pub name: String,
//! }
//!
//! let peep : Person = from_str("name: Alice").expect("Expected valid YAML");
//! assert_eq!(peep.name, "Alice");
//! ```
//!
//! By invoking the `yam_core::from_str` on a string, the deserializer will try to convert the found
//! YAML structure directly into any type that implements Serde's `Deserialize` (like `Vec`, `HashMap`
//! and any `enum`/`struct` annotated with `#[derive(Deserialize)]`).
//!
//! ## Operating on untyped data
//!
//! You can also opt into working with untyped data. Currently supported is `Yaml` node is a
//! mix of owned and borrowed data `Yaml` node is an enum made of:
//! ```ignore
//!
//! enum Yaml {
//!     BadValue, // error
//!     Scalar(YamlScalar), // one of string, double, integer, boolean or null
//!     Sequence(Vec<Yaml>), // list of other YAML nodes
//!     Mapping(Vec<{key: Yaml, value: Yaml}>), // mapping of key to values
//!     Tagged(Option<Tag>, Box<Yaml>), // For the few nodes that have a Tag
//! }
//! ```
//!
//! To convert a string with a Yaml node, you must call into `yam_core::from_str` on a node that
//! implements `Serialize`.
//!
//! ```rust
//! use yam_core::prelude::Yaml;
//!
//! let val : Yaml = yam_core::from_str("rgb: [244, 33, 3]").unwrap();
//! assert_eq!(val["rgb"][0], 244);
//! assert_eq!(val["rgb"][1], 33);
//! assert_eq!(val["rgb"][3], 3);
//! ```
//! Once you have the `Yaml` node you can use indexes to borrow a value. YAML sequences can only be indexed
//! by an integer, while YAML mapping could be indexed by any YAML node. Currently only string and
//! integer indices are allowed in mapping. Integer indices work, because by default map is stored
//! as a vector of entries (i.e. key-value pairs).
//!
//! # Creating YAML from structures
//!
//! A YAML from a structure you pass a reference implementing `Serialize`
//! into `yam_core::to_string`.
//!
//! ```rust
//! use serde::{Deserialize, Serialize};
//! use std::fmt::Error;
//! use yam_core::to_string;
//!
//! #[derive(Serialize, Deserialize)]
//! struct Address {
//!     street: String,
//!     city: String,
//! }
//!
//!
//! fn main() -> Result<(), Error> {
//!     let string = to_string(&Address {
//!         street: "1st Street".to_string(),
//!         city: "Neo York".to_string(),
//!     })?;
//!     println!("{string}");
//!     Ok(())
//! }
//! ```
//!
//! This will try to format YAML as plainly as possible. If you need a specific formatting for YAML
//! you might need to use `yam_core::to_formatted_string`.
//!
//! # Usage
//! To add [yam-core](https://github.com/Ygg01/yam-rs) to your project’s `Cargo.toml`:
//!
//! ```sh
//! cargo add yam-core
//! ```
//!
//! # Serde integration
//! By default the crate is integrated with [`serde_core`](https://docs.rs/serde_core/latest/serde_core/) the `no_std` version of [`serde`](https://docs.rs/serde/latest/serde/).
//! If you don't need serde integration but want to load/emit YAML ensure your `Cargo.toml` turns them off:
//!
//! ```toml
//! [dependencies]
//! yam-core = { version = "0.3.0", default-features = false, features = [] }
//! ```
//!
#![no_std]
extern crate alloc;
extern crate core;

use alloc::boxed::Box;
use alloc::string::String;
use core::fmt::{Display, Error, Formatter};
use serde_core::de::StdError;
use serde_core::{Deserialize, Serialize};
use yam_parser::{ErrorCode, Span};

pub mod emitter;
pub mod node;
pub mod prelude;

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub mod serde;

use crate::node::Yaml;
use crate::prelude::{ToMut, ToMutStr, YamFormatter};
use crate::serde::yaml_node::ser::YamPhantomSerializer;
use crate::serde::{de, ser};

/// Deserialize an instance of type `T` from a YAML input string.
///
/// # Errors
///
/// This function returns a `DeYamlError` if any errors occur during the conversion.
/// It can fail due to structure `T` not matching the YAML string or a field could be missing,
/// or the binary representation not being correct base64 decoding.
///
/// # Examples
///
/// ```rust
/// use yam_core::{from_str, YamErr};
/// use serde::Deserialize;
///
/// #[derive(Deserialize, Debug)]
/// struct Config {
///     field: String,
///     value: i32,
/// }
///
/// let yaml_input = r#"
/// field: "example"
/// value: 42
/// "#;
///
/// let result: Result<Config, YamErr> = from_str(yaml_input);
/// match result {
///     Ok(config) => {
///         assert_eq!(config.field, "example");
///         assert_eq!(config.value, 42);
///         println!("Successfully deserialized: {:?}", config);
///     },
///     Err(e) => println!("Failed to deserialize: {}", e),
/// }
/// ```
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub fn from_str<'a, T>(input: &'a str) -> Result<T, YamErr>
where
    T: Deserialize<'a>,
{
    let mut de = de::YamIterDeserializer::new(input);
    let value = T::deserialize(&mut de)?;

    Ok(value)
}

/// Serializable value into a formatted YAML string.
///
/// A [`YamFormatter`] instance that specifies how
/// the structure is serialized. This is specific for YAML because YAML has several correct
/// representation (e.g. block vs JSON-like flow like format.)
///
/// # Errors
/// Serialization can fail if `T` implementation of `Serialize` decides to fail.
///
/// # Example
/// ```rust
/// use yam_core::prelude::{YamlDocAccess, Yaml, YamFormatter};
/// use serde::Serialize;
///
/// use yam_core::to_formatted_string;
///
/// #[derive(Serialize)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// let person = Person {
///     name: String::from("Alice"),
///     age: 30,
/// };
///
/// let formatter = YamFormatter::default();
/// let yaml_string = to_formatted_string(&person, formatter).unwrap();
/// println!("{}", yaml_string);
/// ```
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub fn to_formatted_string<T>(value: &T, formatter: YamFormatter) -> Result<String, Error>
where
    T: Serialize,
{
    let mut serializer = ser::YamSerializer::with_format(String::new(), formatter);
    value.serialize(&mut serializer)?;
    Ok(serializer.writer.into_inner())
}

/// Serializes value `T` into a formatted YAML string. Unlike [`to_formatted_string`] it uses the
/// default [`YamFormatter`].
///
/// # Errors
/// Serialization can fail if `T` implementation of `Serialize` decides to fail.
///
/// # Example
/// ```rust
/// use yam_core::prelude::{YamlDocAccess, Yaml, YamFormatter};
/// use yam_core::to_string;
///
/// use serde::Serialize;
///
/// #[derive(Serialize)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
///
/// let person = Person {
///     name: String::from("Alice"),
///     age: 30,
/// };
///
/// let yaml_string = to_string(&person).unwrap();
/// println!("{}", yaml_string);
/// ```
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub fn to_string<T>(value: &T) -> Result<String, Error>
where
    T: Serialize,
{
    let mut serializer = ser::YamSerializer::with_format(String::new(), YamFormatter::default());
    value.serialize(&mut serializer)?;
    Ok(serializer.writer.into_inner())
}

/// Serializes value `T` into a [`Yaml`] node.
///
/// # Errors
/// Serialization can fail if `T` implementation of `Serialize` decides to fail.
///
/// # Example
/// ```rust
/// use yam_core::prelude::{YamlDocAccess, Yaml, YamFormatter};
/// use serde::Serialize;
/// use yam_core::to_yaml;
///
/// use yam_core::to_formatted_string;
/// #[derive(Serialize)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
/// let person = Person { name: "Adam Smith".to_string(), age: 25 };
/// let yaml_string : Yaml = to_yaml(&person).unwrap();
/// ```
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub fn to_yaml<'de, T, F, I, S>(value: T) -> Result<Yaml<'de, F, I, S>, Error>
where
    T: Serialize,
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'de> + PartialEq,
{
    value.serialize(YamPhantomSerializer::default())
}

/// Serializes value a [`Yaml`] node into a value
///
/// # Errors
/// Serialization can fail if `T` implementation of `Serialize` decides to fail.
///
/// # Example
/// ```rust
/// use yam_core::prelude::{YamlDocAccess, Yaml, YamFormatter, YamlEntry};
/// use serde::{Deserialize, Serialize};
/// use yam_core::node::YamlData;
/// use yam_core::from_yaml;
///
/// use yam_core::to_formatted_string;
/// #[derive(Serialize, Deserialize)]
/// struct Person {
///     name: String,
///     age: u32,
/// }
/// let yaml : Yaml = Yaml(YamlData::Mapping(vec![
///     YamlEntry::new(Yaml::from_str("name"), Yaml::from_str("Adam Smith")),
///     YamlEntry::new(Yaml::from_str("age"),  Yaml::from_integer(25)),
/// ]));
/// let person : Person = from_yaml(yaml).unwrap();
/// ```
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub fn from_yaml<'de, T, F, I, S>(value: Yaml<'de, F, I, S>) -> Result<T, YamErr>
where
    T: Deserialize<'de>,
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'de> + PartialEq,
{
    T::deserialize(value)
}

#[derive(Debug, PartialEq)]
/// This type represents all possible errors that can occur when serializing or deserializing YAML.
pub struct YamErr {
    /// The `Box` allows us to keep size of `YamErr` small.
    err: Box<ErrorImpl>,
}

#[derive(Debug, PartialEq)]
struct ErrorImpl {
    error_code: ErrorCode,
    span: Span,
}

impl From<ErrorCode> for YamErr {
    fn from(error_code: ErrorCode) -> Self {
        YamErr {
            err: Box::new(ErrorImpl {
                error_code,
                span: Span::default(),
            }),
        }
    }
}

impl Display for YamErr {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.err.error_code)
    }
}

impl StdError for YamErr {}
