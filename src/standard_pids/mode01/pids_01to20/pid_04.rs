// Calculated engine load

use crate::{
    consts::mode01::{names::PID_04_NAME, pids::PID_04, units::PERCENTAGE},
    standard_pids::mode01::{Pid, PidError, bytes},
};

pub struct CalculatedEngineLoad;
impl Pid for CalculatedEngineLoad {
    const PID: u8 = PID_04;
    const NAME: &'static str = PID_04_NAME;
    const UNIT: Option<&'static str> = PERCENTAGE;

    type Value = f32;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Ok(f32::from(bytes::<1>(data)?[0]) * 0.39)
    }
}
