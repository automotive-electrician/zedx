use crate::consts::mode01::MODE_01;

pub mod pid_01;
pub mod pid_03;
pub mod pid_04;
pub mod pid_05;
pub mod pid_06;
pub mod pid_07;
pub mod pid_08;
pub mod pid_09;
pub mod pid_0a;
pub mod pid_0b;
pub mod pid_0c;
pub mod pid_0d;
pub mod pid_0e;
pub mod pid_0f;
pub mod pid_10;
pub mod pid_11;
pub mod pid_12;
pub mod pid_13;
pub mod pid_14_15_16_17_18_19_1a_1b;
pub mod pid_1c;
pub mod pid_1d;
pub mod pid_1e;
pub mod pid_1f;
mod value;

pub use value::PidValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PidError {
    TooShort,
    NotSingleFrame,
    BadLength,
    WrongMode,
    WrongPid,
    NegativeResponse(u8),
}

pub trait Pid {
    const MODE: u8 = MODE_01;
    const PID: u8;
    const DATA_LEN: Option<usize> = None;
    const NAME: &'static str;
    const UNIT: Option<&'static str>;

    type Value: Into<PidValue>;

    fn validate_data_len(data: &[u8]) -> Result<(), PidError> {
        let Some(expected_len) = Self::DATA_LEN else {
            return Ok(());
        };

        if data.len() < expected_len {
            return Err(PidError::TooShort);
        }
        if data.len() > expected_len {
            return Err(PidError::BadLength);
        }
        Ok(())
    }

    fn strip_pci<'a>(raw_frame: &'a [u8]) -> Result<&'a [u8], PidError> {
        if raw_frame.is_empty() {
            return Err(PidError::TooShort);
        }

        let pci = raw_frame[0];
        let frame_type = pci >> 4;
        let len = (pci & 0x0F) as usize;

        if frame_type != 0 {
            return Err(PidError::NotSingleFrame);
        }

        if raw_frame.len() < 1 + len {
            return Err(PidError::BadLength);
        }

        Ok(&raw_frame[1..1 + len])
    }

    fn validate_response<'a>(payload: &'a [u8]) -> Result<&'a [u8], PidError> {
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

    fn process(raw_frame: &[u8]) -> Result<PidValue, PidError> {
        let payload = Self::strip_pci(raw_frame)?;
        let data = Self::validate_response(payload)?;
        Self::validate_data_len(data)?;
        let value = Self::decode(data)?;
        Ok(value.into())
    }
}
