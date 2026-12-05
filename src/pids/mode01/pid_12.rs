// Commanded secondary air status

use crate::{
    consts::mode01::{names::PID_12_NAME, pids::PID_12},
    pids::mode01::{Pid, PidError, PidValue},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandedSecondaryAirStatusValue {
    pub upstream: bool,
    pub downstream_of_catalytic_converter: bool,
    pub from_the_outside_atmosphere_or_off: bool,
    pub pump_commanded_on_for_diagnostics: bool,
    pub unknown: u8,
}

pub struct CommandedSecondaryAirStatus;
impl Pid for CommandedSecondaryAirStatus {
    const PID: u8 = PID_12;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_12_NAME;
    const UNIT: Option<&'static str> = None;

    type Value = CommandedSecondaryAirStatusValue;
    fn decode(data: &[u8]) -> Result<CommandedSecondaryAirStatusValue, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(CommandedSecondaryAirStatusValue {
            upstream: a & 0x01 != 0,
            downstream_of_catalytic_converter: a & 0x02 != 0,
            from_the_outside_atmosphere_or_off: a & 0x04 != 0,
            pump_commanded_on_for_diagnostics: a & 0x08 != 0,
            unknown: a >> 4,
        })
    }
}
