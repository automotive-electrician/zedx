use crate::consts::mode01::MODE_01;

pub mod pids_01to20;
pub mod pids_21to40;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PidError {
    IsEmpty,
    TooShort,
    NotSingleFrame,
    BadLength,
    WrongMode,
    WrongPid,
    NegativeResponse(u8),
}

pub fn bytes<const N: usize>(data: &[u8]) -> Result<[u8; N], PidError> {
    <[u8; N]>::try_from(data).map_err(|_| {
        if data.len() < N {
            PidError::TooShort
        } else {
            PidError::BadLength
        }
    })
}

pub trait Pid {
    const MODE: u8 = MODE_01;
    const PID: u8;
    const NAME: &'static str;
    const UNIT: Option<&'static str>;

    type Value: Into<PidValue>;

    fn validate_response(payload: &[u8]) -> Result<&[u8], PidError> {
        if payload.first() == Some(&0x7F) {
            if payload.len() < 3 {
                return Err(PidError::TooShort);
            }
            if payload.len() > 3 {
                return Err(PidError::BadLength);
            }
            if payload[1] != Self::MODE {
                return Err(PidError::WrongMode);
            }
            return Err(PidError::NegativeResponse(payload[2]));
        }

        if payload.len() < 2 {
            return Err(PidError::TooShort);
        }

        if payload[0] != Self::MODE + 0x40 {
            return Err(PidError::WrongMode);
        }

        if payload[1] != Self::PID {
            return Err(PidError::WrongPid);
        }

        Ok(&payload[2..])
    }

    fn decode(data: &[u8]) -> Result<Self::Value, PidError>;

    fn process(payload: &[u8]) -> Result<PidValue, PidError> {
        let data = Self::validate_response(payload)?;
        Ok(Self::decode(data)?.into())
    }
}
