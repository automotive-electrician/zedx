// Long term fuel trim (LTFT)—Bank 2

use crate::{
    consts::mode01::{names::PID_09_NAME, pids::PID_09, units::PERCENTAGE},
    pids::mode01::{Pid, PidError},
};

pub struct LongTermFuelTrimBank2;
impl Pid for LongTermFuelTrimBank2 {
    const PID: u8 = PID_09;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_09_NAME;
    const UNIT: Option<&'static str> = PERCENTAGE;

    type Value = f32;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok((f32::from(a) * 0.78125) - 100.00)
    }
}
