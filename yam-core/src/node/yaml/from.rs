// From conversions

use crate::impl_from_conv;
use crate::node::{Yaml, YamlData, YamlScalar};
use crate::prelude::{YamlDocAccess, YamlEntry};
use alloc::string::String;
use alloc::vec::Vec;
use core::num::TryFromIntError;

impl_from_conv!(
    from Yaml
    from_char [char]
    from_bool [bool]
    from_float [f32, f64]
    from_string [&str, String, &String]
    from_integer [i8, i16, i32, i64, u8, u16, u32]
);

impl_from_conv!(
    try_from Yaml
    from_integer cast i64 [u64, isize, usize]
);

impl<'a, T> From<Vec<T>> for Yaml<'a>
where
    T: Into<Yaml<'a>>,
{
    fn from(value: Vec<T>) -> Self {
        let sequence = value.into_iter().map(T::into).collect::<Vec<Yaml<'a>>>();
        Yaml(YamlData::Sequence(sequence))
    }
}

impl<'a, K, V> From<Vec<(K, V)>> for Yaml<'a>
where
    K: Into<Yaml<'a>>,
    V: Into<Yaml<'a>>,
{
    fn from(value: Vec<(K, V)>) -> Self {
        let sequence = value
            .into_iter()
            .map(|(key, value)| YamlEntry::new(key.into(), value.into()))
            .collect();
        Yaml(YamlData::Mapping(sequence))
    }
}

impl<'a, FP> From<YamlData<'a, Self, FP>> for Yaml<'a, FP> {
    fn from(value: YamlData<'a, Self, FP>) -> Self {
        Yaml(value)
    }
}

impl<'a, FP> From<YamlScalar<'a, FP>> for Yaml<'a, FP> {
    fn from(value: YamlScalar<'a, FP>) -> Self {
        Yaml(YamlData::Scalar(value))
    }
}
