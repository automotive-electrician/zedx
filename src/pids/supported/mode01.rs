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
    const NAME: &'static str = "Supported PIDs";
    const UNIT: Option<&'static str> = None;

    type Value = u32;

    fn decode(data: &[u8]) -> Result<u32, PidError> {
        if data.len() < 4 {
            return Err(PidError::TooShort);
        }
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
    use crate::pids::mode01::PidValue;

    use super::*;

    #[test]
    fn standard_can_frame() {
        let raw = [0x06, 0x41, 0x00, 0x98, 0x85, 0x01, 0x05, 0x00];
        println!("{:#?}", SupportedPid01to20::strip_pci(&raw))
    }

    #[test]
    fn validate_frame() {
        let raw = [0x41, 0x00, 0x98, 0x85, 0x01, 0x05];
        println!("{:#?}", SupportedPid01to20::validate_response(&raw))
    }

    #[test]
    fn decode_standard() {
        let raw = [0x98, 0x85, 0x01, 0x05];
        println!("{:#?}", SupportedPid01to20::decode(&raw))
    }

    #[test]
    fn process() {
        let raw = [0x06, 0x41, 0x00, 0x98, 0x85, 0x01, 0x05, 0x00];
        println!("{:#?}", SupportedPid01to20::process(&raw))
    }

    #[test]
    fn is_supported() {
        let raw = [0x06, 0x41, 0x00, 0x98, 0x85, 0x11, 0x05, 0x00];
        let PidValue::U32(mask) = SupportedPid01to20::process(&raw).unwrap() else {
            panic!("expected U32");
        };
        println!("mask = {mask:#010x} = {mask:032b}");

        for pid in 0x00..=0x21u8 {
            println!(
                "PID {pid:#04x}: {}",
                SupportedPid01to20::is_supported(mask, pid)
            );
        }
    }
}
