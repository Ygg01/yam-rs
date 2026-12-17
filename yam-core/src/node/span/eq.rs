use crate::node::{SpanYam, YamlData};
use crate::partialeq_numeric;
use crate::prelude::{ToMut, ToMutStr, YamlDocAccess};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

partialeq_numeric!(
    for SpanYam
    as_i64 i64 [i8 i16 i32 i64 isize]
    as_i64 i64 [u8 u16 u32]
    as_f64 f64 [f32 f64]
    as_bool bool [bool]
);

/// This conversion is fallible, numbers bigger than i64 can't be stored
/// in `Yaml`
impl<'a, F, I, S> PartialEq<u64> for SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    fn eq(&self, other: &u64) -> bool {
        self.as_i64().eq(&i64::try_from(*other).ok())
    }
}

impl<'a, F, I, S> PartialEq<SpanYam<'a, F, I, S>> for u64
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    fn eq(&self, other: &SpanYam<'a, F, I, S>) -> bool {
        other.as_i64().eq(&i64::try_from(*self).ok())
    }
}

impl<'a, F, I, S> PartialEq<u64> for &SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    fn eq(&self, other: &u64) -> bool {
        self.as_i64().eq(&i64::try_from(*other).ok())
    }
}

impl<'a, F, I, S> PartialEq<u64> for &mut SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    fn eq(&self, other: &u64) -> bool {
        self.as_i64().eq(&i64::try_from(*other).ok())
    }
}

/// This conversion is potentially fallible on 64-bit systems,
/// numbers bigger than i64 can't be stored
/// in `YamlData`
impl<'a, F, I, S> PartialEq<usize> for SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    fn eq(&self, other: &usize) -> bool {
        self.as_i64().eq(&i64::try_from(*other).ok())
    }
}

impl<'a, F, I, S> PartialEq<SpanYam<'a, F, I, S>> for usize
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    fn eq(&self, other: &SpanYam<'a, F, I, S>) -> bool {
        other.as_i64().eq(&i64::try_from(*self).ok())
    }
}

impl<'a, F, I, S> PartialEq<usize> for &SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    fn eq(&self, other: &usize) -> bool {
        self.as_i64().eq(&i64::try_from(*other).ok())
    }
}

impl<'a, F, I, S> PartialEq<usize> for &mut SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    fn eq(&self, other: &usize) -> bool {
        self.as_i64().eq(&i64::try_from(*other).ok())
    }
}

/// str conversions are a bit more tricky
impl<'a, F, I, S> PartialEq<&str> for SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.as_str().eq(&Some(other))
    }
}

impl<'a, F, I, S> PartialEq<SpanYam<'a, F, I, S>> for &str
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &SpanYam<'a, F, I, S>) -> bool {
        other.as_str().eq(&Some(*self))
    }
}

impl<'a, F, I, S> PartialEq<&str> for &SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.as_str().eq(&Some(other))
    }
}

impl<'a, F, I, S> PartialEq<&str> for &mut SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.as_str().eq(&Some(other))
    }
}

/// String conversions are a bit more tricky
impl<'a, F, I, S> PartialEq<String> for SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &String) -> bool {
        self.as_str().eq(&Some(other))
    }
}

impl<'a, F, I, S> PartialEq<SpanYam<'a, F, I, S>> for String
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &SpanYam<'a, F, I, S>) -> bool {
        other.as_str().eq(&Some(self))
    }
}

impl<'a, F, I, S> PartialEq<&String> for SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &&String) -> bool {
        self.as_str().eq(&Some(other))
    }
}

impl<'a, F, I, S> PartialEq<String> for &SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &String) -> bool {
        self.as_str().eq(&Some(other))
    }
}

impl<'a, F, I, S> PartialEq<String> for &mut SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &String) -> bool {
        self.as_str().eq(&Some(other))
    }
}

/// Char conversion is a bit more involved than others.
impl<'a, F, I, S> PartialEq<char> for SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &char) -> bool {
        self.as_str().eq(&Some(&other.to_string()))
    }
}

impl<'a, F, I, S> PartialEq<SpanYam<'a, F, I, S>> for char
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &SpanYam<'a, F, I, S>) -> bool {
        other.as_str().eq(&Some(&self.to_string()))
    }
}

impl<'a, F, I, S> PartialEq<char> for &SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &char) -> bool {
        self.as_str().eq(&Some(&other.to_string()))
    }
}

impl<'a, F, I, S> PartialEq<char> for &mut SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    #[inline]
    fn eq(&self, other: &char) -> bool {
        self.as_str().eq(&Some(&other.to_string()))
    }
}

impl<'a, F, I, S> Eq for &SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
}

impl<'a, F, I, S> PartialEq<SpanYam<'a, F, I, S>> for &SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
{
    fn eq(&self, other: &SpanYam<'a, F, I, S>) -> bool {
        self.yaml == other.yaml
    }
}

impl<'a, F, I, S, T> PartialEq<Vec<T>> for SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
    T: PartialEq<SpanYam<'a, F, I, S>> + Into<SpanYam<'a, F, I, S>>,
{
    fn eq(&self, other: &Vec<T>) -> bool {
        match self.yaml {
            YamlData::Sequence(ref seq) if seq.len() == other.len() => seq
                .iter()
                .enumerate()
                .all(|(pos, yaml)| other.get(pos).is_some_and(|x| x.eq(yaml))),
            _ => false,
        }
    }
}

impl<'a, F, I, S, T> PartialEq<Vec<T>> for &SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
    T: PartialEq<SpanYam<'a, F, I, S>> + Into<SpanYam<'a, F, I, S>>,
{
    fn eq(&self, other: &Vec<T>) -> bool {
        match self.yaml {
            YamlData::Sequence(ref seq) if seq.len() == other.len() => seq
                .iter()
                .enumerate()
                .all(|(pos, yaml)| other.get(pos).is_some_and(|x| x.eq(yaml))),
            _ => false,
        }
    }
}

impl<'a, F, I, S, T> PartialEq<Vec<T>> for &mut SpanYam<'a, F, I, S>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
    T: PartialEq<SpanYam<'a, F, I, S>> + Into<SpanYam<'a, F, I, S>>,
{
    fn eq(&self, other: &Vec<T>) -> bool {
        match self.yaml {
            YamlData::Sequence(ref seq) if seq.len() == other.len() => seq
                .iter()
                .enumerate()
                .all(|(pos, yaml)| other.get(pos).is_some_and(|x| x.eq(yaml))),
            _ => false,
        }
    }
}

impl<'a, F, I, S, T> PartialEq<SpanYam<'a, F, I, S>> for Vec<T>
where
    F: Copy + ToMut<f64> + PartialEq,
    I: Copy + ToMut<i64> + PartialEq,
    S: Clone + ToMutStr<'a> + PartialEq,
    T: PartialEq<SpanYam<'a, F, I, S>>,
{
    fn eq(&self, other: &SpanYam<'a, F, I, S>) -> bool {
        match other.yaml {
            YamlData::Sequence(ref seq) if seq.len() == self.len() => seq
                .iter()
                .enumerate()
                .all(|(pos, yaml)| self.get(pos).is_some_and(|x| x.eq(yaml))),
            _ => false,
        }
    }
}
