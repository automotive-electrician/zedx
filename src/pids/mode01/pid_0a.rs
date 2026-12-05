// Fuel pressure

use crate::{
    consts::mode01::{names::PID_0A_NAME, pids::PID_0A, units::KILOPASCAL},
    pids::mode01::{Pid, PidError},
};

pub struct FuelPressure;
impl Pid for FuelPressure {
    const PID: u8 = PID_0A;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_0A_NAME;
    const UNIT: Option<&'static str> = KILOPASCAL;

    type Value = u16;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(u16::from(a) * 3)
    }
}

#[cfg(test)]
mod tests {
    use crate::pids::mode01::{Pid, PidError, PidValue, pid_0a::FuelPressure};

    #[test]
    fn strips_single_frame_pci_and_rejects_invalid_frames() {
        assert_eq!(
            FuelPressure::strip_pci(&[0x03, 0x41, 0x0A, 0x89, 0xAA]),
            Ok(&[0x41, 0x0A, 0x89][..])
        );
        assert_eq!(FuelPressure::strip_pci(&[]), Err(PidError::TooShort));
        assert_eq!(FuelPressure::strip_pci(&[0x00]), Ok(&[][..]));
        assert_eq!(
            FuelPressure::strip_pci(&[0x03, 0x41, 0x0A]),
            Err(PidError::BadLength)
        );
        assert_eq!(
            FuelPressure::strip_pci(&[0x10, 0x41, 0x0A, 0x89]),
            Err(PidError::NotSingleFrame)
        );
    }

    #[test]
    fn validates_positive_and_negative_responses() {
        assert_eq!(
            FuelPressure::validate_response(&[0x41, 0x0A, 0x78]),
            Ok(&[0x78][..])
        );
        assert_eq!(
            FuelPressure::validate_response(&[0x42, 0x0A, 0x78]),
            Err(PidError::WrongMode)
        );
        assert_eq!(
            FuelPressure::validate_response(&[0x41, 0x0B, 0x78]),
            Err(PidError::WrongPid)
        );
        assert_eq!(
            FuelPressure::validate_response(&[0x41]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            FuelPressure::validate_response(&[0x7F, 0x01, 0x11]),
            Err(PidError::NegativeResponse(0x11))
        );
        assert_eq!(
            FuelPressure::validate_response(&[0x7F, 0x01]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            FuelPressure::validate_response(&[0x7F, 0x02, 0x11]),
            Err(PidError::WrongMode)
        );
        assert_eq!(
            FuelPressure::validate_response(&[0x7F, 0x01, 0x11, 0x00]),
            Err(PidError::BadLength)
        );
    }

    #[test]
    fn decodes_exact_length_fuel_pressure() {
        assert_eq!(FuelPressure::decode(&[0x89]), Ok(411));
        assert_eq!(FuelPressure::decode(&[0xFF]), Ok(765));
        assert_eq!(FuelPressure::decode(&[0x00]), Ok(0));
        assert_eq!(FuelPressure::decode(&[]), Err(PidError::TooShort));
        assert_eq!(
            FuelPressure::decode(&[0x89, 0x00]),
            Err(PidError::BadLength)
        );
    }

    #[test]
    fn processes_valid_and_invalid_frames() {
        assert_eq!(
            FuelPressure::process(&[0x03, 0x41, 0x0A, 0x89, 0xAA, 0xAA]),
            Ok(PidValue::U16(411))
        );
        assert_eq!(
            FuelPressure::process(&[0x03, 0x42, 0x0A, 0x89]),
            Err(PidError::WrongMode)
        );
        assert_eq!(
            FuelPressure::process(&[0x03, 0x41, 0x0B, 0x89]),
            Err(PidError::WrongPid)
        );
        assert_eq!(
            FuelPressure::process(&[0x02, 0x41, 0x0A]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            FuelPressure::process(&[0x04, 0x41, 0x0A, 0x89, 0x00]),
            Err(PidError::BadLength)
        );
        assert_eq!(
            FuelPressure::process(&[0x03, 0x7F, 0x01, 0x11]),
            Err(PidError::NegativeResponse(0x11))
        );
    }
}
