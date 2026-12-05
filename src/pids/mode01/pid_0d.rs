// Vehicle speed

use crate::{
    consts::mode01::{names::PID_0D_NAME, pids::PID_0D, units::KILIMETRES_PER_HOUR},
    pids::mode01::{Pid, PidError},
};

pub struct VehicleSpeed;
impl Pid for VehicleSpeed {
    const PID: u8 = PID_0D;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_0D_NAME;
    const UNIT: Option<&'static str> = KILIMETRES_PER_HOUR;

    type Value = u8;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(a)
    }
}
