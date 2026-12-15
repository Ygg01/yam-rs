use crate::node::{SpanYam, YamlData, YamlScalar};
use crate::prelude::{
    IsEmpty, NodeType, ToMut, ToMutStr, YamlAccessError, YamlDocAccess, YamlEntry,
};
use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;
use core::ops::{Index, IndexMut};
use yam_parser::{Marker, Span, Tag};

impl<'a, FP, INT, STR> YamlDocAccess<'a> for SpanYam<'a, FP, INT, STR>
where
    FP: Copy + ToMut<f64>,
    INT: Copy + ToMut<i64>,
    STR: Clone + ToMutStr<'a>,
{
    type OutNode = Self;
    type SequenceNode = Vec<Self>;
    type MappingNode = Vec<YamlEntry<'a, Self>>;

    fn is_non_empty_collection(&self) -> bool {
        match &self.yaml {
            YamlData::Sequence(s) => !s.is_collection_empty(),
            YamlData::Mapping(m) => !m.is_collection_empty(),
            _ => false,
        }
    }

    fn is_tagged(&self) -> bool {
        matches!(self.yaml, YamlData::Tagged(..))
    }

    fn as_bool(&self) -> Option<bool> {
        match &self.yaml {
            YamlData::Scalar(YamlScalar::Bool(b)) => Some(*b),
            _ => None,
        }
    }

    fn as_bool_mut(&mut self) -> Option<&mut bool> {
        match &mut self.yaml {
            YamlData::Scalar(YamlScalar::Bool(b)) => Some(b),
            _ => None,
        }
    }

    fn as_i64(&self) -> Option<i64> {
        match &self.yaml {
            YamlData::Scalar(YamlScalar::Integer(b)) => Some(b.as_owned()),
            _ => None,
        }
    }

    fn as_i64_mut(&mut self) -> Option<&mut i64> {
        match &mut self.yaml {
            YamlData::Scalar(YamlScalar::Integer(b)) => Some(b.as_mut_val()),
            _ => None,
        }
    }

    fn as_f64(&self) -> Option<f64> {
        match &self.yaml {
            YamlData::Scalar(YamlScalar::FloatingPoint(b)) => Some(b.as_owned()),
            _ => None,
        }
    }

    fn as_f64_mut(&mut self) -> Option<&mut f64> {
        match &mut self.yaml {
            YamlData::Scalar(YamlScalar::FloatingPoint(b)) => Some(b.as_mut_val()),
            _ => None,
        }
    }

    fn as_sequence(&self) -> Result<&Self::SequenceNode, YamlAccessError> {
        match &self.yaml {
            YamlData::Sequence(s) => Ok(s),
            _ => Err(YamlAccessError::ExpectedSequence),
        }
    }

    fn as_sequence_mut(&mut self) -> Result<&mut Self::SequenceNode, YamlAccessError> {
        match &mut self.yaml {
            YamlData::Sequence(s) => Ok(s),
            _ => Err(YamlAccessError::ExpectedSequence),
        }
    }

    fn as_mapping(&self) -> Result<&Self::MappingNode, YamlAccessError> {
        match &self.yaml {
            YamlData::Mapping(s) => Ok(s),
            _ => Err(YamlAccessError::ExpectedMapping),
        }
    }

    fn as_mapping_mut(&mut self) -> Result<&mut Self::MappingNode, YamlAccessError> {
        match &mut self.yaml {
            YamlData::Mapping(s) => Ok(s),
            _ => Err(YamlAccessError::ExpectedMapping),
        }
    }

    fn as_str(&self) -> Option<&str> {
        match &self.yaml {
            YamlData::Scalar(YamlScalar::String(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_str_mut(&mut self) -> Option<&mut str> {
        match &mut self.yaml {
            YamlData::Scalar(YamlScalar::String(s)) => Some(s.as_mut_str()),
            _ => None,
        }
    }

    unsafe fn sequence_mut(&mut self) -> &mut Self::SequenceNode {
        match &mut self.yaml {
            YamlData::Sequence(m) => m,
            _ => unreachable!("YamlData::sequence_mut() called with non-mapping"),
        }
    }

    unsafe fn sequence(&self) -> &Self::SequenceNode {
        match &self.yaml {
            YamlData::Sequence(m) => m,
            _ => unreachable!("YamlData::sequence_mut() called with non-mapping"),
        }
    }

    unsafe fn mapping_mut(&mut self) -> &mut Self::MappingNode {
        match &mut self.yaml {
            YamlData::Mapping(m) => m,
            _ => unreachable!("YamlData::mapping_mut() called with non-mapping"),
        }
    }

    unsafe fn mapping(&self) -> &Self::MappingNode {
        match &self.yaml {
            YamlData::Mapping(m) => m,
            _ => unreachable!("YamlData::mapping() called with non-mapping"),
        }
    }

    fn get_tag(&self) -> Option<Tag> {
        match &self.yaml {
            YamlData::Tagged(tag, ..) => Some(tag.clone().into_owned()),
            _ => None,
        }
    }

    fn get_type(&self) -> NodeType {
        self.yaml.get_type()
    }

    fn get_size(&self) -> usize {
        match self.yaml {
            YamlData::Scalar(YamlScalar::Integer(_)) => 8,
            YamlData::Scalar(YamlScalar::FloatingPoint(_)) => 8,
            YamlData::Scalar(YamlScalar::Bool(_)) => 1,
            YamlData::Scalar(YamlScalar::String(ref a)) => a.as_str().len(),
            YamlData::Scalar(YamlScalar::Null(_)) | YamlData::BadValue => 1,
            YamlData::Tagged(_, ref x) => x.get_size(),
            _ => 0,
        }
    }

    fn into_string(self) -> Option<String> {
        match self.yaml {
            YamlData::Scalar(YamlScalar::String(s)) => Some(s.into_string()),
            _ => None,
        }
    }

    fn into_cow(self) -> Option<Cow<'a, str>> {
        match self.yaml {
            YamlData::Scalar(YamlScalar::String(s)) => Some(s.into_cow()),
            _ => None,
        }
    }

    fn into_mapping(self) -> Option<Self::MappingNode> {
        match self.yaml {
            YamlData::Mapping(s) => Some(s),
            _ => None,
        }
    }

    fn into_sequence(self) -> Option<Self::SequenceNode> {
        match self.yaml {
            YamlData::Sequence(s) => Some(s),
            _ => None,
        }
    }

    fn into_tagged(self, tag: Cow<'a, Tag>) -> Self {
        SpanYam {
            span: self.span,
            yaml: YamlData::Tagged(tag, Box::new(self)),
        }
    }

    fn bad_span_value(span: Span) -> Self {
        SpanYam {
            span,
            yaml: YamlData::BadValue,
        }
    }

    fn null() -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::Null(PhantomData)),
            span: Span::default(),
        }
    }

    fn from_bool(b: bool) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::Bool(b)),
            span: Span::default(),
        }
    }

    fn from_char(chr: char) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::String(STR::from_string(chr))),
            span: Span::default(),
        }
    }

    fn from_string(input: impl Into<String>) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::String(STR::from_string(input))),
            span: Span::default(),
        }
    }

    fn from_str(input: &'a str) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::String(STR::from_str(input))),
            span: Span::default(),
        }
    }

    fn from_float(input: impl Into<f64>) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::FloatingPoint(FP::into_owned(input.into()))),
            span: Span::default(),
        }
    }

    fn from_integer(int: impl Into<i64>) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(YamlScalar::Integer(INT::into_owned(int.into()))),
            span: Span::default(),
        }
    }

    fn with_start(self, marker: Marker) -> Self {
        let mut span = self.span;
        span.start = marker;
        SpanYam {
            yaml: self.yaml,
            span,
        }
    }

    fn with_end(self, marker: Marker) -> Self {
        let mut span = self.span;
        span.end = marker;
        SpanYam {
            yaml: self.yaml,
            span,
        }
    }

    fn with_span(self, span: Span) -> Self {
        SpanYam {
            yaml: self.yaml,
            span,
        }
    }
}

