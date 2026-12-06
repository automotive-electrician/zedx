#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PidValue {
    U8(u8),
    I8(i8),
    U16(u16),
    F32(f32),
    I16(i16),
    U32(u32),
}

impl From<u8> for PidValue {
    fn from(v: u8) -> Self {
        Self::U8(v)
    }
}

impl From<i8> for PidValue {
    fn from(v: i8) -> Self {
        Self::I8(v)
    }
}

impl From<u16> for PidValue {
    fn from(v: u16) -> Self {
        Self::U16(v)
    }
}

impl From<f32> for PidValue {
    fn from(v: f32) -> Self {
        Self::F32(v)
    }
}

impl From<i16> for PidValue {
    fn from(v: i16) -> Self {
        Self::I16(v)
    }
}

impl From<u32> for PidValue {
    fn from(v: u32) -> Self {
        Self::U32(v)
    }
}
