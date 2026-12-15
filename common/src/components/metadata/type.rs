use regex::Regex;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use std::{fmt, num::ParseIntError, ops, ops::RangeInclusive, str};

/// Type represents the type of a member, which can be Range, Text, Float, Bool, Enum or Datetime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    /// Range represents a type that accepts an integer value within a specified range, defined by a minimum and maximum value.
    Range(RangeInclusive<i64>),

    /// Text represents a type that accepts a string value, which can be used for textual data such as names, descriptions or messages.
    Text,

    /// Float represents a type that accepts a floating-point value, which can be used for numerical data such as measurements, temperatures or brightness levels.
    Float,

    /// Bool represents a type that accepts a boolean value, which can be used for binary data such as on/off states, true/false conditions or enabled/disabled settings.
    Bool,

    /// Enum represents a type that accepts a string value from a predefined list of options, which can be used for categorical data such as modes, colors or levels.
    Enum(EnumValues),

    /// Datetime represents a type that accepts an instant in time, which can be used for moments such as the next occurrence of a schedule.
    Datetime,
}

/// The width the bus carries a range in.
///
/// The parser refuses a range no width here can hold, so the encoder only
/// ever meets bounds it can carry. Keeping the choice in one place is what
/// stops the declared type and the wire from drifting apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeWidth {
    U8,
    I8,
    U32,
    I32,
}

impl RangeWidth {
    /// The narrowest width holding both bounds, or nothing if none does.
    pub fn of(range: &RangeInclusive<i64>) -> Option<Self> {
        let (min, max) = (*range.start(), *range.end());

        if min >= 0 && max <= u8::MAX as i64 {
            Some(RangeWidth::U8)
        } else if min >= i8::MIN as i64 && max <= i8::MAX as i64 {
            Some(RangeWidth::I8)
        } else if min >= 0 && max <= u32::MAX as i64 {
            Some(RangeWidth::U32)
        } else if min >= i32::MIN as i64 && max <= i32::MAX as i64 {
            Some(RangeWidth::I32)
        } else {
            None
        }
    }
}

impl Type {
    /// Builds an enum type from the values it accepts.
    pub fn enum_of(values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Type::Enum(EnumValues::new(values))
    }
}

/// The values an enum accepts, in order.
///
/// The order a value is declared in is not part of the type: the bus carries an
/// enum value as a string, never as a position. Sorting the values here is what
/// lets two enums offering the same values be spelled the same way everywhere,
/// so that plain equality answers whether a type changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumValues(Vec<String>);

impl EnumValues {
    pub fn new(values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut values: Vec<String> = values.into_iter().map(Into::into).collect();
        values.sort();
        EnumValues(values)
    }
}

impl ops::Deref for EnumValues {
    type Target = [String];

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> IntoIterator for &'a EnumValues {
    type Item = &'a String;
    type IntoIter = std::slice::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl str::FromStr for Type {
    type Err = TypeParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        lazy_static::lazy_static! {
            static ref PARSER: Regex = Regex::new(r"([a-z]+)(.*)").unwrap();
            static ref RANGE_PARSER: Regex = Regex::new(r"\[(-?\d+);(-?\d+)\]").unwrap();
            static ref ENUM_PARSER: Regex = Regex::new(r"\{(.[\w_\-,]+)\}").unwrap();
        }

        let matchs = PARSER
            .captures(input)
            .ok_or_else(|| TypeParseError::new(input, TypeParseErrorReason::InvalidType))?;

        let base_type: &str;
        let args: &str;

        match matchs.len() {
            2 => {
                base_type = &matchs[1];
                args = "";
            }
            3 => {
                base_type = &matchs[1];
                args = &matchs[2];
            }

            _ => {
                return Err(TypeParseError::new(
                    input,
                    TypeParseErrorReason::BadMatchLen,
                ));
            }
        }

        match base_type {
            "range" => {
                let matchs = RANGE_PARSER
                    .captures(args)
                    .ok_or_else(|| TypeParseError::new(input, TypeParseErrorReason::BadArgs))?;
                if matchs.len() != 3 {
                    return Err(TypeParseError::new(input, TypeParseErrorReason::BadArgs));
                }

                let min = matchs[1].parse::<i64>().map_err(|err| {
                    TypeParseError::new(input, TypeParseErrorReason::BadValue(err))
                })?;
                let max = matchs[2].parse::<i64>().map_err(|err| {
                    TypeParseError::new(input, TypeParseErrorReason::BadValue(err))
                })?;

                if min >= max {
                    return Err(TypeParseError::new(input, TypeParseErrorReason::MinMax));
                }

                let range = min..=max;

                if RangeWidth::of(&range).is_none() {
                    return Err(TypeParseError::new(
                        input,
                        TypeParseErrorReason::NotRepresentable,
                    ));
                }

                Ok(Type::Range(range))
            }
            "text" => {
                if !args.is_empty() {
                    return Err(TypeParseError::new(
                        input,
                        TypeParseErrorReason::UnexpectedArgs,
                    ));
                }
                Ok(Type::Text)
            }
            "float" => {
                if !args.is_empty() {
                    return Err(TypeParseError::new(
                        input,
                        TypeParseErrorReason::UnexpectedArgs,
                    ));
                }
                Ok(Type::Float)
            }
            "bool" => {
                if !args.is_empty() {
                    return Err(TypeParseError::new(
                        input,
                        TypeParseErrorReason::UnexpectedArgs,
                    ));
                }
                Ok(Type::Bool)
            }
            "enum" => {
                let matchs = ENUM_PARSER
                    .captures(args)
                    .ok_or_else(|| TypeParseError::new(input, TypeParseErrorReason::BadArgs))?;
                if matchs.len() != 2 {
                    return Err(TypeParseError::new(input, TypeParseErrorReason::BadArgs));
                }

                let values: Vec<String> = matchs[1].split(",").map(String::from).collect();
                if values.len() < 2 {
                    return Err(TypeParseError::new(input, TypeParseErrorReason::BadArgs));
                }

                Ok(Type::enum_of(values))
            }
            "datetime" => {
                if !args.is_empty() {
                    return Err(TypeParseError::new(
                        input,
                        TypeParseErrorReason::UnexpectedArgs,
                    ));
                }
                Ok(Type::Datetime)
            }
            _ => Err(TypeParseError::new(
                input,
                TypeParseErrorReason::UnknownType,
            )),
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Range(range) => write!(f, "range[{};{}]", range.start(), range.end()),
            Type::Text => write!(f, "text"),
            Type::Float => write!(f, "float"),
            Type::Bool => write!(f, "bool"),
            Type::Enum(list) => write!(f, "enum{{{}}}", list.join(",")),
            Type::Datetime => write!(f, "datetime"),
        }
    }
}

