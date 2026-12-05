// Intake manifold absolute pressure

use crate::{
    consts::mode01::{names::PID_0B_NAME, pids::PID_0B, units::KILOPASCAL},
    pids::mode01::{Pid, PidError},
};

pub struct IntakeManifoldAbsolutePressure;
impl Pid for IntakeManifoldAbsolutePressure {
    const PID: u8 = PID_0B;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_0B_NAME;
    const UNIT: Option<&'static str> = KILOPASCAL;

    type Value = u8;
    fn decode(data: &[u8]) -> Result<u8, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(a)
    }
}

#[cfg(test)]
mod tests {
    use crate::pids::mode01::{Pid, PidError, PidValue, pid_0b::IntakeManifoldAbsolutePressure};

    #[test]
    fn decodes_pressure_and_enforces_data_length() {
        assert_eq!(IntakeManifoldAbsolutePressure::decode(&[0x98]), Ok(0x98));
        assert_eq!(
            IntakeManifoldAbsolutePressure::decode(&[]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            IntakeManifoldAbsolutePressure::decode(&[0x98, 0x00]),
            Err(PidError::BadLength)
        );
    }

    #[test]
    fn processes_valid_response() {
        assert_eq!(
            IntakeManifoldAbsolutePressure::process(&[
                0x03, 0x41, 0x0B, 0x98, 0x02, 0x00, 0x00, 0xAA,
            ]),
            Ok(PidValue::U8(0x98))
        );
    }

    #[test]
    fn rejects_invalid_mode_pid_and_frame_lengths() {
        assert_eq!(
            IntakeManifoldAbsolutePressure::process(&[0x03, 0x40, 0x0B, 0x98]),
            Err(PidError::WrongMode)
        );
        assert_eq!(
            IntakeManifoldAbsolutePressure::process(&[0x03, 0x41, 0x22, 0x98]),
            Err(PidError::WrongPid)
        );
        assert_eq!(
            IntakeManifoldAbsolutePressure::process(&[0x04, 0x41]),
            Err(PidError::BadLength)
        );
        assert_eq!(
            IntakeManifoldAbsolutePressure::process(&[0x10, 0x41, 0x0B, 0x98]),
            Err(PidError::NotSingleFrame)
        );
        assert_eq!(
            IntakeManifoldAbsolutePressure::process(&[0x02, 0x41, 0x0B]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            IntakeManifoldAbsolutePressure::process(&[0x04, 0x41, 0x0B, 0x98, 0x02]),
            Err(PidError::BadLength)
        );
    }
}
