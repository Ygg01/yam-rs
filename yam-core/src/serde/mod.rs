//! Serializes and deserializes structure using Serde.
//!
//! Contains serializer and deserializer from string to objects or one of the nodes
//! provided by the crate.
pub mod de;
mod escape_str;
pub mod ser;
pub mod yaml_node;

use alloc::borrow::Cow;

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
