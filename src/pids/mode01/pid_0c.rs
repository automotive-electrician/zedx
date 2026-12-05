// Engine Speed (RPM)

use crate::{
    consts::mode01::{MODE_01, names::PID_0C_NAME, pids::PID_0C, units::RPM},
    pids::mode01::{Pid, PidError},
};

pub struct EngineSpeed;
impl Pid for EngineSpeed {
    const PID: u8 = PID_0C;
    const DATA_LEN: Option<usize> = Some(2);
    const NAME: &'static str = PID_0C_NAME;
    const UNIT: Option<&'static str> = RPM;

    type Value = f32;
    fn decode(data: &[u8]) -> Result<f32, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        let b = data.get(1).copied().ok_or(PidError::TooShort)?;
        Ok(f32::from(u16::from_be_bytes([a, b])) * 0.25)
    }
}

#[cfg(test)]
mod tests {
    use crate::pids::mode01::{Pid, PidError, PidValue, pid_0c::EngineSpeed};

    #[test]
    fn strips_pci_and_rejects_invalid_frames() {
        assert_eq!(
            EngineSpeed::strip_pci(&[0x04, 0x41, 0x0C, 0xA8, 0x85, 0x00]),
            Ok(&[0x41, 0x0C, 0xA8, 0x85][..])
        );
        assert_eq!(EngineSpeed::strip_pci(&[]), Err(PidError::TooShort));
        assert_eq!(EngineSpeed::strip_pci(&[0x00]), Ok(&[][..]));
        assert_eq!(
            EngineSpeed::strip_pci(&[0x10, 0x41, 0x0C]),
            Err(PidError::NotSingleFrame)
        );
        assert_eq!(
            EngineSpeed::strip_pci(&[0x04, 0x41, 0x0C, 0x77]),
            Err(PidError::BadLength)
        );
    }

    #[test]
    fn validates_positive_and_negative_responses() {
        assert_eq!(
            EngineSpeed::validate_response(&[0x41, 0x0C, 0xA8, 0x20]),
            Ok(&[0xA8, 0x20][..])
        );
        assert_eq!(
            EngineSpeed::validate_response(&[0x41]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            EngineSpeed::validate_response(&[0x85, 0x0C, 0xA8, 0x20]),
            Err(PidError::WrongMode)
        );
        assert_eq!(
            EngineSpeed::validate_response(&[0x41, 0x0D, 0xA8, 0x20]),
            Err(PidError::WrongPid)
        );
        assert_eq!(
            EngineSpeed::validate_response(&[0x7F, 0x01, 0x11]),
            Err(PidError::NegativeResponse(0x11))
        );
        assert_eq!(
            EngineSpeed::validate_response(&[0x7F, 0x01]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            EngineSpeed::validate_response(&[0x7F, 0x02, 0x11]),
            Err(PidError::WrongMode)
        );
        assert_eq!(
            EngineSpeed::validate_response(&[0x7F, 0x01, 0x11, 0x00]),
            Err(PidError::BadLength)
        );
    }

    #[test]
    fn decodes_rpm_and_enforces_data_length() {
        assert_eq!(EngineSpeed::decode(&[0x2A, 0x01]), Ok(2688.25));
        assert_eq!(EngineSpeed::decode(&[0xFF, 0xFF]), Ok(16383.75));
        assert_eq!(EngineSpeed::decode(&[0x00, 0x00]), Ok(0.0));
        assert_eq!(EngineSpeed::decode(&[0x2A]), Err(PidError::TooShort));
        assert_eq!(
            EngineSpeed::decode(&[0x2A, 0x01, 0x00]),
            Err(PidError::BadLength)
        );
    }

    #[test]
    fn processes_valid_and_invalid_frames() {
        assert_eq!(
            EngineSpeed::process(&[0x04, 0x41, 0x0C, 0x68, 0x85, 0x00, 0x00]),
            Ok(PidValue::F32(6689.25))
        );
        assert_eq!(
            EngineSpeed::process(&[0x02, 0x41, 0x0C]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            EngineSpeed::process(&[0x05, 0x41, 0x0C, 0x68, 0x85, 0x00]),
            Err(PidError::BadLength)
        );
        assert_eq!(
            EngineSpeed::process(&[0x03, 0x7F, 0x01, 0x11]),
            Err(PidError::NegativeResponse(0x11))
        );
    }
}
