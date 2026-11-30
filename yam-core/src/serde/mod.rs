pub mod de;
mod escape_str;
pub mod ser;
pub mod yaml_node;

use crate::prelude::{ToMut, ToMutStr, Yaml, YamlFormatter};
use crate::serde::yaml_node::ser::YamPhantomSerializer;
use alloc::borrow::Cow;
use alloc::string::String;
use core::fmt::Error;
use de::DeYamlError;
use ser::Serialize;
use serde_core::Deserialize;

/// Attempts to deserialize an instance of type `T` from a YAML input string.
///
///
/// # Type Parameters
///
/// * `T`: The type you want to deserialize the input string into.
///   It must implement the `serde_core::de::Deserialize` trait.
///
/// # Parameters
///
/// * `input`: A string slice containing the YAML input to be deserialized.
///
/// # Returns
///
/// A `Result` containing either:
/// - The successfully deserialized value of type `T`, or
/// - A `DeYamlError` error if deserialization fails.
///
/// # Errors
///
/// This function returns a `DeYamlError` if any errors occur during the deserialization process,
/// such as invalid YAML syntax or mismatched data types.
///
/// # Examples
///
/// ```rust
/// use yam_core::{from_str};
/// use yam_core::serde::de::DeYamlError;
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
/// let result: Result<Config, DeYamlError> = from_str(yaml_input);
/// match result {
///     Ok(config) => {
///         assert_eq!(config.field, "example");
///         assert_eq!(config.value, 42);
///         println!("Successfully deserialized: {:?}", config);
///     },
///     Err(e) => println!("Failed to deserialize: {}", e),
/// }
/// ```
pub fn from_str<'a, T>(input: &'a str) -> Result<T, DeYamlError>
where
    T: serde_core::de::Deserialize<'a>,
{
    let mut de = de::YamIterDeserializer::new(input);
    let value = T::deserialize(&mut de)?;

    Ok(value)
}

/// Converts a serializable value into a  YAML string.
///
/// # Type Parameters
/// - `T`: The type of the value to be serialized, which must implement the `serde_core::ser::Serialize` trait.
///
/// # Parameters
/// - `value`: A reference to the value to serialize.
/// - `formatter`: A [`YamlFormatter`] instance that specifies the YAML formatting options.
///
/// # Returns
/// - On success, returns `Ok(String)` containing the serialized and formatted YAML string.
/// - On failure, returns an `Err(Error)` detailing the reason for the serialization failure.
///
/// # Errors
/// This function returns an `Error` if:
/// - Serialization of the input value fails.
/// - The writer fails to finalize the output.
///
/// # Example
/// ```rust
/// use yam_core::prelude::{YamlDocAccess, Yaml, YamlFormatter};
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
/// let formatter = YamlFormatter::default();
/// let yaml_string = to_formatted_string(&person, formatter).unwrap();
/// println!("{}", yaml_string);
/// ```
pub fn to_formatted_string<T>(value: &T, formatter: YamlFormatter) -> Result<String, Error>
where
    T: Serialize,
{
    let mut serializer = ser::YamSerializer::with_format(String::new(), formatter);
    value.serialize(&mut serializer)?;
    Ok(serializer.writer.into_inner())
}

pub fn to_string<T>(value: &T) -> Result<String, Error>
where
    T: Serialize,
{
    let mut serializer = ser::YamSerializer::with_format(String::new(), YamlFormatter::default());
    value.serialize(&mut serializer)?;
    Ok(serializer.writer.into_inner())
}

pub fn to_yaml<'de, T, F, I, S>(value: T) -> Result<Yaml<'de, F, I, S>, Error>
where
    T: Serialize,
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'de> + PartialEq,
{
    value.serialize(YamPhantomSerializer::default())
}

pub fn from_yaml<'de, T, F, I, S>(value: Yaml<'de, F, I, S>) -> Result<T, DeYamlError>
where
    T: Deserialize<'de>,
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'de> + PartialEq,
{
    T::deserialize(value)
}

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
    pub fn to_null_string(self) -> Cow<'static, str> {
        match self {
            NullFormat::JsonNull => Cow::Borrowed("null"),
            NullFormat::TaggedYaml => Cow::Borrowed("!!null null"),
            NullFormat::Plain => Cow::Borrowed(""),
            NullFormat::OldYaml => Cow::Borrowed("~"),
        }
    }
}
