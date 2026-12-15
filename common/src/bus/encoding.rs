use std::{error::Error, fmt, ops::RangeInclusive};

use bytes::Bytes;
use chrono::{DateTime, Utc};

use crate::components::{
    metadata::{RangeWidth, Type},
    types::Value,
};

#[derive(Debug)]
pub struct DecodingError;

impl Error for DecodingError {}

impl fmt::Display for DecodingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "could not decode value from buffer")
    }
}

/// Decode a string.
pub fn read_string(buffer: &Bytes) -> Result<String, DecodingError> {
    let str = str::from_utf8(buffer).map_err(|_| DecodingError)?;
    Ok(str.to_owned())
}

/// Encode a string.
pub fn write_string(value: &str) -> Bytes {
    Bytes::copy_from_slice(value.as_bytes())
}

/// Decode a boolean.
pub fn read_bool(buffer: &Bytes) -> Result<bool, DecodingError> {
    if buffer.is_empty() {
        return Err(DecodingError);
    }

    Ok(buffer[0] != 0)
}

/// Encode a boolean.
pub fn write_bool(value: bool) -> Bytes {
    let byte_value: u8 = if value { 1 } else { 0 };
    Bytes::from(vec![byte_value])
}

/// Decode an unsigned 8-bit integer.
pub fn read_u8(buffer: &Bytes) -> Result<u8, DecodingError> {
    if buffer.is_empty() {
        return Err(DecodingError);
    }

    Ok(buffer[0])
}

/// Encode an unsigned 8-bit integer.
pub fn write_u8(value: u8) -> Bytes {
    Bytes::from(vec![value])
}

/// Decode a signed 8-bit integer.
pub fn read_i8(buffer: &Bytes) -> Result<i8, DecodingError> {
    if buffer.is_empty() {
        return Err(DecodingError);
    }

    Ok(buffer[0] as i8)
}

/// Encode a signed 8-bit integer.
pub fn write_i8(value: i8) -> Bytes {
    Bytes::from(vec![value as u8])
}

/// Decode an unsigned 32-bit integer.
pub fn read_u32(buffer: &Bytes) -> Result<u32, DecodingError> {
    if buffer.len() < 4 {
        return Err(DecodingError);
    }

    Ok(u32::from_le_bytes(buffer[0..4].try_into().unwrap()))
}

/// Encode an unsigned 32-bit integer.
pub fn write_u32(value: u32) -> Bytes {
    Bytes::copy_from_slice(&value.to_le_bytes())
}

/// Decode a signed 32-bit integer.
pub fn read_i32(buffer: &Bytes) -> Result<i32, DecodingError> {
    if buffer.len() < 4 {
        return Err(DecodingError);
    }

    Ok(i32::from_le_bytes(buffer[0..4].try_into().unwrap()))
}

/// Encode a signed 32-bit integer.
pub fn write_i32(value: i32) -> Bytes {
    Bytes::copy_from_slice(&value.to_le_bytes())
}

/// Decode a 32-bit floating point number.
pub fn read_float(buffer: &Bytes) -> Result<f64, DecodingError> {
    if buffer.len() < 4 {
        return Err(DecodingError);
    }

    Ok(f32::from_le_bytes(buffer[0..4].try_into().unwrap()) as f64)
}

/// Encode a 32-bit floating point number.
pub fn write_float(value: f64) -> Bytes {
    Bytes::copy_from_slice(&(value as f32).to_le_bytes())
}

/// Decode a signed 64-bit integer.
pub fn read_i64(buffer: &Bytes) -> Result<i64, DecodingError> {
    if buffer.len() < 8 {
        return Err(DecodingError);
    }

    Ok(i64::from_le_bytes(buffer[0..8].try_into().unwrap()))
}

/// Encode a signed 64-bit integer.
pub fn write_i64(value: i64) -> Bytes {
    Bytes::copy_from_slice(&value.to_le_bytes())
}

/// Decode an instant, carried as milliseconds since the Unix epoch.
///
/// Milliseconds in an i64 reach past year 290000 either way, and they are
/// also what a browser reads as a date, so the UI needs no scaling.
pub fn read_datetime(buffer: &Bytes) -> Result<DateTime<Utc>, DecodingError> {
    DateTime::from_timestamp_millis(read_i64(buffer)?).ok_or(DecodingError)
}

