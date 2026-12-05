use crate::{
    consts::mode01::MODE_01,
    pids::mode01::{
        pid_01::MonitorStatusValue, pid_1c::ObdStandard, pid_1d::OxygenSensorsPresentIn4BanksValue,
        pid_1e::AuxiliaryInputStatusValue, pid_03::FuelSystemStatusValue,
        pid_12::CommandedSecondaryAirStatusValue, pid_13::OxygenSensorsPresentIn2BanksValue,
        pid_14_15_16_17_18_19_1a_1b::OxygenSensorsValue,
    },
};

pub mod pid_01;
pub mod pid_03;
pub mod pid_04;
pub mod pid_05;
pub mod pid_06;
pub mod pid_07;
pub mod pid_08;
pub mod pid_09;
pub mod pid_0a;
pub mod pid_0b;
pub mod pid_0c;
pub mod pid_0d;
pub mod pid_0e;
pub mod pid_0f;
pub mod pid_10;
pub mod pid_11;
pub mod pid_12;
pub mod pid_13;
pub mod pid_14_15_16_17_18_19_1a_1b;
pub mod pid_1c;
pub mod pid_1d;
pub mod pid_1e;
pub mod pid_1f;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PidValue {
    U8(u8),
    I8(i8),
    U16(u16),
    F32(f32),
    I16(i16),
    U32(u32),
    MonitorStatus(MonitorStatusValue),
    FuelSystemStatus(FuelSystemStatusValue),
    CommandedSecondaryAirStatus(CommandedSecondaryAirStatusValue),
    OxygenSensorsPresentIn2Banks(OxygenSensorsPresentIn2BanksValue),
    OxygenSensors(OxygenSensorsValue),
    ObdStandard(ObdStandard),
    OxygenSensorsPresentIn4Banks(OxygenSensorsPresentIn4BanksValue),
    AuxiliaryInputStatus(AuxiliaryInputStatusValue),
}

impl From<u8> for PidValue {
    fn from(v: u8) -> Self {
        Self::U8(v)
    }
}

impl From<i8> for PidValue {
    fn from(v: i8) -> Self {
        Self::I8(v)
    }
}

impl From<u16> for PidValue {
    fn from(v: u16) -> Self {
        Self::U16(v)
    }
}

impl From<f32> for PidValue {
    fn from(v: f32) -> Self {
        Self::F32(v)
    }
}

impl From<i16> for PidValue {
    fn from(v: i16) -> Self {
        Self::I16(v)
    }
}

impl From<u32> for PidValue {
    fn from(v: u32) -> Self {
        Self::U32(v)
    }
}

impl From<MonitorStatusValue> for PidValue {
    fn from(v: MonitorStatusValue) -> Self {
        Self::MonitorStatus(v)
    }
}

impl From<FuelSystemStatusValue> for PidValue {
    fn from(v: FuelSystemStatusValue) -> Self {
        Self::FuelSystemStatus(v)
    }
}

impl From<CommandedSecondaryAirStatusValue> for PidValue {
    fn from(v: CommandedSecondaryAirStatusValue) -> Self {
        Self::CommandedSecondaryAirStatus(v)
    }
}

impl From<OxygenSensorsPresentIn2BanksValue> for PidValue {
    fn from(v: OxygenSensorsPresentIn2BanksValue) -> Self {
        Self::OxygenSensorsPresentIn2Banks(v)
    }
}

impl From<OxygenSensorsValue> for PidValue {
    fn from(v: OxygenSensorsValue) -> Self {
        Self::OxygenSensors(v)
    }
}

impl From<ObdStandard> for PidValue {
    fn from(v: ObdStandard) -> Self {
        PidValue::ObdStandard(v)
    }
}

impl From<OxygenSensorsPresentIn4BanksValue> for PidValue {
    fn from(v: OxygenSensorsPresentIn4BanksValue) -> Self {
        Self::OxygenSensorsPresentIn4Banks(v)
    }
}

impl From<AuxiliaryInputStatusValue> for PidValue {
    fn from(v: AuxiliaryInputStatusValue) -> Self {
        Self::AuxiliaryInputStatus(v)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PidError {
    TooShort,
    NotSingleFrame,
    BadLength,
    WrongMode,
    WrongPid,
    NegativeResponse(u8),
}

pub trait Pid {
    const MODE: u8 = MODE_01;
    const PID: u8;
    const DATA_LEN: Option<usize> = None;
    const NAME: &'static str;
    const UNIT: Option<&'static str>;

    type Value: Into<PidValue>;

    fn validate_data_len(data: &[u8]) -> Result<(), PidError> {
        let Some(expected_len) = Self::DATA_LEN else {
            return Ok(());
        };

        if data.len() < expected_len {
            return Err(PidError::TooShort);
        }
        if data.len() > expected_len {
            return Err(PidError::BadLength);
        }
        Ok(())
    }

    fn strip_pci<'a>(raw_frame: &'a [u8]) -> Result<&'a [u8], PidError> {
        if raw_frame.is_empty() {
            return Err(PidError::TooShort);
        }

        let pci = raw_frame[0];
        let frame_type = pci >> 4;
        let len = (pci & 0x0F) as usize;

        if frame_type != 0 {
            return Err(PidError::NotSingleFrame);
        }

        if raw_frame.len() < 1 + len {
            return Err(PidError::BadLength);
        }

        Ok(&raw_frame[1..1 + len])
    }

    fn validate_response<'a>(payload: &'a [u8]) -> Result<&'a [u8], PidError> {
        if payload.first() == Some(&0x7F) {
            if payload.len() < 3 {
                return Err(PidError::TooShort);
            }
            if payload.len() > 3 {
                return Err(PidError::BadLength);
            }
            if payload[1] != Self::MODE {
                return Err(PidError::WrongMode);
            }
            return Err(PidError::NegativeResponse(payload[2]));
        }

        if payload.len() < 2 {
            return Err(PidError::TooShort);
        }

        if payload[0] != Self::MODE + 0x40 {
            return Err(PidError::WrongMode);
        }

        if payload[1] != Self::PID {
            return Err(PidError::WrongPid);
        }

        Ok(&payload[2..])
    }

    fn decode(data: &[u8]) -> Result<Self::Value, PidError>;

    fn process(raw_frame: &[u8]) -> Result<PidValue, PidError> {
        let payload = Self::strip_pci(raw_frame)?;
        let data = Self::validate_response(payload)?;
        Self::validate_data_len(data)?;
        let value = Self::decode(data)?;
        Ok(value.into())
    }
}
