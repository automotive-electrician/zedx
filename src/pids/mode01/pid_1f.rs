// Run time since engine start

use crate::{
    consts::mode01::{names::PID_1F_NAME, pids::PID_1F, units::SECOND},
    pids::mode01::{Pid, PidError},
};

pub struct RunTimeSinceEngineStart;
impl Pid for RunTimeSinceEngineStart {
    const PID: u8 = PID_1F;
    const DATA_LEN: Option<usize> = Some(2);
    const NAME: &'static str = PID_1F_NAME;
    const UNIT: Option<&'static str> = SECOND;

    type Value = u16;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        let b = data.get(1).copied().ok_or(PidError::TooShort)?;
        Ok(u16::from(a) * 256 + u16::from(b))
    }
}
