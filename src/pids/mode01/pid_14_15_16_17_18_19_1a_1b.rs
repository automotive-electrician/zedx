use crate::{
    consts::mode01::{
        names::{
            PID_1A_NAME, PID_1B_NAME, PID_14_NAME, PID_15_NAME, PID_16_NAME, PID_17_NAME,
            PID_18_NAME, PID_19_NAME,
        },
        pids::{PID_1A, PID_1B, PID_14, PID_15, PID_16, PID_17, PID_18, PID_19},
    },
    pids::mode01::{Pid, PidError},
};

const fn o2_name(pid: u8) -> &'static str {
    match pid {
        PID_14 => PID_14_NAME,
        PID_15 => PID_15_NAME,
        PID_16 => PID_16_NAME,
        PID_17 => PID_17_NAME,
        PID_18 => PID_18_NAME,
        PID_19 => PID_19_NAME,
        PID_1A => PID_1A_NAME,
        PID_1B => PID_1B_NAME,
        _ => "Oxygen sensor",
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OxygenSensorsValue {
    pub voltage: f32,
    pub short_term_fuel_trim: Option<f32>,
}

pub struct OxygenSensor<const P: u8>;
impl<const P: u8> Pid for OxygenSensor<P> {
    const PID: u8 = P;
    const DATA_LEN: Option<usize> = Some(2);
    const NAME: &'static str = o2_name(P);
    const UNIT: Option<&'static str> = None;

    type Value = OxygenSensorsValue;
    fn decode(data: &[u8]) -> Result<OxygenSensorsValue, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        let b = data.get(1).copied().ok_or(PidError::TooShort)?;

        let voltage = 0.005 * f32::from(a);
        let short_term_fuel_trim = (b != 0xFF).then(|| 0.78125 * f32::from(b) - 100.0);

        Ok(OxygenSensorsValue {
            voltage,
            short_term_fuel_trim,
        })
    }
}

pub type OxygenSensor1 = OxygenSensor<PID_14>;
pub type OxygenSensor2 = OxygenSensor<PID_15>;
pub type OxygenSensor3 = OxygenSensor<PID_16>;
pub type OxygenSensor4 = OxygenSensor<PID_17>;
pub type OxygenSensor5 = OxygenSensor<PID_18>;
pub type OxygenSensor6 = OxygenSensor<PID_19>;
pub type OxygenSensor7 = OxygenSensor<PID_1A>;
pub type OxygenSensor8 = OxygenSensor<PID_1B>;
