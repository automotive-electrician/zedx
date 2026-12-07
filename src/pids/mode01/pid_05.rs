// Engine coolant temperature

use crate::{
    consts::mode01::{names::PID_05_NAME, pids::PID_05, units::CELSIUS},
    pids::mode01::{Pid, PidError, bytes},
};

pub struct EngineCoolantTemperature;

impl Pid for EngineCoolantTemperature {
    const PID: u8 = PID_05;
    const NAME: &'static str = PID_05_NAME;
    const UNIT: Option<&'static str> = CELSIUS;

    type Value = i16;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        let [a] = bytes::<1>(data)?;
        Ok(i16::from(a) - 40)
    }
}

#[cfg(test)]
mod tests {
    use super::EngineCoolantTemperature;
    use crate::pids::mode01::{Pid, PidError, PidValue};

    #[test]
    fn normal_data() {
        // 0x7B = 123 → 123 - 40 = 83 °C
        let raw_frame = [0x03, 0x41, 0x05, 0x7B, 0x00, 0x00, 0x00, 0x00];
        let result = EngineCoolantTemperature::process(&raw_frame);

        println!("{result:#?}");
        assert_eq!(result, Ok(PidValue::I16(83)));
    }

    #[test]
    fn below_zero() {
        // 0x0A = 10 → 10 - 40 = -30 °C (استارت سرد زمستان)
        let raw_frame = [0x03, 0x41, 0x05, 0x0A, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            EngineCoolantTemperature::process(&raw_frame),
            Ok(PidValue::I16(-30))
        );
    }

    #[test]
    fn boundaries() {
        // کمترین: -40 °C، بیشترین: 215 °C
        let min = [0x03, 0x41, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00];
        let max = [0x03, 0x41, 0x05, 0xFF, 0x00, 0x00, 0x00, 0x00];

        assert_eq!(
            EngineCoolantTemperature::process(&min),
            Ok(PidValue::I16(-40))
        );
        assert_eq!(
            EngineCoolantTemperature::process(&max),
            Ok(PidValue::I16(215))
        );
    }

    #[test]
    fn too_much_data() {
        let raw_frame = [0x04, 0x41, 0x05, 0x7B, 0x01, 0x00, 0x00, 0x00];
        assert_eq!(
            EngineCoolantTemperature::process(&raw_frame),
            Err(PidError::BadLength)
        );
    }

    #[test]
    fn no_data() {
        let raw_frame = [0x02, 0x41, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            EngineCoolantTemperature::process(&raw_frame),
            Err(PidError::TooShort)
        );
    }

    #[test]
    fn wrong_pid() {
        // جواب PID 0x0F (دمای هوای ورودی) به decoder coolant رسیده
        let raw_frame = [0x03, 0x41, 0x0F, 0x7B, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            EngineCoolantTemperature::process(&raw_frame),
            Err(PidError::WrongPid)
        );
    }

    #[test]
    fn negative_response() {
        let raw_frame = [0x03, 0x7F, 0x01, 0x12, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            EngineCoolantTemperature::process(&raw_frame),
            Err(PidError::NegativeResponse(0x12))
        );
    }
}
