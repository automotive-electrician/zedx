// Timing advance

use crate::{
    consts::mode01::{names::PID_0E_NAME, pids::PID_0E, units::DEGREE},
    pids::mode01::{Pid, PidError, bytes},
};

pub struct TimingAdvance;
impl Pid for TimingAdvance {
    const PID: u8 = PID_0E;
    const NAME: &'static str = PID_0E_NAME;
    const UNIT: Option<&'static str> = DEGREE;

    type Value = f32;
    fn decode(data: &[u8]) -> Result<f32, PidError> {
        let [a] = bytes::<1>(data)?;
        Ok(f32::from(a) * 0.50 - 64.00)
    }
}

#[cfg(test)]
mod tests {
    use super::TimingAdvance;
    use crate::pids::mode01::{Pid, PidError, PidValue};

    #[test]
    fn normal_data() {
        // 0x90 = 144 → 144 / 2 - 64 = 8.0°
        let raw_frame = [0x03, 0x41, 0x0E, 0x90, 0x00, 0x00, 0x00, 0x00];
        let result = TimingAdvance::process(&raw_frame);

        println!("{result:#?}");
        assert_eq!(result, Ok(PidValue::F32(8.0)));
    }

    #[test]
    fn zero_and_negative_advance() {
        // 0x80 → 0°، 0x7F → -0.5° (retard)
        let zero = [0x03, 0x41, 0x0E, 0x80, 0x00, 0x00, 0x00, 0x00];
        let negative = [0x03, 0x41, 0x0E, 0x7F, 0x00, 0x00, 0x00, 0x00];

        assert_eq!(TimingAdvance::process(&zero), Ok(PidValue::F32(0.0)));
        assert_eq!(TimingAdvance::process(&negative), Ok(PidValue::F32(-0.5)));
    }

    #[test]
    fn boundaries() {
        // کمترین: -64°، بیشترین: 63.5°
        let min = [0x03, 0x41, 0x0E, 0x00, 0x00, 0x00, 0x00, 0x00];
        let max = [0x03, 0x41, 0x0E, 0xFF, 0x00, 0x00, 0x00, 0x00];

        assert_eq!(TimingAdvance::process(&min), Ok(PidValue::F32(-64.0)));
        assert_eq!(TimingAdvance::process(&max), Ok(PidValue::F32(63.5)));
    }

    #[test]
    fn too_much_data() {
        let raw_frame = [0x04, 0x41, 0x0E, 0x90, 0x01, 0x00, 0x00, 0x00];
        assert_eq!(TimingAdvance::process(&raw_frame), Err(PidError::BadLength));
    }

    #[test]
    fn no_data() {
        let raw_frame = [0x02, 0x41, 0x0E, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(TimingAdvance::process(&raw_frame), Err(PidError::TooShort));
    }

    #[test]
    fn wrong_pid() {
        let raw_frame = [0x03, 0x41, 0x0D, 0x90, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(TimingAdvance::process(&raw_frame), Err(PidError::WrongPid));
    }

    #[test]
    fn negative_response() {
        let raw_frame = [0x03, 0x7F, 0x01, 0x12, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            TimingAdvance::process(&raw_frame),
            Err(PidError::NegativeResponse(0x12))
        );
    }
}
