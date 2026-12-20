use alloc::borrow::Cow;
use core::marker::PhantomData;
use yam_parser::{ScalarType, ScalarValue, Tag};

/// An enumeration representing a YAML scalar value.
///
/// This enum can represent various scalar types commonly found in YAML data.
///
/// Generics:
/// - `'a`: Lifetime parameter for borrowed data (e.g., strings).
/// - `FLOAT`: The type to represent floating-point numbers (defaults to `f64`).
/// - `STR`: The type to represent string-like scalar values (defaults to `Cow<'a, str>`).
/// - `INT`: The type to represent integer values (defaults to `i64`).
///
#[derive(Debug)]
pub enum YamlScalar<'a, FLOAT = f64, INT = i64, STR = Cow<'a, str>> {
    /// Null value
    Null(PhantomData<&'a ()>),
    /// String value
    String(STR),
    /// Boolean value with `true` or `false`
    Bool(bool),
    /// Floating point value like `1.2`, `2.3323`
    FloatingPoint(FLOAT),
    /// Integer value like `1`, `2`, `10`
    Integer(INT),
}

impl<F, S, I> YamlScalar<'_, F, S, I> {
    /// Creates a [`YamlScalar`] with null value.
    #[must_use]
    pub fn null() -> Self {
        YamlScalar::Null(PhantomData)
    }
}

impl<F, S, I> PartialEq for YamlScalar<'_, F, S, I>
where
    F: PartialEq,
    S: PartialEq,
    I: PartialEq,
{
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (YamlScalar::Null(_), YamlScalar::Null(_)) => true,
            (YamlScalar::String(s1), YamlScalar::String(s2)) => s1 == s2,
            (YamlScalar::Bool(s1), YamlScalar::Bool(s2)) => s1 == s2,
            (YamlScalar::Integer(s1), YamlScalar::Integer(s2)) => s1 == s2,
            (YamlScalar::FloatingPoint(s1), YamlScalar::FloatingPoint(s2)) => s1 == s2,
            (_, _) => false,
        }
    }
}

impl<'a> YamlScalar<'a> {
    #[must_use]
    /// Parse a scalar node representation into a [`YamlScalar`].
    ///
    /// If `tag` is not [`None`]:
    ///   - If the handle is `tag:yaml.org,2022:`, attempt to parse as the given suffix. If parsing
    ///     fails or the suffix is unknown, return [`None`].
    ///   - If the handle is unknown, use the fallback parsing schema.
    ///
    /// # Return
    /// Returns the parsed [`YamlScalar`].
    ///
    pub fn parse_from_scalar(value: ScalarValue<'a>) -> Option<Self> {
        Self::parse_from_cow_and_metadata(value.value, value.scalar_type, value.tag)
    }
}

