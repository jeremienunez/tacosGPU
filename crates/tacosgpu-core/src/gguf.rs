//! Bounded, borrowed reader for the directory of a little-endian GGUF v3 file.
//!
//! One forward pass validates the header, every metadata pair and every tensor
//! entry with checked arithmetic. Nothing is copied or allocated: the caller
//! lends the file bytes and an index holding one `usize` per metadata pair and
//! per tensor. The accepted subset, the limits and the order in which errors
//! are reported are described in docs/GGUF.md.
use crate::{Error, Q1Matrix, Q1_BYTES, Q1_WEIGHTS};

/// The only file version this reader accepts.
pub const GGUF_VERSION: u32 = 3;
/// Alignment of the data section when `general.alignment` is absent.
pub const GGUF_DEFAULT_ALIGNMENT: usize = 32;
/// Longest metadata key, in bytes.
pub const GGUF_MAX_KEY_BYTES: usize = 65_535;
/// Longest tensor name, in bytes.
pub const GGUF_MAX_NAME_BYTES: usize = 63;
/// Highest tensor rank.
pub const GGUF_MAX_RANK: usize = 4;

const MAGIC: &[u8] = b"GGUF";
const ALIGNMENT_KEY: &str = "general.alignment";
/// Accessors read entries that `Gguf::read` already checked against the caller's limits.
const UNBOUNDED: GgufLimits = GgufLimits {
    max_metadata: usize::MAX,
    max_tensors: usize::MAX,
    max_string_bytes: usize::MAX,
    max_array_elements: usize::MAX,
};

/// Caller-chosen ceilings. A file that exceeds one is refused before the reader
/// does work proportional to the excess.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GgufLimits {
    /// Metadata key-value pairs.
    pub max_metadata: usize,
    /// Tensor directory entries.
    pub max_tensors: usize,
    /// Bytes of one string value or one string array element.
    pub max_string_bytes: usize,
    /// Elements of one metadata array.
    pub max_array_elements: usize,
}

impl Default for GgufLimits {
    fn default() -> Self {
        Self {
            max_metadata: 1024,
            max_tensors: 8192,
            max_string_bytes: 1 << 20,
            max_array_elements: 1 << 20,
        }
    }
}

/// Why a file was refused, or why a validated entry cannot be used as asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GgufError {
    /// The directory ends before a field it declares.
    Truncated,
    BadMagic,
    /// Carries the stored version. A big-endian version 3 file reads as `0x0300_0000`.
    UnsupportedVersion(u32),
    TooManyMetadata,
    TooManyTensors,
    StringTooLong,
    ArrayTooLong,
    /// The caller's index is shorter than the metadata pairs plus the tensors.
    IndexTooSmall {
        required: usize,
    },
    /// Empty key, key longer than `GGUF_MAX_KEY_BYTES`, or key containing NUL.
    InvalidKey,
    InvalidUtf8,
    /// Unknown value type, or an array of arrays.
    InvalidMetadataType,
    /// A boolean byte other than 0 or 1.
    InvalidBool,
    DuplicateKey,
    /// `general.alignment` is not a `u32` power of two.
    InvalidAlignment,
    /// Empty name, name longer than `GGUF_MAX_NAME_BYTES`, or name containing NUL.
    InvalidTensorName,
    DuplicateTensor,
    /// Rank outside `1..=GGUF_MAX_RANK`, or a rank the requested view cannot take.
    InvalidRank,
    /// A zero or negative dimension, or a Q1_0 row that is not whole blocks.
    InvalidDimensions,
    /// Carries the stored GGML type. Only F32 (0), F16 (1) and Q1_0 (41) are read.
    UnsupportedTensorType(u32),
    /// A size or file position that leaves `usize`, or an element count that leaves `i64`.
    SizeOverflow,
    /// A tensor does not start where the previous one, padded, ends.
    InvalidOffset,
    /// The bytes supplied end before the tensor payload does.
    DataOutOfBounds,
    /// The tensor is stored in another type than the one requested.
    TypeMismatch,
    /// The payload was located, then refused by the tensor view.
    Payload(Error),
}

