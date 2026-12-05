// Oxygen sensors present (in 2 banks)

use crate::{
    consts::mode01::{names::PID_13_NAME, pids::PID_13},
    pids::mode01::{Pid, PidError},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OxygenSensorsPresentIn2BanksValue {
    pub bank1_sensor1: bool,
    pub bank1_sensor2: bool,
    pub bank1_sensor3: bool,
    pub bank1_sensor4: bool,
    pub bank2_sensor1: bool,
    pub bank2_sensor2: bool,
    pub bank2_sensor3: bool,
    pub bank2_sensor4: bool,
}

pub struct OxygenSensorsPresentIn2Banks;
impl Pid for OxygenSensorsPresentIn2Banks {
    const PID: u8 = PID_13;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_13_NAME;
    const UNIT: Option<&'static str> = None;

    type Value = OxygenSensorsPresentIn2BanksValue;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(OxygenSensorsPresentIn2BanksValue {
            bank1_sensor1: a & 0x01 != 0,
            bank1_sensor2: a & 0x02 != 0,
            bank1_sensor3: a & 0x04 != 0,
            bank1_sensor4: a & 0x08 != 0,
            bank2_sensor1: a & 0x10 != 0,
            bank2_sensor2: a & 0x20 != 0,
            bank2_sensor3: a & 0x40 != 0,
            bank2_sensor4: a & 0x80 != 0,
        })
    }
}