impl<'a, FP, INT, STR> From<YamlData<'a, Self, FP, INT, STR>> for SpanYam<'a, FP, INT, STR> {
    fn from(value: YamlData<'a, Self, FP, INT, STR>) -> Self {
        SpanYam {
            yaml: value,
            span: Span::default(),
        }
    }
}

impl<'a, FP, INT, STR> From<YamlScalar<'a, FP, INT, STR>> for SpanYam<'a, FP, INT, STR> {
    fn from(value: YamlScalar<'a, FP, INT, STR>) -> Self {
        SpanYam {
            yaml: YamlData::Scalar(value),
            span: Span::default(),
        }
    }
}

impl<'a, FP, INT, STR> Index<usize> for SpanYam<'a, FP, INT, STR>
where
    FP: Copy + ToMut<f64> + PartialEq,
    INT: Copy + From<i64> + ToMut<i64> + PartialEq,
    STR: Clone + ToMutStr<'a> + PartialEq,
{
    type Output = Self;

    fn index(&self, index: usize) -> &Self::Output {
        let typ = self.yaml.get_type();
        let ind = SpanYam::from_integer(i64::try_from(index).expect("Index lesser than i64::MAX"));
        match typ {
            NodeType::Mapping => unsafe {
                &self
                    .mapping()
                    .iter()
                    .find(|x| x.key.yaml == ind.yaml)
                    .unwrap()
                    .value
            },
            NodeType::Sequence => unsafe { self.sequence().index(index) },
            _ => panic!("Expected Mapping and Sequence got {typ:?} instead"),
        }
    }
}

