use crate::node::{SpanYam, YamlData, YamlScalar};
use crate::prelude::YamlEntry;
use alloc::borrow::Cow;
use alloc::vec::Vec;
use yam_parser::Span;

impl<'a> From<&'a str> for SpanYam<'a> {
    fn from(value: &'a str) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::String(Cow::Borrowed(value))),
            span: Span::default(),
        }
    }
}

impl From<bool> for SpanYam<'_> {
    fn from(value: bool) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::Bool(value)),
            span: Span::default(),
        }
    }
}

impl From<f64> for SpanYam<'_> {
    fn from(value: f64) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::FloatingPoint(value)),
            span: Span::default(),
        }
    }
}

#[allow(clippy::cast_lossless)]
impl From<f32> for SpanYam<'_> {
    fn from(value: f32) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::FloatingPoint(value as f64)),
            span: Span::default(),
        }
    }
}

#[allow(clippy::cast_lossless)]
impl From<i8> for SpanYam<'_> {
    fn from(value: i8) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::Integer(value as i64)),
            span: Span::default(),
        }
    }
}

#[allow(clippy::cast_lossless)]
impl From<i16> for SpanYam<'_> {
    fn from(value: i16) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::Integer(value as i64)),
            span: Span::default(),
        }
    }
}

#[allow(clippy::cast_lossless)]
impl From<i32> for SpanYam<'_> {
    fn from(value: i32) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::Integer(value as i64)),
            span: Span::default(),
        }
    }
}

impl From<i64> for SpanYam<'_> {
    fn from(value: i64) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::Integer(value)),
            span: Span::default(),
        }
    }
}

impl From<Vec<bool>> for SpanYam<'_> {
    fn from(value: Vec<bool>) -> Self {
        let sequence = value.into_iter().map(SpanYam::from).collect();
        SpanYam {
            yaml: YamlData::Sequence(sequence),
            span: Span::default(),
        }
    }
}

impl<'a> From<Vec<SpanYam<'a>>> for SpanYam<'a> {
    fn from(value: Vec<SpanYam<'a>>) -> Self {
        SpanYam {
            yaml: YamlData::Sequence(value),
            span: Span::default(),
        }
    }
}

impl From<Vec<f64>> for SpanYam<'_> {
    fn from(value: Vec<f64>) -> Self {
        let sequence = value.into_iter().map(SpanYam::from).collect();
        SpanYam {
            yaml: YamlData::Sequence(sequence),
            span: Span::default(),
        }
    }
}

impl From<Vec<f32>> for SpanYam<'_> {
    fn from(value: Vec<f32>) -> Self {
        let sequence = value.into_iter().map(SpanYam::from).collect();
        SpanYam {
            yaml: YamlData::Sequence(sequence),
            span: Span::default(),
        }
    }
}

impl From<Vec<i64>> for SpanYam<'_> {
    fn from(value: Vec<i64>) -> Self {
        let sequence = value.into_iter().map(SpanYam::from).collect();
        SpanYam {
            yaml: YamlData::Sequence(sequence),
            span: Span::default(),
        }
    }
}

impl From<Vec<i32>> for SpanYam<'_> {
    fn from(value: Vec<i32>) -> Self {
        let sequence = value.into_iter().map(SpanYam::from).collect();
        SpanYam {
            yaml: YamlData::Sequence(sequence),
            span: Span::default(),
        }
    }
}

impl From<Vec<i16>> for SpanYam<'_> {
    fn from(value: Vec<i16>) -> Self {
        let sequence = value.into_iter().map(SpanYam::from).collect();
        SpanYam {
            yaml: YamlData::Sequence(sequence),
            span: Span::default(),
        }
    }
}
impl From<Vec<i8>> for SpanYam<'_> {
    fn from(value: Vec<i8>) -> Self {
        let sequence = value.into_iter().map(SpanYam::from).collect();
        SpanYam {
            yaml: YamlData::Sequence(sequence),
            span: Span::default(),
        }
    }
}

impl<'a> From<Vec<&'a str>> for SpanYam<'a> {
    fn from(value: Vec<&'a str>) -> Self {
        let sequence = value.into_iter().map(SpanYam::from).collect();
        SpanYam {
            yaml: YamlData::Sequence(sequence),
            span: Span::default(),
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
            .collect();
        SpanYam {
            yaml: YamlData::Mapping(sequence),
            span: Span::default(),
        }
    }
}
