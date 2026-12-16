use crate::node::{SpanYam, YamlData, YamlScalar};
use crate::prelude::{YamlDocAccess, YamlEntry};
use alloc::string::String;
use alloc::vec::Vec;
use core::num::TryFromIntError;
use yam_parser::Span;

crate::simple_from_conv!(char => SpanYam, from_char);
crate::simple_from_conv!(String  => SpanYam, from_string);
crate::simple_from_conv!(&str  => SpanYam, from_string);
crate::simple_from_conv!(bool  => SpanYam, from_bool);
crate::simple_from_conv!(f64  => SpanYam, from_float);
crate::simple_from_conv!(f32  => SpanYam, from_float);
crate::simple_from_conv!(i8  => SpanYam, from_integer);
crate::simple_from_conv!(i16  => SpanYam, from_integer);
crate::simple_from_conv!(i32  => SpanYam, from_integer);
crate::simple_from_conv!(i64  => SpanYam, from_integer);
crate::simple_from_conv!(u32  => SpanYam, from_integer);
crate::simple_from_conv!(u16  => SpanYam, from_integer);
crate::simple_from_conv!(u8  => SpanYam, from_integer);
impl<'a, T> From<Vec<T>> for SpanYam<'a>
where
    T: Into<SpanYam<'a>>,
{
    fn from(value: Vec<T>) -> Self {
        let sequence = value.into_iter().map(T::into).collect::<Vec<SpanYam<'a>>>();
        let last = sequence.last().map(|x| x.span).unwrap_or_default();
        let first = sequence.first().map(|x| x.span).unwrap_or(last);
        SpanYam {
            yaml: YamlData::Sequence(sequence),
            span: Span::new(first.start, last.end),
        }
    }
}

impl<'a, K, V> From<Vec<(K, V)>> for SpanYam<'a>
where
    K: Into<SpanYam<'a>>,
    V: Into<SpanYam<'a>>,
{
    fn from(value: Vec<(K, V)>) -> Self {
        let sequence = value
            .into_iter()
            .map(|(key, value)| YamlEntry::new(key.into(), value.into()))
            .collect::<Vec<YamlEntry<'a, SpanYam<'a>>>>();
        let last = sequence.last().map(|x| x.key.span).unwrap_or_default();
        let first = sequence.first().map(|x| x.value.span).unwrap_or(last);
        SpanYam {
            yaml: YamlData::Mapping(sequence),
            span: Span::new(first.start, last.end),
        }
    }
}

impl<'a> TryFrom<u64> for SpanYam<'a> {
    type Error = TryFromIntError;

    fn try_from(value: u64) -> Result<Self, Self::Error> {
        let conv: i64 = value.try_into()?;
        Ok(SpanYam::from_integer(conv))
    }
}

impl<'a> TryFrom<usize> for SpanYam<'a> {
    type Error = TryFromIntError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        let conv: i64 = value.try_into()?;
        Ok(SpanYam::from_integer(conv))
    }
}

impl<'a, FP> From<YamlData<'a, Self, FP>> for SpanYam<'a, FP> {
    fn from(value: YamlData<'a, Self, FP>) -> Self {
        SpanYam {
            yaml: value,
            span: Span::default(),
        }
    }
}

impl<'a, FP> From<YamlScalar<'a, FP>> for SpanYam<'a, FP> {
    fn from(value: YamlScalar<'a, FP>) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(value),
            span: Span::default(),
        }
    }
}
