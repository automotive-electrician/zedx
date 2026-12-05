use crate::{
    consts::mode01::{MODE_01, pids::PID_00},
    pids::mode01::{Pid, PidError},
};

pub struct SupportedPids<const P: u8, const START_PID: u8, const END_PID: u8>;

impl<const P: u8, const START_PID: u8, const END_PID: u8> Pid
    for SupportedPids<P, START_PID, END_PID>
{
    const MODE: u8 = MODE_01;
    const PID: u8 = P;
    const DATA_LEN: Option<usize> = Some(4);
    const NAME: &'static str = "Supported PIDs";
    const UNIT: Option<&'static str> = None;

    type Value = u32;

    fn decode(data: &[u8]) -> Result<u32, PidError> {
        Self::validate_data_len(data)?;
        Ok(u32::from_be_bytes([data[0], data[1], data[2], data[3]]))
    }
}

impl<const P: u8, const START_PID: u8, const END_PID: u8> SupportedPids<P, START_PID, END_PID> {
    pub fn is_supported(mask: u32, target_pid: u8) -> bool {
        if target_pid < START_PID || target_pid > END_PID {
            return false;
        }
        let bit = END_PID - target_pid;
        (mask & (1 << bit)) != 0
    }
}

pub type SupportedPid01to20 = SupportedPids<0x00, 0x01, 0x20>;
pub type SupportedPid21to40 = SupportedPids<0x20, 0x21, 0x40>;
pub type SupportedPid41to60 = SupportedPids<0x40, 0x41, 0x60>;
pub type SupportedPid61to80 = SupportedPids<0x60, 0x61, 0x80>;
pub type SupportedPid81toA0 = SupportedPids<0x80, 0x81, 0xA0>;
pub type SupportedPidA1toC0 = SupportedPids<0xA0, 0xA1, 0xC0>;

// Tests
#[cfg(test)]
mod tests {
    use crate::pids::mode01::{Pid, PidError, PidValue};

    use super::*;

    #[test]
    fn standard_can_frame() {
        let raw = [0x06, 0x41, 0x00, 0x98, 0x85, 0x01, 0x05, 0x00];
        assert_eq!(
            SupportedPid01to20::strip_pci(&raw),
            Ok(&[0x41, 0x00, 0x98, 0x85, 0x01, 0x05][..])
        );
    }

    #[test]
    fn validate_frame() {
        let raw = [0x41, 0x00, 0x98, 0x85, 0x01, 0x05];
        assert_eq!(
            SupportedPid01to20::validate_response(&raw),
            Ok(&[0x98, 0x85, 0x01, 0x05][..])
        );
        assert_eq!(
            SupportedPid01to20::validate_response(&[0x41, 0x20, 0x98, 0x85, 0x01, 0x05]),
            Err(PidError::WrongPid)
        );
        assert_eq!(
            SupportedPid01to20::validate_response(&[0x42, 0x00, 0x98, 0x85, 0x01, 0x05]),
            Err(PidError::WrongMode)
        );
    }

    #[test]
    fn decode_standard() {
        let raw = [0x98, 0x85, 0x01, 0x05];
        assert_eq!(SupportedPid01to20::decode(&raw), Ok(0x9885_0105));
        assert_eq!(
            SupportedPid01to20::decode(&[0x98, 0x85, 0x01]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            SupportedPid01to20::decode(&[0x98, 0x85, 0x01, 0x05, 0x00]),
            Err(PidError::BadLength)
        );
    }

    #[test]
    fn process() {
        let raw = [0x06, 0x41, 0x00, 0x98, 0x85, 0x01, 0x05, 0x00];
        assert_eq!(
            SupportedPid01to20::process(&raw),
            Ok(PidValue::U32(0x9885_0105))
        );
        assert_eq!(
            SupportedPid01to20::process(&[0x05, 0x41, 0x00, 0x98, 0x85, 0x01]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            SupportedPid01to20::process(&[0x07, 0x41, 0x00, 0x98, 0x85, 0x01, 0x05, 0x00]),
            Err(PidError::BadLength)
        );
    }

    #[test]
    fn is_supported() {
        let raw = [0x06, 0x41, 0x00, 0x98, 0x85, 0x11, 0x05, 0x00];
        let Ok(PidValue::U32(mask)) = SupportedPid01to20::process(&raw) else {
            panic!("expected supported PID mask");
        };
        assert_eq!(mask, 0x9885_1105);
        assert!(SupportedPid01to20::is_supported(mask, 0x01));
        assert!(!SupportedPid01to20::is_supported(mask, 0x02));
        assert!(SupportedPid01to20::is_supported(mask, 0x04));
        assert!(SupportedPid01to20::is_supported(mask, 0x14));
        assert!(SupportedPid01to20::is_supported(mask, 0x1E));
        assert!(SupportedPid01to20::is_supported(mask, 0x20));
        assert!(!SupportedPid01to20::is_supported(mask, 0x00));
        assert!(!SupportedPid01to20::is_supported(mask, 0x21));
    }
}
