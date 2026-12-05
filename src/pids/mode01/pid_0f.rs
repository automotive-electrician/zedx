// Intake air temperature

use crate::{
    consts::mode01::{names::PID_0F_NAME, pids::PID_0F, units::CELSIUS},
    pids::mode01::{Pid, PidError},
};

pub struct IntakeAirTemperature;
impl Pid for IntakeAirTemperature {
    const PID: u8 = PID_0F;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_0F_NAME;
    const UNIT: Option<&'static str> = CELSIUS;

    type Value = i16;
    fn decode(data: &[u8]) -> Result<i16, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(i16::from(a) - 40)
    }
}
