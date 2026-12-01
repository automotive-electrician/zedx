// Intake manifold absolute pressure

use crate::{
    consts::mode01::{names::PID_0B_NAME, pids::PID_0B, units::KILOPASCAL},
    pids::mode01::{Pid, PidError},
};

pub struct IntakeManifoldAbsolutePressure;
impl Pid for IntakeManifoldAbsolutePressure {
    const PID: u8 = PID_0B;
    const NAME: &'static str = PID_0B_NAME;
    const UNIT: Option<&'static str> = KILOPASCAL;

    type Value = u8;
    fn decode(data: &[u8]) -> Result<u8, PidError> {
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(a)
    }
}

// Decode
#[cfg(test)]
mod process_test {
    use crate::pids::mode01::{Pid, pid_0b::IntakeManifoldAbsolutePressure};

    #[test]
    fn standard_data() {
        let data = [0x03, 0x41, 0x0B, 0x98, 0x02, 0x00, 0x00, 0xAA];
        println!("{:#?}", IntakeManifoldAbsolutePressure::process(&data))
    }

    #[test]
    fn wrong_mode_data() {
        let data = [0x03, 0x40, 0x0B, 0x98, 0x02, 0x00, 0x00, 0xAA];
        println!("{:#?}", IntakeManifoldAbsolutePressure::process(&data))
    }

    #[test]
    fn wrong_pid_data() {
        let data = [0x03, 0x41, 0x22, 0x98, 0x02, 0x00, 0x00, 0xAA];
        println!("{:#?}", IntakeManifoldAbsolutePressure::process(&data))
    }

    #[test]
    fn bad_length_data() {
        let data = [0x04, 0x41];
        println!("{:#?}", IntakeManifoldAbsolutePressure::process(&data))
    }

    #[test]
    fn not_single_frame_data() {
        let data = [0x10, 0x41, 0x0B, 0x98, 0x02, 0x00, 0x00, 0xAA];
        println!("{:#?}", IntakeManifoldAbsolutePressure::process(&data))
    }

    #[test]
    fn not_single_frame_data2() {
        let data = [0x10, 0x41, 0x0B, 0x98, 0x02, 0x00, 0x00, 0xAA, 0xAA, 0xDD];
        println!("{:#?}", IntakeManifoldAbsolutePressure::process(&data))
    }
}