impl core::fmt::Display for GgufError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}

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
    fn from_id(id: u32) -> Result<Self, GgufError> {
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
    fn fixed_size(self) -> Option<usize> {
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

/// A validated metadata array, left in place in the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GgufArray<'a> {
    element: GgufType,
    len: usize,
    payload: &'a [u8],
}

impl<'a> GgufArray<'a> {
    pub const fn element_type(&self) -> GgufType {
        self.element
    }

    pub const fn len(&self) -> usize {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The stored elements: little-endian values of the element type, or for
    /// strings an eight-byte length followed by the bytes of each one.
    pub const fn payload(&self) -> &'a [u8] {
        self.payload
    }

    /// The elements of a string array, in order. Empty for any other element type.
    pub fn strings(&self) -> GgufStrings<'a> {
        let remaining = if self.element == GgufType::String { self.len } else { 0 };
        GgufStrings { cursor: Cursor { bytes: self.payload, pos: 0 }, remaining }
    }
}

/// Iterator over the elements of a string array.
#[derive(Debug, Clone)]
pub struct GgufStrings<'a> {
    cursor: Cursor<'a>,
    remaining: usize,
}

impl<'a> Iterator for GgufStrings<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        if self.remaining == 0 {
            return None;
        }
        let item = self.cursor.string(usize::MAX, GgufError::StringTooLong).ok();
        self.remaining = if item.is_some() { self.remaining - 1 } else { 0 };
        item
    }
}

/// Tensor storage types this reader accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GgufTensorType {
    /// GGML type 0: little-endian IEEE binary32, four bytes per element.
    F32,
    /// GGML type 1: little-endian IEEE binary16, two bytes per element.
    F16,
    /// GGML type 41, `Q1_0`: 18 bytes per 128 elements of dimension 0.
    Q1,
}

impl GgufTensorType {
    fn from_id(id: u32) -> Result<Self, GgufError> {
        match id {
            0 => Ok(Self::F32),
            1 => Ok(Self::F16),
            41 => Ok(Self::Q1),
            _ => Err(GgufError::UnsupportedTensorType(id)),
        }
    }

    /// Exact payload size. Dimension 0 is the row width that blocks divide.
    fn byte_len(self, dims: &[usize]) -> Result<usize, GgufError> {
        let (&width, rest) = dims.split_first().ok_or(GgufError::InvalidRank)?;
        let row = match self {
            Self::F32 => width.checked_mul(4),
            Self::F16 => width.checked_mul(2),
            Self::Q1 if width % Q1_WEIGHTS != 0 => return Err(GgufError::InvalidDimensions),
            Self::Q1 => (width / Q1_WEIGHTS).checked_mul(Q1_BYTES),
        };
        let mut bytes = row.ok_or(GgufError::SizeOverflow)?;
        for &count in rest {
            bytes = bytes.checked_mul(count).ok_or(GgufError::SizeOverflow)?;
        }
        Ok(bytes)
    }
}

/// Checked little-endian reads: nothing is read, and nothing indexed, past the end.
#[derive(Debug, Clone, Copy)]
struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, len: usize) -> Result<&'a [u8], GgufError> {
        let end = self.pos.checked_add(len).ok_or(GgufError::Truncated)?;
        let slice = self.bytes.get(self.pos..end).ok_or(GgufError::Truncated)?;
        self.pos = end;
        Ok(slice)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], GgufError> {
        self.take(N)?.try_into().map_err(|_| GgufError::Truncated)
    }

    fn u32(&mut self) -> Result<u32, GgufError> {
        self.array().map(u32::from_le_bytes)
    }

    fn u64(&mut self) -> Result<u64, GgufError> {
        self.array().map(u64::from_le_bytes)
    }

    /// A stored count or length, refused with `error` above `limit`.
    fn length(&mut self, limit: usize, error: GgufError) -> Result<usize, GgufError> {
        match usize::try_from(self.u64()?) {
            Ok(len) if len <= limit => Ok(len),
            _ => Err(error),
        }
    }

    fn string(&mut self, limit: usize, error: GgufError) -> Result<&'a str, GgufError> {
        let len = self.length(limit, error)?;
        core::str::from_utf8(self.take(len)?).map_err(|_| GgufError::InvalidUtf8)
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

fn read_value<'a>(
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

/// One tensor directory entry, before its payload is located in the file.
struct Entry<'a> {
    name: &'a str,
    kind: GgufTensorType,
    rank: usize,
    dims: [usize; GGUF_MAX_RANK],
    /// Relative to the start of the data section, as stored.
    offset: u64,
    byte_len: usize,
}