/// Encode an instant, carried as milliseconds since the Unix epoch.
pub fn write_datetime(value: DateTime<Utc>) -> Bytes {
    write_i64(value.timestamp_millis())
}

/// Decode a value based on its type.
pub fn read_value(ty: &Type, buffer: &Bytes) -> Result<Value, DecodingError> {
    match ty {
        Type::Range(range) => read_range(range, buffer).map(Value::Range),
        Type::Text => read_string(buffer).map(Value::Text),
        Type::Float => read_float(buffer).map(Value::Float),
        Type::Bool => read_bool(buffer).map(Value::Bool),
        Type::Enum(values) => read_enum(values, buffer).map(Value::Enum),
        Type::Datetime => read_datetime(buffer).map(Value::Datetime),
    }
}

/// Encode a value based on its type.
pub fn write_value(ty: &Type, value: &Value) -> Bytes {
    match ty {
        Type::Range(range) => write_range(range, value.as_range().expect("Value is not a range")),
        Type::Text => write_string(value.as_text().expect("Value is not a text")),
        Type::Float => write_float(value.as_float().expect("Value is not a float")),
        Type::Bool => write_bool(value.as_bool().expect("Value is not a bool")),
        Type::Enum(values) => write_enum(values, value.as_enum().expect("Value is not an enum")),
        Type::Datetime => write_datetime(value.as_datetime().expect("Value is not a datetime")),
    }
}

fn read_range(range: &RangeInclusive<i64>, buffer: &Bytes) -> Result<i64, DecodingError> {
    match RangeWidth::of(range).ok_or(DecodingError)? {
        RangeWidth::U8 => Ok(read_u8(buffer)? as i64),
        RangeWidth::I8 => Ok(read_i8(buffer)? as i64),
        RangeWidth::U32 => Ok(read_u32(buffer)? as i64),
        RangeWidth::I32 => Ok(read_i32(buffer)? as i64),
    }
}

fn write_range(range: &RangeInclusive<i64>, value: i64) -> Bytes {
    let width = RangeWidth::of(range).expect("Range bounds are too big for the bus");

    match width {
        RangeWidth::U8 => write_u8(value as u8),
        RangeWidth::I8 => write_i8(value as i8),
        RangeWidth::U32 => write_u32(value as u32),
        RangeWidth::I32 => write_i32(value as i32),
    }
}

fn read_enum(values: &[String], buffer: &Bytes) -> Result<String, DecodingError> {
    let value = read_string(buffer)?;
    if !values.contains(&value) {
        return Err(DecodingError);
    }
    Ok(value)
}

fn write_enum(_values: &[String], value: &str) -> Bytes {
    write_string(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_datetime_survives_the_round_trip_to_the_millisecond() {
        let value = DateTime::from_timestamp_millis(1797322714210).unwrap();
        let buffer = write_datetime(value);

        assert_eq!(buffer.len(), 8);
        assert_eq!(read_datetime(&buffer).unwrap(), value);
    }

    #[test]
    fn a_datetime_before_the_epoch_survives_the_round_trip() {
        let value = DateTime::from_timestamp_millis(-1234567890123).unwrap();

        assert_eq!(read_datetime(&write_datetime(value)).unwrap(), value);
    }

    #[test]
    fn a_short_buffer_is_a_decoding_error_rather_than_a_panic() {
        let buffer = Bytes::from_static(&[0, 1, 2, 3]);

        assert!(read_datetime(&buffer).is_err());
    }

    #[test]
    fn a_range_is_carried_in_the_narrowest_width_that_holds_it() {
        assert_eq!(write_range(&(0..=100), 42).len(), 1);
        assert_eq!(write_range(&(-128..=127), -5).len(), 1);
        assert_eq!(write_range(&(0..=16777215), 70000).len(), 4);
        assert_eq!(write_range(&(-2147483648..=2147483647), -70000).len(), 4);

        assert_eq!(
            read_range(&(0..=16777215), &write_range(&(0..=16777215), 70000)).unwrap(),
            70000
        );
    }
}
