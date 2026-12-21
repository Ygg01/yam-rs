//! Serializes and deserializes structure using Serde.
//!
//! Contains serializer and deserializer from string to objects or one of the nodes
//! provided by the crate.
pub mod de;
mod escape_str;
pub mod ser;
pub mod yaml_node;
