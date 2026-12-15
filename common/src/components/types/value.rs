use std::fmt;

use chrono::{DateTime, Local, TimeZone, Utc};

use crate::components::metadata;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Range(i64),
    Text(String),
    Float(f64),
    Bool(bool),
    Enum(String),
    Datetime(DateTime<Utc>),
}

impl Value {
    /// If the value is a Range, return its inner i64 value. Otherwise, return None.
    pub fn as_range(&self) -> Option<i64> {
        if let Value::Range(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// If the value is a Text, return its inner String value. Otherwise, return None.
    pub fn as_text(&self) -> Option<&str> {
        if let Value::Text(value) = self {
            Some(value)
        } else {
            None
        }
    }

    /// If the value is a Float, return its inner f64 value. Otherwise, return None.
    pub fn as_float(&self) -> Option<f64> {
        if let Value::Float(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// If the value is a Bool, return its inner bool value. Otherwise, return None.
    pub fn as_bool(&self) -> Option<bool> {
        if let Value::Bool(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// If the value is an Enum, return its inner String value. Otherwise, return None.
    pub fn as_enum(&self) -> Option<&str> {
        if let Value::Enum(value) = self {
            Some(value)
        } else {
            None
        }
    }

    /// If the value is a Datetime, return its instant. Otherwise, return None.
    pub fn as_datetime(&self) -> Option<DateTime<Utc>> {
        if let Value::Datetime(value) = self {
            Some(*value)
        } else {
            None
        }
    }

    /// Indicate if the value is valid for the type
    pub fn is_valid(&self, ty: &metadata::Type) -> bool {
        match ty {
            metadata::Type::Range(range) => {
                if let Some(value) = self.as_range() {
                    range.contains(&value)
                } else {
                    false
                }
            }

            metadata::Type::Text => self.as_text().is_some(),
            metadata::Type::Float => self.as_float().is_some(),
            metadata::Type::Bool => self.as_bool().is_some(),

            metadata::Type::Enum(values) => {
                if let Some(value) = self.as_enum() {
                    values.iter().any(|v| v == value)
                } else {
                    false
                }
            }

            metadata::Type::Datetime => self.as_datetime().is_some(),
        }
    }
}

pub trait TypedFrom<T>: Sized {
    fn typed_from(value: T, ty: &metadata::Type) -> Self;
}

pub trait TypedInto<T>: Sized {
    fn typed_into(self, ty: &metadata::Type) -> T;
}

impl<T, U> TypedInto<U> for T
where
    U: TypedFrom<T>,
{
    fn typed_into(self, ty: &metadata::Type) -> U {
        U::typed_from(self, ty)
    }
}

pub trait TypedTryFrom<T>: Sized {
    type Error;

    fn typed_try_from(value: T, ty: &metadata::Type) -> Result<Self, Self::Error>;
}

pub trait TypedTryInto<T>: Sized {
    type Error;

    fn typed_try_into(self, ty: &metadata::Type) -> Result<T, Self::Error>;
}

impl<T, U> TypedTryInto<U> for T
where
    U: TypedTryFrom<T>,
{
    type Error = U::Error;

    fn typed_try_into(self, ty: &metadata::Type) -> Result<U, U::Error> {
        U::typed_try_from(self, ty)
    }
}

impl TypedFrom<i64> for Value {
    fn typed_from(value: i64, ty: &metadata::Type) -> Self {
        if let metadata::Type::Range(range) = ty
            && *range.start() <= value
            && value <= *range.end()
        {
            return Value::Range(value);
        }

        panic!("Cannot convert from i64 to Value of type {:?}", ty);
    }
}

impl TypedFrom<String> for Value {
    fn typed_from(value: String, ty: &metadata::Type) -> Self {
        match ty {
            metadata::Type::Text => Value::Text(value),
            metadata::Type::Enum(list) => {
                if !is_enum_member(list, &value) {
                    panic!(
                        "Unexpected enum value '{}'. (possibles values: [{}])",
                        value,
                        list.join(", ")
                    );
                }
                Value::Enum(value)
            }
            _ => panic!("Cannot convert from String to Value of type {:?}", ty),
        }
    }
}

fn is_enum_member(list: &[String], value: &String) -> bool {
    list.iter().any(|candidate| candidate == value)
}

impl TypedFrom<f64> for Value {
    fn typed_from(value: f64, ty: &metadata::Type) -> Self {
        if let metadata::Type::Float = ty {
            return Value::Float(value);
        }

        panic!("Cannot convert from f64 to Value of type {:?}", ty);
    }
}

/// Any zone may be handed in; the bus carries the instant, not the zone.
impl<Tz: TimeZone> TypedFrom<DateTime<Tz>> for Value {
    fn typed_from(value: DateTime<Tz>, ty: &metadata::Type) -> Self {
        if let metadata::Type::Datetime = ty {
            return Value::Datetime(value.with_timezone(&Utc));
        }

        panic!("Cannot convert from DateTime to Value of type {:?}", ty);
    }
}

impl TypedFrom<bool> for Value {
    fn typed_from(value: bool, ty: &metadata::Type) -> Self {
        if let metadata::Type::Bool = ty {
            return Value::Bool(value);
        }

        panic!("Cannot convert from bool to Value of type {:?}", ty);
    }
}

impl TypedTryFrom<Value> for i64 {
    type Error = ValueConversionError;

    fn typed_try_from(value: Value, ty: &metadata::Type) -> Result<Self, Self::Error> {
        if let Value::Range(value) = value {
            Ok(value)
        } else {
            Err(ValueConversionError::ValueMismatch(ValueMismatchData {
                native_type: "i64",
                ty: ty.clone(),
                value,
            }))
        }
    }
}

impl TypedTryFrom<Value> for String {
    type Error = ValueConversionError;

    fn typed_try_from(value: Value, ty: &metadata::Type) -> Result<Self, Self::Error> {
        match ty {
            metadata::Type::Enum(list) => {
                if let Value::Enum(value) = &value
                    && is_enum_member(list, value)
                {
                    return Ok(value.clone());
                }

                Err(ValueConversionError::ValueMismatch(ValueMismatchData {
                    native_type: "String",
                    ty: ty.clone(),
                    value,
                }))
            }
            metadata::Type::Text => {
                if let Value::Text(value) = value {
                    return Ok(value);
                }

                Err(ValueConversionError::ValueMismatch(ValueMismatchData {
                    native_type: "String",
                    ty: ty.clone(),
                    value,
                }))
            }

            _ => Err(ValueConversionError::TypeMismatch(TypeMismatchData {
                native_type: "String",
                ty: ty.clone(),
            })),
        }
    }
}

impl TypedTryFrom<Value> for f64 {
    type Error = ValueConversionError;

    fn typed_try_from(value: Value, ty: &metadata::Type) -> Result<Self, Self::Error> {
        if let metadata::Type::Float = ty {
        } else {
            return Err(ValueConversionError::TypeMismatch(TypeMismatchData {
                native_type: "f64",
                ty: ty.clone(),
            }));
        }

        if let Value::Float(value) = value {
            Ok(value)
        } else {
            Err(ValueConversionError::ValueMismatch(ValueMismatchData {
                native_type: "f64",
                ty: ty.clone(),
                value,
            }))
        }
    }
}

impl TypedTryFrom<Value> for bool {
    type Error = ValueConversionError;

    fn typed_try_from(value: Value, ty: &metadata::Type) -> Result<Self, Self::Error> {
        if let metadata::Type::Bool = ty {
        } else {
            return Err(ValueConversionError::TypeMismatch(TypeMismatchData {
                native_type: "bool",
                ty: ty.clone(),
            }));
        }

        if let Value::Bool(value) = value {
            Ok(value)
        } else {
            Err(ValueConversionError::ValueMismatch(ValueMismatchData {
                native_type: "bool",
                ty: ty.clone(),
                value,
            }))
        }
    }
}

impl TypedTryFrom<Value> for DateTime<Utc> {
    type Error = ValueConversionError;

    fn typed_try_from(value: Value, ty: &metadata::Type) -> Result<Self, Self::Error> {
        if let metadata::Type::Datetime = ty {
        } else {
            return Err(ValueConversionError::TypeMismatch(TypeMismatchData {
                native_type: "DateTime<Utc>",
                ty: ty.clone(),
            }));
        }

        if let Value::Datetime(value) = value {
            Ok(value)
        } else {
            Err(ValueConversionError::ValueMismatch(ValueMismatchData {
                native_type: "DateTime<Utc>",
                ty: ty.clone(),
                value,
            }))
        }
    }
}

impl TypedTryFrom<Value> for DateTime<Local> {
    type Error = ValueConversionError;

    fn typed_try_from(value: Value, ty: &metadata::Type) -> Result<Self, Self::Error> {
        DateTime::<Utc>::typed_try_from(value, ty).map(|value| value.with_timezone(&Local))
    }
}

#[derive(Debug, Clone)]
pub enum ValueConversionError {
    TypeMismatch(TypeMismatchData),
    ValueMismatch(ValueMismatchData),
}

#[derive(Debug, Clone)]
pub struct TypeMismatchData {
    native_type: &'static str,
    ty: metadata::Type,
}

#[derive(Debug, Clone)]
pub struct ValueMismatchData {
    native_type: &'static str,
    ty: metadata::Type,
    value: Value,
}

impl fmt::Display for ValueConversionError {
    fn fmt(&self, fmt: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ValueConversionError::TypeMismatch(data) => {
                write!(
                    fmt,
                    "Type mismatch: cannot convert {:?} into {}",
                    data.ty, data.native_type
                )
            }
            ValueConversionError::ValueMismatch(data) => {
                write!(
                    fmt,
                    "Value mismatch: cannot convert value {:?} of type {:?} into {}",
                    data.value, data.ty, data.native_type
                )
            }
        }
    }
}

impl std::error::Error for ValueConversionError {}
