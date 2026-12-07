//! Semantic types, sizes, alignment and struct layout records.
//!
//! `char` is an alias of `u8` (LANGUAGE.md §5): the two are interchangeable under
//! [`Type::equivalent`] and have identical size/alignment, while diagnostics keep the spelling the
//! user wrote.

use std::fmt;

/// A resolved V-lang type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    /// Signed 8-bit integer.
    I8,
    /// Unsigned 8-bit integer.
    U8,
    /// `char` — alias of `u8`.
    Char,
    /// Signed 16-bit integer.
    I16,
    /// Unsigned 16-bit integer.
    U16,
    /// Signed 32-bit integer (default integer type).
    I32,
    /// Unsigned 32-bit integer.
    U32,
    /// `bool` — one byte, `0` or `1`.
    Bool,
    /// Return type only.
    Void,
    /// Raw pointer (4 bytes, alignment 4).
    Ptr(Box<Type>),
    /// Fixed array `[T; N]` (unchecked).
    Array(Box<Type>, u32),
    /// A struct by name; size/alignment come from [`StructLayout`].
    Struct(String),
}

impl Type {
    /// Size in bytes, or `None` for `void` and for structs (which need the layout table).
    pub fn size(&self) -> Option<u32> {
        match self {
            Type::I8 | Type::U8 | Type::Char | Type::Bool => Some(1),
            Type::I16 | Type::U16 => Some(2),
            Type::I32 | Type::U32 | Type::Ptr(_) => Some(4),
            Type::Array(elem, len) => elem.size().and_then(|size| size.checked_mul(*len)),
            Type::Void | Type::Struct(_) => None,
        }
    }

    /// Alignment in bytes, or `None` for `void` and structs.
    pub fn align(&self) -> Option<u32> {
        match self {
            Type::I8 | Type::U8 | Type::Char | Type::Bool => Some(1),
            Type::I16 | Type::U16 => Some(2),
            Type::I32 | Type::U32 | Type::Ptr(_) => Some(4),
            Type::Array(elem, _) => elem.align(),
            Type::Void | Type::Struct(_) => None,
        }
    }

    /// Whether this is an integer type (all widths, signed or unsigned, plus `char`).
    pub fn is_integer(&self) -> bool {
        matches!(
            self,
            Type::I8 | Type::U8 | Type::Char | Type::I16 | Type::U16 | Type::I32 | Type::U32
        )
    }

    /// Whether this is a signed integer (`i8`, `i16`, `i32`).
    pub fn is_signed(&self) -> bool {
        matches!(self, Type::I8 | Type::I16 | Type::I32)
    }

    /// Whether this is `*T`.
    pub fn is_pointer(&self) -> bool {
        matches!(self, Type::Ptr(_))
    }

    /// Whether this is an aggregate (struct or array).
    pub fn is_aggregate(&self) -> bool {
        matches!(self, Type::Struct(_) | Type::Array(_, _))
    }

    /// Whether this is `void`.
    pub fn is_void(&self) -> bool {
        matches!(self, Type::Void)
    }

    /// Type equality with the `char`/`u8` alias applied.
    pub fn equivalent(&self, other: &Type) -> bool {
        match (self, other) {
            (Type::Char, Type::U8) | (Type::U8, Type::Char) => true,
            (Type::Ptr(a), Type::Ptr(b)) => a.equivalent(b),
            (Type::Array(a, n), Type::Array(b, m)) => n == m && a.equivalent(b),
            _ => self == other,
        }
    }

    /// Number of bits in an integer type (for wrapping arithmetic).
    pub fn bits(&self) -> Option<u32> {
        match self {
            Type::I8 | Type::U8 | Type::Char | Type::Bool => Some(8),
            Type::I16 | Type::U16 => Some(16),
            Type::I32 | Type::U32 | Type::Ptr(_) => Some(32),
            Type::Array(_, _) | Type::Void | Type::Struct(_) => None,
        }
    }

    /// Rendering used by dumps and diagnostics.
    pub fn render(&self) -> String {
        match self {
            Type::I8 => "i8".to_string(),
            Type::U8 => "u8".to_string(),
            Type::Char => "char".to_string(),
            Type::I16 => "i16".to_string(),
            Type::U16 => "u16".to_string(),
            Type::I32 => "i32".to_string(),
            Type::U32 => "u32".to_string(),
            Type::Bool => "bool".to_string(),
            Type::Void => "void".to_string(),
            Type::Ptr(inner) => format!("*{}", inner.render()),
            Type::Array(elem, len) => format!("[{}; {}]", elem.render(), len),
            Type::Struct(name) => name.clone(),
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.render())
    }
}

/// One laid-out struct field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldLayout {
    /// Field name.
    pub name: String,
    /// Field type.
    pub ty: Type,
    /// Byte offset from the start of the struct.
    pub offset: u32,
}

/// Computed layout of one struct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructLayout {
    /// Struct name.
    pub name: String,
    /// Total size in bytes (rounded to the struct alignment).
    pub size: u32,
    /// Struct alignment (max field alignment, ≤ 4).
    pub align: u32,
    /// Fields in declaration order with their offsets.
    pub fields: Vec<FieldLayout>,
}

impl StructLayout {
    /// Looks up a field by name.
    pub fn field(&self, name: &str) -> Option<&FieldLayout> {
        self.fields.iter().find(|field| field.name == name)
    }

    /// Byte offset of a field, if it exists.
    pub fn offset_of(&self, name: &str) -> Option<u32> {
        self.field(name).map(|field| field.offset)
    }
}
