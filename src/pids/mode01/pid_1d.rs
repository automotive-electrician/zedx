// Oxygen sensors present (in 4 banks)

use crate::{
    consts::mode01::{names::PID_1D_NAME, pids::PID_1D},
    pids::mode01::{Pid, PidError},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OxygenSensorsPresentIn4BanksValue {
    pub bank1_sensor1: bool,
    pub bank1_sensor2: bool,
    pub bank2_sensor1: bool,
    pub bank2_sensor2: bool,
    pub bank3_sensor1: bool,
    pub bank3_sensor2: bool,
    pub bank4_sensor1: bool,
    pub bank4_sensor2: bool,
}

pub struct OxygenSensorsPresentIn4Banks;
impl Pid for OxygenSensorsPresentIn4Banks {
    const PID: u8 = PID_1D;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_1D_NAME;
    const UNIT: Option<&'static str> = None;

    type Value = OxygenSensorsPresentIn4BanksValue;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(OxygenSensorsPresentIn4BanksValue {
            bank1_sensor1: a & 0x01 != 0,
            bank1_sensor2: a & 0x02 != 0,
            bank2_sensor1: a & 0x04 != 0,
            bank2_sensor2: a & 0x08 != 0,
            bank3_sensor1: a & 0x10 != 0,
            bank3_sensor2: a & 0x20 != 0,
            bank4_sensor1: a & 0x40 != 0,
            bank4_sensor2: a & 0x80 != 0,
        })
    }
}