fn read_entry<'a>(cursor: &mut Cursor<'a>) -> Result<Entry<'a>, GgufError> {
    let name = cursor.string(GGUF_MAX_NAME_BYTES, GgufError::InvalidTensorName)?;
    if name.is_empty() || name.contains('\0') {
        return Err(GgufError::InvalidTensorName);
    }
    let rank = match usize::try_from(cursor.u32()?) {
        Ok(rank) if (1..=GGUF_MAX_RANK).contains(&rank) => rank,
        _ => return Err(GgufError::InvalidRank),
    };
    let mut dims = [1; GGUF_MAX_RANK];
    // Upstream counts elements as int64 and refuses a shape whose count leaves
    // it. Packed Q1_0 bytes can fit `usize` when the element count does not.
    let mut elements = 1_i64;
    for dim in dims.iter_mut().take(rank) {
        // Upstream stores dimensions as int64: the sign bit is not a size.
        let stored = match i64::try_from(cursor.u64()?) {
            Ok(stored) if stored > 0 => stored,
            _ => return Err(GgufError::InvalidDimensions),
        };
        elements = elements.checked_mul(stored).ok_or(GgufError::SizeOverflow)?;
        *dim = usize::try_from(stored).map_err(|_| GgufError::SizeOverflow)?;
    }
    let kind = GgufTensorType::from_id(cursor.u32()?)?;
    let byte_len = kind.byte_len(dims.get(..rank).ok_or(GgufError::InvalidRank)?)?;
    let offset = cursor.u64()?;
    Ok(Entry { name, kind, rank, dims, offset, byte_len })
}

/// The key or name stored at a directory position that was already validated.
fn label_at(bytes: &[u8], pos: usize) -> &[u8] {
    let mut cursor = Cursor { bytes, pos };
    cursor.length(usize::MAX, GgufError::Truncated).and_then(|len| cursor.take(len)).unwrap_or(&[])
}

fn sort_by_label(bytes: &[u8], index: &mut [usize]) -> bool {
    index.sort_unstable_by(|&a, &b| label_at(bytes, a).cmp(label_at(bytes, b)));
    index.windows(2).all(|pair| label_at(bytes, pair[0]) != label_at(bytes, pair[1]))
}

fn find(bytes: &[u8], index: &[usize], label: &str) -> Option<usize> {
    let slot = index.binary_search_by(|&pos| label_at(bytes, pos).cmp(label.as_bytes())).ok()?;
    index.get(slot).copied()
}

/// A validated GGUF directory. `'a` borrows the file, `'i` the caller's index.
///
/// ```
/// use tacosgpu_core::{Gguf, GgufLimits, GgufValue};
///
/// // Magic, version 3, no tensor, one pair: `general.alignment` = 64 as a u32.
/// let mut file = b"GGUF".to_vec();
/// file.extend_from_slice(&3_u32.to_le_bytes());
/// file.extend_from_slice(&0_u64.to_le_bytes());
/// file.extend_from_slice(&1_u64.to_le_bytes());
/// file.extend_from_slice(&17_u64.to_le_bytes());
/// file.extend_from_slice(b"general.alignment");
/// file.extend_from_slice(&4_u32.to_le_bytes());
/// file.extend_from_slice(&64_u32.to_le_bytes());
///
/// let mut index = [0; 1];
/// let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut index)?;
/// assert_eq!(gguf.metadata("general.alignment"), Some(GgufValue::U32(64)));
/// assert_eq!((gguf.alignment(), gguf.tensor_len()), (64, 0));
/// # Ok::<(), tacosgpu_core::GgufError>(())
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Gguf<'a, 'i> {
    bytes: &'a [u8],
    /// Positions of the metadata pairs, ordered by key.
    keys: &'i [usize],
    /// Positions of the tensor entries, ordered by name.
    names: &'i [usize],
    metadata_start: usize,
    tensors_start: usize,
    alignment: usize,
    data_offset: usize,
    data_end: usize,
    tensor_bytes: usize,
}

impl<'a, 'i> Gguf<'a, 'i> {
    /// Validate a whole file: the directory, then that `bytes` holds every payload.
    ///
    /// `index` needs one entry per metadata pair and per tensor; a shorter one
    /// yields `IndexTooSmall` with the required length, before any walk.
    pub fn parse(
        bytes: &'a [u8],
        limits: &GgufLimits,
        index: &'i mut [usize],
    ) -> Result<Self, GgufError> {
        let gguf = Self::parse_directory(bytes, limits, index)?;
        if gguf.data_end > bytes.len() {
            return Err(GgufError::DataOutOfBounds);
        }
        Ok(gguf)
    }

