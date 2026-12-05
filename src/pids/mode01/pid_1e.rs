// Auxiliary input status

use crate::{
    consts::mode01::{names::PID_1E_NAME, pids::PID_1E},
    pids::mode01::{Pid, PidError},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AuxiliaryInputStatusValue {
    pub power_take_off: bool,
}

pub struct AuxiliaryInputStatus;
impl Pid for AuxiliaryInputStatus {
    const PID: u8 = PID_1E;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_1E_NAME;
    const UNIT: Option<&'static str> = None;

    type Value = AuxiliaryInputStatusValue;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(AuxiliaryInputStatusValue {
            power_take_off: a & 0x01 != 0,
        })
    }
}
