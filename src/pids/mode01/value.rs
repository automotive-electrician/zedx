use super::{
    pid_01::MonitorStatusValue,
    pid_03::FuelSystemStatusValue,
    pid_12::CommandedSecondaryAirStatusValue,
    pid_13::OxygenSensorsPresentIn2BanksValue,
    pid_14_15_16_17_18_19_1a_1b::OxygenSensorsValue,
    pid_1c::ObdStandard,
    pid_1d::OxygenSensorsPresentIn4BanksValue,
    pid_1e::AuxiliaryInputStatusValue,
};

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
