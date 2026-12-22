use crate::{
    consts::mode01::{names::PID_0B_NAME, pids::PID_0B, units::KILOPASCAL},
    standard_pids::mode01::{Pid, PidError, bytes},
};

pub struct IntakeManifoldPressure;

impl Pid for IntakeManifoldPressure {
    const PID: u8 = PID_0B;
    const NAME: &'static str = PID_0B_NAME;
    const UNIT: Option<&'static str> = KILOPASCAL;

    type Value = u8;

    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Ok(bytes::<1>(data)?[0])
    }
}