    /// Validate the directory alone, from a prefix that holds all of it.
    ///
    /// Sizes and offsets are those of the complete file. A payload the prefix
    /// does not contain is reported as `DataOutOfBounds` when it is requested.
    pub fn parse_directory(
        prefix: &'a [u8],
        limits: &GgufLimits,
        index: &'i mut [usize],
    ) -> Result<Self, GgufError> {
        let bytes = prefix;
        let mut cursor = Cursor { bytes, pos: 0 };
        if cursor.take(MAGIC.len())? != MAGIC {
            return Err(GgufError::BadMagic);
        }
        let version = cursor.u32()?;
        if version != GGUF_VERSION {
            return Err(GgufError::UnsupportedVersion(version));
        }
        let tensors = cursor.length(limits.max_tensors, GgufError::TooManyTensors)?;
        let pairs = cursor.length(limits.max_metadata, GgufError::TooManyMetadata)?;
        let required = pairs.checked_add(tensors).ok_or(GgufError::SizeOverflow)?;
        let index = index.get_mut(..required).ok_or(GgufError::IndexTooSmall { required })?;
        let (keys, names) = index.split_at_mut(pairs);

        let metadata_start = cursor.pos;
        let mut alignment = GGUF_DEFAULT_ALIGNMENT;
        for slot in keys.iter_mut() {
            *slot = cursor.pos;
            let key = cursor.string(GGUF_MAX_KEY_BYTES, GgufError::InvalidKey)?;
            if key.is_empty() || key.contains('\0') {
                return Err(GgufError::InvalidKey);
            }
            let value = read_value(&mut cursor, limits)?;
            if key == ALIGNMENT_KEY {
                alignment = match value {
                    GgufValue::U32(stored) if stored.is_power_of_two() => {
                        usize::try_from(stored).map_err(|_| GgufError::SizeOverflow)?
                    }
                    _ => return Err(GgufError::InvalidAlignment),
                };
            }
        }
        if !sort_by_label(bytes, keys) {
            return Err(GgufError::DuplicateKey);
        }

        // Upstream lays tensors out back to back, each padded to the alignment.
        // Requiring exactly that rules out overlaps, gaps and unaligned payloads.
        let tensors_start = cursor.pos;
        let mut next_offset = 0_usize;
        let mut last_end = 0_usize;
        let mut tensor_bytes = 0_usize;
        for slot in names.iter_mut() {
            *slot = cursor.pos;
            let entry = read_entry(&mut cursor)?;
            if u64::try_from(next_offset) != Ok(entry.offset) {
                return Err(GgufError::InvalidOffset);
            }
            last_end = next_offset.checked_add(entry.byte_len).ok_or(GgufError::SizeOverflow)?;
            next_offset = entry
                .byte_len
                .checked_next_multiple_of(alignment)
                .and_then(|padded| next_offset.checked_add(padded))
                .ok_or(GgufError::SizeOverflow)?;
            tensor_bytes =
                tensor_bytes.checked_add(entry.byte_len).ok_or(GgufError::SizeOverflow)?;
        }
        let data_offset = if tensors == 0 {
            cursor.pos
        } else {
            cursor.pos.checked_next_multiple_of(alignment).ok_or(GgufError::SizeOverflow)?
        };
        let data_end = data_offset.checked_add(last_end).ok_or(GgufError::SizeOverflow)?;
        if !sort_by_label(bytes, names) {
            return Err(GgufError::DuplicateTensor);
        }
        Ok(Self {
            bytes,
            keys,
            names,
            metadata_start,
            tensors_start,
            alignment,
            data_offset,
            data_end,
            tensor_bytes,
        })
    }

    pub const fn metadata_len(&self) -> usize {
        self.keys.len()
    }

    pub const fn tensor_len(&self) -> usize {
        self.names.len()
    }

    pub const fn alignment(&self) -> usize {
        self.alignment
    }

    /// Position in the file of the first tensor payload.
    pub const fn data_offset(&self) -> usize {
        self.data_offset
    }

    /// Shortest file that holds every payload; the last tensor's padding is not required.
    pub const fn required_len(&self) -> usize {
        self.data_end
    }

    /// Sum of the exact payload sizes, without padding.
    pub const fn tensor_bytes(&self) -> usize {
        self.tensor_bytes
    }

