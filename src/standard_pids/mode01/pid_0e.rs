// Timing advance

use crate::{
    consts::mode01::{names::PID_0E_NAME, pids::PID_0E, units::DEGREE},
    standard_pids::mode01::{Pid, PidError, bytes},
};

pub struct TimingAdvance;
impl Pid for TimingAdvance {
    const PID: u8 = PID_0E;
    const NAME: &'static str = PID_0E_NAME;
    const UNIT: Option<&'static str> = DEGREE;

    type Value = f32;
    fn decode(data: &[u8]) -> Result<f32, PidError> {
        let [a] = bytes::<1>(data)?;
        Ok(f32::from(a) * 0.50 - 64.00)
    }
}
