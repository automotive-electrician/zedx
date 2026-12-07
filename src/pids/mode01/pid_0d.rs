// Vehicle speed

use crate::{
    consts::mode01::{names::PID_0D_NAME, pids::PID_0D, units::KILIMETRES_PER_HOUR},
    pids::mode01::{Pid, PidError, bytes},
};

pub struct VehicleSpeed;
impl Pid for VehicleSpeed {
    const PID: u8 = PID_0D;
    const NAME: &'static str = PID_0D_NAME;
    const UNIT: Option<&'static str> = KILIMETRES_PER_HOUR;

    type Value = u8;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        let [a] = bytes::<1>(data)?;
        Ok(a)
    }
}

#[cfg(test)]
mod tests {
    use super::VehicleSpeed;
    use crate::pids::mode01::{Pid, PidError, PidValue};

    #[test]
    fn normal_data() {
        // 0x3C = 60 km/h
        let raw_frame = [0x03, 0x41, 0x0D, 0x3C, 0x00, 0x00, 0x00, 0x00];
        let result = VehicleSpeed::process(&raw_frame);

        println!("{result:#?}");
        assert_eq!(result, Ok(PidValue::U8(60)));
    }

    #[test]
    fn boundaries() {
        let stopped = [0x03, 0x41, 0x0D, 0x00, 0x00, 0x00, 0x00, 0x00];
        let max = [0x03, 0x41, 0x0D, 0xFF, 0x00, 0x00, 0x00, 0x00];

        assert_eq!(VehicleSpeed::process(&stopped), Ok(PidValue::U8(0)));
        assert_eq!(VehicleSpeed::process(&max), Ok(PidValue::U8(255)));
    }

    #[test]
    fn too_much_data() {
        // PCI 0x04 یعنی دو بایت داده، ولی این PID فقط یکی می‌خواهد
        let raw_frame = [0x04, 0x41, 0x0D, 0x3C, 0x01, 0x00, 0x00, 0x00];
        assert_eq!(VehicleSpeed::process(&raw_frame), Err(PidError::BadLength));
    }

    #[test]
    fn no_data() {
        // PCI 0x02 یعنی فقط mode و PID هست و داده‌ای نیست
        let raw_frame = [0x02, 0x41, 0x0D, 0x00, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(VehicleSpeed::process(&raw_frame), Err(PidError::TooShort));
    }

    #[test]
    fn wrong_pid() {
        // جواب PID 0x0C به دست decoder سرعت رسیده
        let raw_frame = [0x03, 0x41, 0x0C, 0x3C, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(VehicleSpeed::process(&raw_frame), Err(PidError::WrongPid));
    }

    #[test]
    fn wrong_mode() {
        // 0x42 جواب Mode 02 است
        let raw_frame = [0x03, 0x42, 0x0D, 0x3C, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(VehicleSpeed::process(&raw_frame), Err(PidError::WrongMode));
    }

    #[test]
    fn negative_response() {
        // 7F <mode> <NRC>
        let raw_frame = [0x03, 0x7F, 0x01, 0x12, 0x00, 0x00, 0x00, 0x00];
        assert_eq!(
            VehicleSpeed::process(&raw_frame),
            Err(PidError::NegativeResponse(0x12))
        );
    }

    #[test]
    fn not_a_single_frame() {
        // 0x10 یعنی ISO-TP first frame
        let raw_frame = [0x10, 0x14, 0x41, 0x0D, 0x3C, 0x00, 0x00, 0x00];
        assert_eq!(
            VehicleSpeed::process(&raw_frame),
            Err(PidError::NotSingleFrame)
        );
    }
}
