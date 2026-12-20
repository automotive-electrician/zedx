use crate::standard_pids::mode01::{Pid, PidError, bytes};

pub struct SupportedPids<const P: u8>;

impl<const P: u8> Pid for SupportedPids<P> {
    const PID: u8 = P;
    const NAME: &'static str = "Supported PIDs";
    const UNIT: Option<&'static str> = None;

    type Value = u32;

    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Ok(u32::from_be_bytes(bytes::<4>(data)?))
    }
}

impl<const P: u8> SupportedPids<P> {
    pub fn is_supported(mask: u32, target_pid: u8) -> bool {
        if target_pid <= P {
            return false;
        }

        let offset = target_pid - P;
        if offset > 0x20 {
            return false;
        }

        mask & (1u32 << (0x20 - offset)) != 0
    }
}

pub type SupportedPid01to20 = SupportedPids<0x00>;
pub type SupportedPid21to40 = SupportedPids<0x20>;
pub type SupportedPid41to60 = SupportedPids<0x40>;
pub type SupportedPid61to80 = SupportedPids<0x60>;
pub type SupportedPid81toA0 = SupportedPids<0x80>;
pub type SupportedPidA1toC0 = SupportedPids<0xA0>;
pub type SupportedPidC1toE0 = SupportedPids<0xC0>;
