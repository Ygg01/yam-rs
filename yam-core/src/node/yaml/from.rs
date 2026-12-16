// From conversions

use crate::node::{Yaml, YamlData, YamlScalar};
use crate::prelude::{YamlDocAccess, YamlEntry};
use crate::simple_from_conv;
use alloc::string::String;
use alloc::vec::Vec;
use core::num::TryFromIntError;

simple_from_conv!(char => Yaml, from_char);
simple_from_conv!(String  => Yaml, from_string);
simple_from_conv!(&str  => Yaml, from_string);
simple_from_conv!(bool  => Yaml, from_bool);
simple_from_conv!(f64  => Yaml, from_float);
simple_from_conv!(f32  => Yaml, from_float);
simple_from_conv!(i8  => Yaml, from_integer);
simple_from_conv!(i16  => Yaml, from_integer);
simple_from_conv!(i32  => Yaml, from_integer);
simple_from_conv!(i64  => Yaml, from_integer);
simple_from_conv!(u32  => Yaml, from_integer);
simple_from_conv!(u16  => Yaml, from_integer);
simple_from_conv!(u8  => Yaml, from_integer);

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

impl<'a> TryFrom<u64> for Yaml<'a> {
    type Error = TryFromIntError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        let conv: i64 = value.try_into()?;
        Ok(Yaml::from_integer(conv))
    }
}

impl<'a> TryFrom<usize> for Yaml<'a> {
    type Error = TryFromIntError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        let conv: i64 = value.try_into()?;
        Ok(Yaml::from_integer(conv))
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