impl Serialize for Type {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Type {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(de::Error::custom)
    }
}

#[derive(Debug, Clone)]
pub struct TypeParseError {
    pub input: String,
    pub reason: TypeParseErrorReason,
}

#[derive(Debug, Clone)]
pub enum TypeParseErrorReason {
    InvalidType,
    BadMatchLen,
    BadArgs,
    UnexpectedArgs,
    UnknownType,
    BadValue(ParseIntError),
    MinMax,
    NotRepresentable,
}

impl TypeParseError {
    pub fn new(input: &str, reason: TypeParseErrorReason) -> Self {
        TypeParseError {
            input: input.into(),
            reason,
        }
    }
}

impl fmt::Display for TypeParseError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        match &self.reason {
            TypeParseErrorReason::InvalidType => {
                write!(fmt, "Invalid type '{}'", self.input)
            }
            TypeParseErrorReason::BadMatchLen => {
                write!(fmt, "Invalid type '{}' (bad match len)", self.input)
            }
            TypeParseErrorReason::BadArgs => {
                write!(fmt, "Invalid type '{}' (bad args)", self.input)
            }
            TypeParseErrorReason::UnexpectedArgs => {
                write!(fmt, "Invalid type '{}' (unexpected args)", self.input)
            }
            TypeParseErrorReason::BadValue(source) => {
                write!(fmt, "Invalid type '{}' ({})", self.input, source)
            }
            TypeParseErrorReason::MinMax => {
                write!(fmt, "Invalid type '{}' (min >= max)", self.input)
            }
            TypeParseErrorReason::UnknownType => {
                write!(fmt, "Invalid type '{}' (unknown type)", self.input)
            }
            TypeParseErrorReason::NotRepresentable => {
                write!(
                    fmt,
                    "Invalid type '{}' (bounds too big for the bus, which carries a range as u8, i8, u32 or i32)",
                    self.input
                )
            }
        }
    }
}

impl std::error::Error for TypeParseError {}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn test_parse_type(str: &str) {
        let typ = Type::from_str(str).unwrap();
        assert_eq!(typ.to_string(), str);
    }

    #[test]
    fn test_parse_range() {
        test_parse_type("range[-12;42]");
    }

    #[test]
    fn test_parse_text() {
        test_parse_type("text");
    }

    #[test]
    fn test_parse_float() {
        test_parse_type("float");
    }

    #[test]
    fn test_parse_bool() {
        test_parse_type("bool");
    }

    #[test]
    fn test_parse_enum() {
        test_parse_type("enum{one,three,two}");
    }

    /// The same values declared in any order are the same type, spelled the
    /// same way. A device publishes its own order; a project file holds
    /// whatever was stored; neither should read as a change.
    #[test]
    fn test_enum_values_are_sorted_whatever_the_order_they_arrive_in() {
        let declared = Type::from_str("enum{off,heat-cool,cool,heat,dry,fan-only}").unwrap();
        let stored = Type::from_str("enum{cool,dry,fan-only,heat,heat-cool,off}").unwrap();

        assert_eq!(declared, stored);
        assert_eq!(
            declared.to_string(),
            "enum{cool,dry,fan-only,heat,heat-cool,off}"
        );
        assert_eq!(Type::enum_of(["two", "one"]), Type::enum_of(["one", "two"]));
    }

    #[test]
    fn test_enum_equality_still_compares_values() {
        assert_ne!(
            Type::enum_of(["a", "b", "c"]),
            Type::enum_of(["a", "b", "d"])
        );
        assert_ne!(Type::enum_of(["a", "b", "c"]), Type::enum_of(["a", "b"]));
    }

    #[test]
    fn test_parse_datetime() {
        test_parse_type("datetime");
    }

    /// A range the bus cannot carry is refused where it is written, rather
    /// than panicking in the encoder the first time a value goes out.
    #[test]
    fn a_range_wider_than_the_bus_can_carry_is_refused() {
        assert!(Type::from_str("range[0;16777215]").is_ok());
        assert!(Type::from_str("range[-2147483648;2147483647]").is_ok());
        assert!(Type::from_str("range[0;4294967295]").is_ok());

        assert!(Type::from_str("range[0;4294967296]").is_err());
        assert!(Type::from_str("range[-2147483649;0]").is_err());
        assert!(Type::from_str("range[0;9999999999]").is_err());
    }
}
