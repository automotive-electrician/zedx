use crate::{
    consts::mode01::{names::PID_0C_NAME, pids::PID_0C, units::RPM},
    standard_pids::mode01::{Pid, PidError, bytes},
};

pub struct EngineSpeed;

impl Pid for EngineSpeed {
    const PID: u8 = PID_0C;
    const NAME: &'static str = PID_0C_NAME;
    const UNIT: Option<&'static str> = RPM;

    type Value = f32;

    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Ok(f32::from(u16::from_be_bytes(bytes::<2>(data)?)) * 0.25)
    }
}
