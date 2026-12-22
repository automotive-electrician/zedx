use crate::{
    consts::mode01::{names::PID_05_NAME, pids::PID_05, units::CELSIUS},
    standard_pids::mode01::{Pid, PidError, bytes},
};

pub struct EngineCoolantTemperature;

impl Pid for EngineCoolantTemperature {
    const PID: u8 = PID_05;
    const NAME: &'static str = PID_05_NAME;
    const UNIT: Option<&'static str> = CELSIUS;

    type Value = i16;

    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Ok(i16::from(bytes::<1>(data)?[0]) - 40)
    }
}
