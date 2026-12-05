// Throttle position

use crate::{
    consts::mode01::{names::PID_11_NAME, pids::PID_11, units::PERCENTAGE},
    pids::mode01::{Pid, PidError},
};

pub struct ThrottlePosition;
impl Pid for ThrottlePosition {
    const PID: u8 = PID_11;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_11_NAME;
    const UNIT: Option<&'static str> = PERCENTAGE;

    type Value = f32;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(0.39215686274 * f32::from(a))
    }
}
