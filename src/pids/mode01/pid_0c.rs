// Engine Speed (RPM)

use crate::{
    consts::mode01::{names::PID_0C_NAME, pids::PID_0C, units::RPM},
    pids::mode01::{Pid, PidError, bytes},
};

pub struct EngineSpeed;
impl Pid for EngineSpeed {
    const PID: u8 = PID_0C;
    const NAME: &'static str = PID_0C_NAME;
    const UNIT: Option<&'static str> = RPM;

    type Value = f32;
    fn decode(data: &[u8]) -> Result<f32, PidError> {
        let [a, b] = bytes::<2>(data)?;
        Ok(f32::from(u16::from_be_bytes([a, b])) * 0.25)
    }
}

#[cfg(test)]
mod tests {
    use crate::pids::mode01::{Pid, PidError, PidValue, pid_0c::EngineSpeed};

    #[test]
    fn normal_data() {
        let raw_frame = [0x04, 0x41, 0x0C, 0xF9, 0x00, 0x00, 0x00, 0x00];
        let result = EngineSpeed::process(&raw_frame);
        println!("RPM: {:#?}", result);
        assert_eq!(result, Ok(PidValue::F32(15936.0)));
    }

    #[test]
    fn empty_data() {
        let raw_frame = [];
        let result = EngineSpeed::process(&raw_frame);
        println!("RPM: {:#?}", result);
        assert_eq!(result, Err(PidError::IsEmpty));
    }

    #[test]
    fn not_single_frame_data() {
        let raw_frame = [0x10, 0x41, 0x0C, 0xF9, 0x00, 0x00, 0x00, 0x00];
        let result = EngineSpeed::process(&raw_frame);
        println!("RPM: {:#?}", result);
        assert_eq!(result, Err(PidError::NotSingleFrame));
    }

    #[test]
    fn bad_length_data() {
        let raw_frame = [0x03, 0x41, 0x0C];
        let result = EngineSpeed::process(&raw_frame);
        println!("RPM: {:#?}", result);
        assert_eq!(result, Err(PidError::BadLength));
    }

    #[test]
    fn wrong_mode() {
        let raw_frame = [0x03, 0x40, 0x0C, 0xF9, 0x00, 0x00, 0x00, 0x00];
        let result = EngineSpeed::process(&raw_frame);
        println!("RPM: {:#?}", result);
        assert_eq!(result, Err(PidError::WrongMode))
    }

    #[test]
    fn wrong_pid() {
        let raw_frame = [0x03, 0x41, 0x0F, 0xF9, 0x00, 0x00, 0x00, 0x00];
        let result = EngineSpeed::process(&raw_frame);
        println!("RPM: {:#?}", result);
        assert_eq!(result, Err(PidError::WrongPid))
    }

    #[test]
    fn negative_response() {
        // 7F <mode> <NRC>
        let raw_frame = [0x03, 0x7F, 0x01, 0x12, 0x00, 0x00, 0x00, 0x00];
        let result = EngineSpeed::process(&raw_frame);

        println!("RPM: {result:#?}");
        assert_eq!(result, Err(PidError::NegativeResponse(0x12)));
    }
}