impl<'a, F, S, I> YamlScalar<'a, F, I, S>
where
    F: From<f64>,
    S: From<Cow<'a, str>>,
    I: From<i64>,
{
    #[must_use]
    /// Parse a scalar node representation into a [`YamlScalar`].
    ///
    /// If `tag` is not [`None`]:
    ///   - If the handle is `tag:yaml.org,2022:`, attempt to parse as the given suffix. If parsing
    ///     fails or the suffix is unknown, return [`None`].
    ///   - If the handle is unknown, use the fallback parsing schema.
    ///
    /// # Return
    /// Returns the parsed [`YamlScalar`].
    ///
    pub fn parse_from_cow_and_metadata(
        v: Cow<'a, str>,
        scalar_type: ScalarType,
        tag: Option<Cow<'a, Tag>>,
    ) -> Option<Self> {
        if scalar_type != ScalarType::Plain {
            // Any quoted scalar is a string.
            Some(Self::String(v.into()))
        } else if let Some(tag) = tag {
            if tag.is_yaml_core_schema() {
                match tag.suffix.as_ref() {
                    "bool" => v.parse::<bool>().ok().map(|x| Self::Bool(x)),
                    "int" => parse_i64_from_cow(&v).ok().map(|x| Self::Integer(x.into())),
                    "float" => parse_core_schema_fp(&v).map(|x| Self::FloatingPoint(x.into())),
                    "null" => {
                        if ScalarValue::is_null_tagged(&v, &tag) {
                            Some(Self::Null(PhantomData))
                        } else {
                            None
                        }
                    }
                    "str" => Some(Self::String(v.into())),
                    // If we have a tag we do not recognize, return `None`.
                    _ => None,
                }
            } else {
                // If we have a tag we do not recognize, parse it regularly.
                // This will sound more intuitive when instance reading tagged scalars like
                // `!degree 50`.
                Some(Self::parse_from_cow(v))
            }
        } else {
            // No tag means we have to guess.
            Some(Self::parse_from_cow(v))
        }
    }

    /// Parse a scalar node representation into a [`YamlScalar`].
    ///
    /// This function cannot fail. It will fall back to [`YamlScalar::String`] if everything else fails.
    ///
    /// # Return
    /// Returns the parsed [`YamlScalar`].
    #[must_use]
    pub fn parse_from_cow(v: Cow<'a, str>) -> Self {
        let s = &*v;
        let bytes = s.as_bytes();

        if bytes.len() >= 2 {
            match (bytes[0], bytes[1]) {
                (b'0', b'x') => {
                    if let Ok(i) = i64::from_str_radix(&s[2..], 16) {
                        return Self::Integer(i.into());
                    }
                }
                (b'0', b'o') => {
                    if let Ok(i) = i64::from_str_radix(&s[2..], 8) {
                        return Self::Integer(i.into());
                    }
                }
                (b'+', _) => {
                    if let Ok(i) = s[1..].parse::<i64>() {
                        return Self::Integer(i.into());
                    }
                }
                _ => {}
            }
        }

        match bytes.len() {
            0 => return Self::Null(PhantomData),
            1 if bytes[0] == b'~' => return Self::Null(PhantomData),
            4 => {
                let f = bytes[0] & 0xDF;
                if f == b'N' && matches!(s, "null" | "Null" | "NULL") {
                    return Self::Null(PhantomData);
                } else if f == b'T' && matches!(s, "true" | "True" | "TRUE") {
                    return Self::Bool(true);
                }
            }
            5 if matches!(s, "false" | "False" | "FALSE") => {
                return Self::Bool(false);
            }
            _ => {}
        }

        if let Ok(integer) = parse_i64_from_cow(s) {
            return Self::Integer(integer.into());
        }

        if let Some(float) = parse_core_schema_fp(s) {
            return Self::FloatingPoint(float.into());
        }

        Self::String(v.into())
    }
}

/// Parse the given string as a floating point according to the core schema.
///
/// See [10.2.1.4](https://yaml.org/spec/1.2.2/#10214-floating-point) for the floating point
/// definition.
///
/// # Return
/// Returns `Some` if parsing succeeds, `None` otherwise. This function is used in the process of
/// parsing scalars, where failing to parse a scalar as a floating point is not an error. As such,
/// this function purposefully does not return a `Result`.
pub fn parse_core_schema_fp(v: &str) -> Option<f64> {
    match v {
        ".inf" | ".Inf" | ".INF" | "+.inf" | "+.Inf" | "+.INF" => Some(f64::INFINITY),
        "-.inf" | "-.Inf" | "-.INF" => Some(f64::NEG_INFINITY),
        ".nan" | ".NaN" | ".NAN" => Some(f64::NAN),
        // Test that `v` contains a digit so as not to pass in strings like `inf`,
        // which rust will parse as a float.
        _ if v.as_bytes().iter().any(u8::is_ascii_digit) => v.parse::<f64>().ok(),
        _ => None,
    }
}

#[doc(hidden)]
pub fn parse_i64_from_cow(v: &str) -> Result<i64, core::num::ParseIntError> {
    v.parse::<i64>()
}

impl<F, STR, INT> Clone for YamlScalar<'_, F, INT, STR>
where
    F: Copy,
    STR: Clone,
    INT: Copy,
{
    fn clone(&self) -> Self {
        match self {
            YamlScalar::Null(a) => YamlScalar::Null(*a),
            YamlScalar::String(s) => YamlScalar::String(s.clone()),
            YamlScalar::FloatingPoint(f) => YamlScalar::FloatingPoint(*f),
            YamlScalar::Bool(b) => YamlScalar::Bool(*b),
            YamlScalar::Integer(i) => YamlScalar::Integer(*i),
        }
    }
}
