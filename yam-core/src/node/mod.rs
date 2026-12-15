//! Import this module to use various `yam_core` nodes.
pub use scalar::YamlScalar;
pub use scalar::parse_i64_from_cow;
pub use span::SpanYam;
pub use yaml::Yaml;
pub use yaml_data::YamlData;

pub(crate) mod scalar;
pub(crate) mod span;
pub(crate) mod yaml;
pub(crate) mod yaml_data;

#[macro_export]
macro_rules! simple_from_conv {
    ($from: ty => $to: ident, $method: ident) => {
        impl<'a> From<$from> for $to<'a> {
            #[inline]
            fn from(value: $from) -> Self {
                $to::$method(value)
            }
        }
    };
}
