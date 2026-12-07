// Intake air temperature

use crate::{
    consts::mode01::{names::PID_0F_NAME, pids::PID_0F, units::CELSIUS},
    pids::mode01::{Pid, PidError, bytes},
};

pub struct IntakeAirTemperature;
impl Pid for IntakeAirTemperature {
    const PID: u8 = PID_0F;
    const NAME: &'static str = PID_0F_NAME;
    const UNIT: Option<&'static str> = CELSIUS;

    type Value = i16;
    fn decode(data: &[u8]) -> Result<i16, PidError> {
        let [a] = bytes::<1>(data)?;
        Ok(i16::from(a) - 40)
    }
}

#[cfg(test)]
mod tests {
    use super::IntakeAirTemperature;
    use crate::pids::mode01::{Pid, PidError, PidValue};

    #[test]
    fn normal_data() {
        // 0x41 = 65 → 65 - 40 = 25 °C
        let raw_frame = [0x03, 0x41, 0x0F, 0x41, 0x00, 0x00, 0x00, 0x00];
        let result = IntakeAirTemperature::process(&raw_frame);

        println!("{result:#?}");
        assert_eq!(result, Ok(PidValue::I16(25)));
    }

    #[test]
    fn below_zero() {
        // 0x1E = 30 → 30 - 40 = -10 °C
        let raw_frame = [0x03, 0x41, 0x0F, 0x1E, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            IntakeAirTemperature::process(&raw_frame),
            Ok(PidValue::I16(-10))
        );
    }

    #[test]
    fn boundaries() {
        // کمترین: -40 °C، بیشترین: 215 °C
        let min = [0x03, 0x41, 0x0F, 0x00, 0x00, 0x00, 0x00, 0x00];
        let max = [0x03, 0x41, 0x0F, 0xFF, 0x00, 0x00, 0x00, 0x00];

        assert_eq!(IntakeAirTemperature::process(&min), Ok(PidValue::I16(-40)));
        assert_eq!(IntakeAirTemperature::process(&max), Ok(PidValue::I16(215)));
    }

    #[test]
    fn too_much_data() {
        let raw_frame = [0x04, 0x41, 0x0F, 0x41, 0x01, 0x00, 0x00, 0x00];
        assert_eq!(
            IntakeAirTemperature::process(&raw_frame),
            Err(PidError::BadLength)
        );
    }

    #[test]
    fn no_data() {
        let raw_frame = [0x02, 0x41, 0x0F, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            IntakeAirTemperature::process(&raw_frame),
            Err(PidError::TooShort)
        );
    }

    #[test]
    fn wrong_pid() {
        // جواب PID 0x05 (coolant) به decoder دمای هوای ورودی رسیده
        let raw_frame = [0x03, 0x41, 0x05, 0x41, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            IntakeAirTemperature::process(&raw_frame),
            Err(PidError::WrongPid)
        );
    }

    #[test]
    fn negative_response() {
        let raw_frame = [0x03, 0x7F, 0x01, 0x12, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            IntakeAirTemperature::process(&raw_frame),
            Err(PidError::NegativeResponse(0x12))
        );
    }
}