impl<'a, FP, INT, STR> IndexMut<usize> for SpanYam<'a, FP, INT, STR>
where
    FP: Copy + ToMut<f64> + PartialEq,
    INT: Copy + From<i64> + ToMut<i64> + PartialEq,
    STR: Clone + ToMutStr<'a> + PartialEq,
{
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        let typ = self.get_type();
        let ind = SpanYam::from_integer(i64::try_from(index).expect("Index lesser than i64::MAX"));
        match typ {
            NodeType::Mapping => unsafe {
                &mut self
                    .mapping_mut()
                    .iter_mut()
                    .find(|x| x.key.yaml == ind.yaml)
                    .unwrap()
                    .key
            },
            NodeType::Sequence => unsafe { self.sequence_mut().index_mut(index) },
            _ => panic!("Expected Mapping and Sequence got {typ:?} instead"),
        }
    }
}

impl<'a, 'k: 'a, FP, INT, STR> Index<&'k str> for SpanYam<'a, FP, INT, STR>
where
    FP: Copy + ToMut<f64> + PartialEq,
    INT: Copy + From<i64> + ToMut<i64> + PartialEq,
    STR: Clone + ToMutStr<'a> + PartialEq,
{
    type Output = Self;

    fn index(&self, index: &'k str) -> &Self::Output {
        let typ = self.get_type();
        let ind = SpanYam::from_str(index);
        match typ {
            NodeType::Mapping => unsafe {
                &self
                    .mapping()
                    .iter()
                    .find(|x| x.key.yaml == ind.yaml)
                    .unwrap()
                    .value
            },
            _ => panic!("Expected Mapping and Sequence got {typ:?} instead"),
        }
    }
}

impl<'a, 'k: 'a, FP, INT, STR> IndexMut<&'k str> for SpanYam<'a, FP, INT, STR>
where
    FP: Copy + ToMut<f64> + PartialEq,
    INT: Copy + From<i64> + ToMut<i64> + PartialEq,
    STR: Clone + ToMutStr<'a> + PartialEq,
{
    fn index_mut(&mut self, index: &'k str) -> &mut Self::Output {
        let typ = self.get_type();
        let ind = SpanYam::from_str(index);
        match typ {
            NodeType::Mapping => unsafe {
                &mut self
                    .mapping_mut()
                    .iter_mut()
                    .find(|x| x.key.yaml == ind.yaml)
                    .unwrap()
                    .value
            },
            _ => panic!("Expected Mapping and Sequence got {typ:?} instead"),
        }
    }
}
