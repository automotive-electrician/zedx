// Fuel pressure

use crate::{
    consts::mode01::{names::PID_0A_NAME, pids::PID_0A, units::KILOPASCAL},
    pids::mode01::{Pid, PidError, bytes},
};

pub struct FuelPressure;
impl Pid for FuelPressure {
    const PID: u8 = PID_0A;
    const NAME: &'static str = PID_0A_NAME;
    const UNIT: Option<&'static str> = KILOPASCAL;

    type Value = u16;
    fn decode(data: &[u8]) -> Result<u16, PidError> {
        let [a] = bytes::<1>(data)?;
        Ok(u16::from(a) * 3)
    }
}

#[cfg(test)]
mod tests {
    use crate::pids::mode01::{Pid, PidError, PidValue, pid_0a::FuelPressure};

    #[test]
    fn normal_data() {
        let raw_frame = [0x03, 0x41, 0x0A, 0xF9, 0x00, 0x00, 0x00, 0x00];
        let result = FuelPressure::process(&raw_frame);
        println!("{:#?}", result);
        assert_eq!(result, Ok(PidValue::U16(747)));
    }

    #[test]
    fn empty_data() {
        let raw_frame = [];
        let result = FuelPressure::process(&raw_frame);
        println!("{:#?}", result);
        assert_eq!(result, Err(PidError::IsEmpty));
    }

    #[test]
    fn not_single_frame_data() {
        let raw_frame = [0x10, 0x41, 0x0A, 0xF9, 0x00, 0x00, 0x00, 0x00];
        let result = FuelPressure::process(&raw_frame);
        println!("{:#?}", result);
        assert_eq!(result, Err(PidError::NotSingleFrame));
    }

    #[test]
    fn bad_length_data() {
        let raw_frame = [0x03, 0x41, 0x0A];
        let result = FuelPressure::process(&raw_frame);
        println!("{:#?}", result);
        assert_eq!(result, Err(PidError::BadLength));
    }

    #[test]
    fn wrong_data() {
        let raw_frame = [0x03, 0x40, 0x0A, 0xF9, 0x00, 0x00, 0x00, 0x00];
        let result = FuelPressure::process(&raw_frame);
        println!("{:#?}", result);
        assert_eq!(result, Err(PidError::WrongMode))
    }

    #[test]
    fn wrong_pid() {
        let raw_frame = [0x03, 0x41, 0x0F, 0xF9, 0x00, 0x00, 0x00, 0x00];
        let result = FuelPressure::process(&raw_frame);
        println!("{:#?}", result);
        assert_eq!(result, Err(PidError::WrongPid))
    }

    #[test]
    fn negative_response() {
        // 7F <mode> <NRC>
        let raw_frame = [0x03, 0x7F, 0x01, 0x12, 0x00, 0x00, 0x00, 0x00];
        let result = FuelPressure::process(&raw_frame);

        println!("{result:#?}");
        assert_eq!(result, Err(PidError::NegativeResponse(0x12)));
    }
}
