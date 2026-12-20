use crate::pids::mode01::{Pid, PidError, bytes};

pub struct SupportedPids<const P: u8>;

pub fn discover<Error>(
    mut read_mask: impl FnMut(u8) -> Result<u32, Error>,
    mut on_pid: impl FnMut(u8),
) -> Result<(), Error> {
    for base in (0u8..=0xE0).step_by(0x20) {
        let mask = read_mask(base)?;
        for offset in 1..0x20 {
            if SupportedPids::<0>::is_supported(mask, offset) {
                on_pid(base + offset);
            }
        }
        if mask & 1 == 0 {
            break;
        }
    }
    Ok(())
}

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