    /// The value stored under `key`, found by binary search.
    pub fn metadata(&self, key: &str) -> Option<GgufValue<'a>> {
        let pos = find(self.bytes, self.keys, key)?;
        let mut cursor = Cursor { bytes: self.bytes, pos };
        cursor.string(usize::MAX, GgufError::InvalidKey).ok()?;
        read_value(&mut cursor, &UNBOUNDED).ok()
    }

    /// The tensor called `name`, found by binary search.
    pub fn tensor(&self, name: &str) -> Option<GgufTensor<'a>> {
        let pos = find(self.bytes, self.names, name)?;
        let entry = read_entry(&mut Cursor { bytes: self.bytes, pos }).ok()?;
        GgufTensor::locate(self.bytes, entry, self.data_offset)
    }

    /// Metadata pairs in file order.
    pub fn metadata_iter(&self) -> GgufMetadata<'a> {
        GgufMetadata {
            cursor: Cursor { bytes: self.bytes, pos: self.metadata_start },
            remaining: self.keys.len(),
        }
    }

    /// Tensors in file order, which is also the order of their payloads.
    pub fn tensors(&self) -> GgufTensors<'a> {
        GgufTensors {
            cursor: Cursor { bytes: self.bytes, pos: self.tensors_start },
            remaining: self.names.len(),
            data_offset: self.data_offset,
        }
    }
}

/// Iterator over metadata pairs in file order.
#[derive(Debug, Clone)]
pub struct GgufMetadata<'a> {
    cursor: Cursor<'a>,
    remaining: usize,
}

impl<'a> Iterator for GgufMetadata<'a> {
    type Item = (&'a str, GgufValue<'a>);

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let item = self
            .cursor
            .string(usize::MAX, GgufError::InvalidKey)
            .and_then(|key| Ok((key, read_value(&mut self.cursor, &UNBOUNDED)?)))
            .ok();
        self.remaining = if item.is_some() { self.remaining - 1 } else { 0 };
        item
    }
}

/// Iterator over tensors in file order.
#[derive(Debug, Clone)]
pub struct GgufTensors<'a> {
    cursor: Cursor<'a>,
    remaining: usize,
    data_offset: usize,
}

impl<'a> Iterator for GgufTensors<'a> {
    type Item = GgufTensor<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }
        let item = read_entry(&mut self.cursor)
            .ok()
            .and_then(|entry| GgufTensor::locate(self.cursor.bytes, entry, self.data_offset));
        self.remaining = if item.is_some() { self.remaining - 1 } else { 0 };
        item
    }
}

/// One validated tensor: its description and where its payload lies in the file.
#[derive(Debug, Clone, Copy)]
pub struct GgufTensor<'a> {
    file: &'a [u8],
    name: &'a str,
    kind: GgufTensorType,
    rank: usize,
    dims: [usize; GGUF_MAX_RANK],
    file_offset: usize,
    byte_len: usize,
}

impl<'a> GgufTensor<'a> {
    fn locate(file: &'a [u8], entry: Entry<'a>, data_offset: usize) -> Option<Self> {
        Some(Self {
            file,
            name: entry.name,
            kind: entry.kind,
            rank: entry.rank,
            dims: entry.dims,
            file_offset: data_offset.checked_add(usize::try_from(entry.offset).ok()?)?,
            byte_len: entry.byte_len,
        })
    }

    pub const fn name(&self) -> &'a str {
        self.name
    }

    pub const fn kind(&self) -> GgufTensorType {
        self.kind
    }

    /// Dimensions in GGUF order: dimension 0 varies fastest in the payload.
    pub fn dims(&self) -> &[usize] {
        self.dims.get(..self.rank).unwrap_or(&[])
    }

    /// Position of the payload from the start of the file.
    pub const fn file_offset(&self) -> usize {
        self.file_offset
    }

    pub const fn byte_len(&self) -> usize {
        self.byte_len
    }

    /// The exact payload bytes, borrowed from the file, if the tensor is stored as `kind`.
    pub fn payload(&self, kind: GgufTensorType) -> Result<&'a [u8], GgufError> {
        if kind != self.kind {
            return Err(GgufError::TypeMismatch);
        }
        let end = self.file_offset.checked_add(self.byte_len).ok_or(GgufError::SizeOverflow)?;
        self.file.get(self.file_offset..end).ok_or(GgufError::DataOutOfBounds)
    }

    /// View a rank 1 or 2 Q1_0 tensor as a matrix: dimension 0 gives the
    /// columns, dimension 1 the rows (one row when absent).
    pub fn q1_matrix(&self) -> Result<Q1Matrix<'a>, GgufError> {
        let bytes = self.payload(GgufTensorType::Q1)?;
        let (rows, cols) = match *self.dims() {
            [cols] => (1, cols),
            [cols, rows] => (rows, cols),
            _ => return Err(GgufError::InvalidRank),
        };
        Q1Matrix::new(rows, cols, bytes).map_err(GgufError::Payload)
    }
}
