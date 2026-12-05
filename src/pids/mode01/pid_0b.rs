// Intake manifold absolute pressure

use crate::{
    consts::mode01::{names::PID_0B_NAME, pids::PID_0B, units::KILOPASCAL},
    pids::mode01::{Pid, PidError},
};

pub struct IntakeManifoldAbsolutePressure;
impl Pid for IntakeManifoldAbsolutePressure {
    const PID: u8 = PID_0B;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_0B_NAME;
    const UNIT: Option<&'static str> = KILOPASCAL;

    type Value = u8;
    fn decode(data: &[u8]) -> Result<u8, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(a)
    }
}
