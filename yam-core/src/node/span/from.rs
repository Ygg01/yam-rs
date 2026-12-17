use crate::impl_from_conv;
use crate::node::{SpanYam, YamlData, YamlScalar};
use crate::prelude::{YamlDocAccess, YamlEntry};
use alloc::string::String;
use alloc::vec::Vec;
use core::num::TryFromIntError;
use yam_parser::Span;

impl_from_conv!(
    from SpanYam
    from_char [char]
    from_bool [bool]
    from_float [f32, f64]
    from_string [&str, String, &String]
    from_integer [i8, i16, i32, i64, u8, u16, u32]
);

impl_from_conv!(
    try_from SpanYam
    from_integer cast i64 [u64, isize, usize]
);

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
