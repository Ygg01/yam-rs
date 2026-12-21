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
#[doc(hidden)]
/// Macro for fast implementation [`From`] generation
/// Ensures all types have easy to access conversion.
///
/// # Params:
/// - `$from` - Type used to convert from.
/// - `$to` - Ident of type to which it `From<$from> for` applies.
/// - `method` - Ident (name) of a method from `YamlDocAccess` that provides access to underlying type
///   otherwise it doesn't use any conversion.
macro_rules! impl_from_conv {
    (from $from:ident $($from_method:ident [$($ty:ty),*])*) => {
        $($(
            impl<'a> From<$ty> for $from<'a> {
                #[inline]
                fn from(value: $ty) -> Self {
                    $from::$from_method(value)
                }
            }
        )*)*
    };
    (try_from $from:ident $($from_method:ident cast $as:ty [$($ty:ty),*])*) => {
        $($(
            impl<'a> TryFrom<$ty> for $from<'a> {
                type Error = TryFromIntError;

                #[inline]
                fn try_from(value: $ty) -> Result<Self, Self::Error> {
                    let conv : $as = match value.try_into() {
                        Ok(x) => x,
                        Err(e) => return Err(e),
                    };
                    Ok($from::$from_method(conv))
                }
            }
        )*)*
    };
}
#[macro_export]
#[doc(hidden)]
/// Macro for fast implementation [`PartialEq`] generation
/// Ensures all types have easy to access conversion.
///
/// # Params:
/// - `$to` - Ident of type for which the [`PartialEq`] is implemented.
/// - `$as_method` - Ident (name) of a method from `YamlDocAccess` that provides access to underlying type
///   otherwise it doesn't use any conversion.
/// - `$num` - Type to which the `$ty` is being expanded for comparison.
/// - `$ty`- Type(s) which are being compared to `$to`.
macro_rules! partialeq_numeric {
    (for $to:ident $($as_method:ident $num:ty [$($ty:ty)*])*) => {
        $($(
            impl<'d, F, I, S>  PartialEq<$ty> for $to<'d, F, I, S>
            where
                F: Copy + ToMut<f64> + PartialEq,
                I: Copy + ToMut<i64> + PartialEq,
                S: Clone + ToMutStr<'d> + PartialEq,
            {
                fn eq(&self, other: &$ty) -> bool {
                    self.$as_method() == Some(*other as $num)
                }
            }

            impl<'d, F, I, S>  PartialEq<$to<'d, F, I, S> > for $ty
            where
                F: Copy + ToMut<f64> + PartialEq,
                I: Copy + ToMut<i64> + PartialEq,
                S: Clone + ToMutStr<'d> + PartialEq,
            {
                fn eq(&self, other: &$to<'d, F, I, S>) -> bool {
                    other.$as_method() == Some(*self as $num)
                }
            }

            impl<'d, F, I, S>  PartialEq<&$ty > for $to<'d, F, I, S>
            where
                F: Copy + ToMut<f64> + PartialEq,
                I: Copy + ToMut<i64> + PartialEq,
                S: Clone + ToMutStr<'d> + PartialEq,
            {
                fn eq(&self, other: &&$ty) -> bool {
                    self.$as_method() == Some(**other as $num)
                }
            }

            impl<'d, F, I, S> PartialEq<$ty> for &$to<'d, F, I, S>
            where
                F: Copy + ToMut<f64> + PartialEq,
                I: Copy + ToMut<i64> + PartialEq,
                S: Clone + ToMutStr<'d> + PartialEq,
            {
                fn eq(&self, other: &$ty) -> bool {
                    self.$as_method() == Some(*other as $num)
                }
            }

            impl<'a, 'd, F, I, S > PartialEq<$ty> for &mut $to<'d, F, I, S>
            where
                F: Copy + ToMut<f64> + PartialEq,
                I: Copy + ToMut<i64> + PartialEq,
                S: Clone + ToMutStr<'d> + PartialEq,
            {    fn eq(&self, other: &$ty) -> bool {
                    self.$as_method() == Some(*other as $num)
                }
            }
        )*)*
    }
}
