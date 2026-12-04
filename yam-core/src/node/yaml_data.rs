use crate::prelude::{MappingLike, NodeType, Tag, YamlEntry, YamlScalar};
use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::vec::Vec;
use yam_parser::ScalarType;

/// Basic data structure used as backbone for all YAML nodes
///
/// # Type Parameters
/// `'input`: Lifetime of the underlying string data
/// `NODE`: Node being nested inside Maps or Sequences.
/// `FP` (default: f64): Floating point type used for representing numerical data, within YAML.
///  by default, this is `f64` but it can be customized for special cases like if you want `f32` or an
///  `OrderedFloat`.
/// `STR` (default `Cow<'input, str>`): Type of string scalar used.
#[derive(Debug)]
pub enum YamlData<
    'input,
    NODE,
    FP = f64,
    INT = i64,
    STR = Cow<'input, str>,
    MAP = Vec<YamlEntry<'input, NODE>>,
> where
    MAP: MappingLike<NODE>,
{
    /// Bad value encountered during parsing or construction
    BadValue,
    /// Scalar value found during parsing. See [`YamlScalar`].
    Scalar(YamlScalar<'input, FP, INT, STR>),
    /// Sequence of nodes.
    Sequence(Vec<NODE>),
    /// Set of key-value pairs.
    Mapping(MAP),
    /// Node tagged with a [`Tag`] value.
    Tagged(Cow<'input, Tag>, Box<NODE>),
    /// Alias to another node in the document.
    Alias(usize),
}

impl<NODE, FP, STR, INT> PartialEq for YamlData<'_, NODE, FP, INT, STR>
where
    NODE: PartialEq,
    FP: PartialEq,
    STR: PartialEq,
    INT: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (YamlData::BadValue, YamlData::BadValue) => true,
            (YamlData::Scalar(s1), YamlData::Scalar(s2)) => s1 == s2,
            (YamlData::Sequence(s1), YamlData::Sequence(s2)) => s1 == s2,
            (YamlData::Mapping(s1), YamlData::Mapping(s2)) => s1 == s2,
            (YamlData::Tagged(t1, b1), YamlData::Tagged(t2, b2)) => t1 == t2 && b1 == b2,
            (YamlData::Alias(a1), YamlData::Alias(a2)) => a1 == a2,
            (_, _) => false,
        }
    }
}

impl<'input, Node, FP, STR, INT> From<YamlScalar<'input, FP, INT, STR>>
    for YamlData<'input, Node, FP, INT, STR>
{
    fn from(value: YamlScalar<'input, FP, INT, STR>) -> Self {
        YamlData::Scalar(value)
    }
}

impl<Node, FP, STR, INT, MAP> YamlData<'_, Node, FP, INT, STR, MAP>
where
    MAP: MappingLike<Node>,
{
    #[inline]
    pub(crate) fn get_type(&self) -> NodeType {
        match &self {
            YamlData::Mapping(_) => NodeType::Mapping,
            YamlData::Sequence(_) => NodeType::Sequence,
            YamlData::Scalar(YamlScalar::Bool(_)) => NodeType::Bool,
            YamlData::Scalar(YamlScalar::Integer(_)) => NodeType::Integer,
            YamlData::Scalar(YamlScalar::FloatingPoint(_)) => NodeType::FloatingPoint,
            YamlData::Scalar(YamlScalar::String(_)) => NodeType::Text,
            YamlData::Alias(_) => NodeType::Alias,
            YamlData::Scalar(YamlScalar::Null(_)) => NodeType::Null,
            _ => NodeType::Bad,
        }
    }
}

impl<'input, Node, FP, STR, INT, MAP> YamlData<'input, Node, FP, INT, STR, MAP>
where
    Node: From<YamlData<'input, Node, FP, INT, STR, MAP>>,
    FP: From<f64>,
    INT: From<i64>,
    STR: From<Cow<'input, str>>,
    MAP: MappingLike<Node>,
{
    pub(crate) fn value_from_cow_and_metadata(
        v: Cow<'input, str>,
        style: ScalarType,
        tag: Option<&Cow<'input, Tag>>,
    ) -> Self {
        match tag {
            Some(tag) if !tag.is_yaml_core_schema() => Self::Tagged(
                tag.clone(),
                Box::new(Self::value_from_cow_and_metadata(v, style, None).into()),
            ),
            _ => YamlScalar::<FP, INT, STR>::parse_from_cow_and_metadata(v, style, tag.cloned())
                .map_or(YamlData::BadValue, |x| YamlData::Scalar(x)),
        }
    }
}

impl<Node, FP, STR, INT> Clone for YamlData<'_, Node, FP, INT, STR>
where
    Node: Clone,
    FP: Copy,
    STR: Clone,
    INT: Copy,
{
    fn clone(&self) -> Self {
        match self {
            YamlData::Alias(a) => YamlData::Alias(*a),
            YamlData::BadValue => YamlData::BadValue,
            YamlData::Scalar(s) => YamlData::Scalar(s.clone()),
            YamlData::Sequence(s) => YamlData::Sequence(s.clone()),
            YamlData::Mapping(m) => YamlData::Mapping(m.clone()),
            YamlData::Tagged(tag, node) => YamlData::Tagged(tag.clone(), node.clone()),
        }
    }
}
