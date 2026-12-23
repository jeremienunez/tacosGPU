//! The kinds of metadata values and how one value is read.
use super::byte_reader::Cursor;
use super::error::GgufError;
use super::limits::GgufLimits;
use super::metadata_array::GgufArray;

/// Metadata value types, with their GGUF identifiers 0 to 12.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GgufType {
    U8,
    I8,
    U16,
    I16,
    U32,
    I32,
    F32,
    Bool,
    String,
    Array,
    U64,
    I64,
    F64,
}

impl GgufType {
    pub(super) fn from_id(id: u32) -> Result<Self, GgufError> {
        Ok(match id {
            0 => Self::U8,
            1 => Self::I8,
            2 => Self::U16,
            3 => Self::I16,
            4 => Self::U32,
            5 => Self::I32,
            6 => Self::F32,
            7 => Self::Bool,
            8 => Self::String,
            9 => Self::Array,
            10 => Self::U64,
            11 => Self::I64,
            12 => Self::F64,
            _ => return Err(GgufError::InvalidMetadataType),
        })
    }

    /// Bytes of one element, for the types that have a fixed size.
    pub(super) fn fixed_size(self) -> Option<usize> {
        match self {
            Self::U8 | Self::I8 | Self::Bool => Some(1),
            Self::U16 | Self::I16 => Some(2),
            Self::U32 | Self::I32 | Self::F32 => Some(4),
            Self::U64 | Self::I64 | Self::F64 => Some(8),
            Self::String | Self::Array => None,
        }
    }
}

/// One metadata value. Strings and arrays borrow the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GgufValue<'a> {
    U8(u8),
    I8(i8),
    U16(u16),
    I16(i16),
    U32(u32),
    I32(i32),
    F32(f32),
    Bool(bool),
    String(&'a str),
    Array(GgufArray<'a>),
    U64(u64),
    I64(i64),
    F64(f64),
}

impl<'a> GgufValue<'a> {
    /// The value of any unsigned integer type.
    pub fn as_u64(&self) -> Option<u64> {
        match *self {
            Self::U8(value) => Some(u64::from(value)),
            Self::U16(value) => Some(u64::from(value)),
            Self::U32(value) => Some(u64::from(value)),
            Self::U64(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&'a str> {
        match *self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }
}

fn read_scalar<'a>(
    cursor: &mut Cursor<'a>,
    kind: GgufType,
    limits: &GgufLimits,
) -> Result<GgufValue<'a>, GgufError> {
    Ok(match kind {
        GgufType::U8 => GgufValue::U8(u8::from_le_bytes(cursor.array()?)),
        GgufType::I8 => GgufValue::I8(i8::from_le_bytes(cursor.array()?)),
        GgufType::U16 => GgufValue::U16(u16::from_le_bytes(cursor.array()?)),
        GgufType::I16 => GgufValue::I16(i16::from_le_bytes(cursor.array()?)),
        GgufType::U32 => GgufValue::U32(u32::from_le_bytes(cursor.array()?)),
        GgufType::I32 => GgufValue::I32(i32::from_le_bytes(cursor.array()?)),
        GgufType::F32 => GgufValue::F32(f32::from_le_bytes(cursor.array()?)),
        GgufType::U64 => GgufValue::U64(u64::from_le_bytes(cursor.array()?)),
        GgufType::I64 => GgufValue::I64(i64::from_le_bytes(cursor.array()?)),
        GgufType::F64 => GgufValue::F64(f64::from_le_bytes(cursor.array()?)),
        GgufType::Bool => match cursor.array()? {
            [0] => GgufValue::Bool(false),
            [1] => GgufValue::Bool(true),
            _ => return Err(GgufError::InvalidBool),
        },
        GgufType::String => {
            GgufValue::String(cursor.string(limits.max_string_bytes, GgufError::StringTooLong)?)
        }
        GgufType::Array => return Err(GgufError::InvalidMetadataType),
    })
}

pub(super) fn read_value<'a>(
    cursor: &mut Cursor<'a>,
    limits: &GgufLimits,
) -> Result<GgufValue<'a>, GgufError> {
    let kind = GgufType::from_id(cursor.u32()?)?;
    if kind != GgufType::Array {
        return read_scalar(cursor, kind, limits);
    }
    let element = GgufType::from_id(cursor.u32()?)?;
    let len = cursor.length(limits.max_array_elements, GgufError::ArrayTooLong)?;
    let start = cursor.pos;
    match element.fixed_size() {
        Some(size) => {
            let bytes = len.checked_mul(size).ok_or(GgufError::SizeOverflow)?;
            let payload = cursor.take(bytes)?;
            if element == GgufType::Bool && payload.iter().any(|&byte| byte > 1) {
                return Err(GgufError::InvalidBool);
            }
        }
        None if element == GgufType::String => {
            // Each element takes at least its eight-byte length, so the walk
            // stops within remaining / 8 steps whatever count is stored.
            for _ in 0..len {
                cursor.string(limits.max_string_bytes, GgufError::StringTooLong)?;
            }
        }
        None => return Err(GgufError::InvalidMetadataType),
    }
    let payload = cursor.bytes.get(start..cursor.pos).ok_or(GgufError::Truncated)?;
    Ok(GgufValue::Array(GgufArray { element, len, payload }))
}
