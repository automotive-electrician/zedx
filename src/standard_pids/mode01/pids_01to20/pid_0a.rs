use crate::{
    consts::mode01::{names::PID_0A_NAME, pids::PID_0A, units::KILOPASCAL},
    standard_pids::mode01::{Pid, PidError, bytes},
};

pub struct FuelPressure;

impl Pid for FuelPressure {
    const PID: u8 = PID_0A;
    const NAME: &'static str = PID_0A_NAME;
    const UNIT: Option<&'static str> = KILOPASCAL;

    type Value = u16;

    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Ok(u16::from(bytes::<1>(data)?[0]) * 3)
    }
}
