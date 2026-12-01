// Fuel pressure

use crate::{
    consts::mode01::{names::PID_0A_NAME, pids::PID_0A, units::KILOPASCAL},
    pids::mode01::{Pid, PidError},
};

pub struct FuelPressure;
impl Pid for FuelPressure {
    const PID: u8 = PID_0A;
    const NAME: &'static str = PID_0A_NAME;
    const UNIT: Option<&'static str> = KILOPASCAL;

    type Value = u16;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(u16::from(a) * 3)
    }
}

// Can raw frame data
#[cfg(test)]
mod can_raw_frame_data {
    use crate::pids::mode01::{Pid, pid_0a::FuelPressure};

    #[test]
    fn standard_data() {
        let data = [0x03, 0x41, 0x0A, 0x89, 0xAA, 0xAA, 0xAA, 0xAA];
        println!("{:#?}", FuelPressure::strip_pci(&data))
    }

    #[test]
    fn empty_data() {
        let data = [];
        println!("{:#?}", FuelPressure::strip_pci(&data))
    }

    #[test]
    fn not_single_frame_data() {
        let data = [0xFA, 0x41, 0x0A, 0x89, 0xAA, 0xAA, 0xAA, 0xAA];
        println!("{:#?}", FuelPressure::strip_pci(&data))
    }

    #[test]
    fn bad_length_data() {
        let data = [0x03, 0x41, 0x0A];
        println!("{:#?}", FuelPressure::strip_pci(&data))
    }
}

// Validation
#[cfg(test)]
mod validation_data {
    use crate::pids::mode01::{Pid, pid_0a::FuelPressure};

    #[test]
    fn standard_data() {
        let data = [0x41, 0x0A, 0x78];
        println!("{:#?}", FuelPressure::validate_response(&data))
    }

    #[test]
    fn wrong_mode() {
        let data = [0x42, 0x0A, 0x78];
        println!("{:#?}", FuelPressure::validate_response(&data))
    }

    #[test]
    fn wrong_pid() {
        let data = [0x41, 0x0B, 0x78];
        println!("{:#?}", FuelPressure::validate_response(&data))
    }

    #[test]
    fn too_short_data() {
        let data = [0x41];
        println!("{:#?}", FuelPressure::validate_response(&data))
    }

    #[test]
    fn nrc_data() {
        let data = [0x7F, 0x0A, 0x88];
        println!("{:#?}", FuelPressure::validate_response(&data))
    }
}

// Decoder
#[cfg(test)]
mod decoder {
    use crate::pids::mode01::{Pid, pid_0a::FuelPressure};

    #[test]
    fn standard_data() {
        let data = [0x89];
        println!("{:#?}", FuelPressure::decode(&data))
    }

    #[test]
    fn max_data() {
        let data = [0xFF];
        println!("{:#?}", FuelPressure::decode(&data))
    }

    #[test]
    fn min_data() {
        let data = [0x00];
        println!("{:#?}", FuelPressure::decode(&data))
    }

    #[test]
    fn data_to_short() {
        let data = [];
        println!("{:#?}", FuelPressure::decode(&data))
    }
}

// Process
#[cfg(test)]
mod process {
    use crate::pids::mode01::{Pid, pid_0a::FuelPressure};

    #[test]
    fn standard_data() {
        let data = [0x03, 0x41, 0x0A, 0x89, 0xAA, 0xAA, 0xAA, 0xAA];
        println!("{:#?}", FuelPressure::process(&data));
    }
}
