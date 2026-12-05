// Mass air flow sensor (MAF) air flow rate

use crate::{
    consts::mode01::{names::PID_10_NAME, pids::PID_10, units::GRAM_PER_SECOND},
    pids::mode01::{Pid, PidError},
};

pub struct MafSensor;
impl Pid for MafSensor {
    const PID: u8 = PID_10;
    const DATA_LEN: Option<usize> = Some(2);
    const NAME: &'static str = PID_10_NAME;
    const UNIT: Option<&'static str> = GRAM_PER_SECOND;

    type Value = f32;
    fn decode(data: &[u8]) -> Result<f32, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        let b = data.get(1).copied().ok_or(PidError::TooShort)?;
        Ok(0.01 * (256.00 * f32::from(a) + f32::from(b)))
    }
}
