#![deny(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]
//! YAML 1.2 parser based on [Saphyr-rs](https://docs.rs/saphyr/latest/saphyr/)
//!
//! # Usage
//! To add [yam-core](https://github.com/Ygg01/yam-rs) to your project’s `Cargo.toml`:
//!
//! ```sh
//! cargo add yam-core
//! ```
//!
//! # Minimal examples
//! ```rust
//! use yam_core::prelude::{Yaml, YamLoader};
//!
//! let docs = Yaml::load_single("[1, 2]").expect("Valid YAML document");
//! let val = &docs[0];
//! assert_eq!(val, &Yaml::from(1));
//! ```
//!
//! # YAML Object types
//!
//! This crate comes with multiple types of YAML representations:
//! - [`Yaml`]: The default YAML object which borrows from the input.
//! - [`SpanYam`](prelude::SpanYam): The version of [`Yaml`] which borrows its data and includes [`prelude::Span`] information.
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
