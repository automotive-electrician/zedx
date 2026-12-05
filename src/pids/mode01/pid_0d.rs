// Vehicle speed

use crate::{
    consts::mode01::{names::PID_0D_NAME, pids::PID_0D, units::KILIMETRES_PER_HOUR},
    pids::mode01::{Pid, PidError},
};

pub struct VehicleSpeed;
impl Pid for VehicleSpeed {
    const PID: u8 = PID_0D;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_0D_NAME;
    const UNIT: Option<&'static str> = KILIMETRES_PER_HOUR;

    type Value = u8;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Self::validate_data_len(data)?;
        let a = data.first().copied().ok_or(PidError::TooShort)?;
        Ok(a)
    }
}

// tests
#[cfg(test)]
mod process_test {
    use crate::pids::mode01::{Pid, PidError, PidValue, pid_0d::VehicleSpeed};

    #[test]
    fn standard_data() {
        let data = [0x03, 0x41, 0x0D, 0x85, 0x00, 0x00, 0x00, 0x55];
        assert_eq!(VehicleSpeed::process(&data), Ok(PidValue::U8(0x85)));
    }

    #[test]
    fn rejects_short_and_extra_data() {
        assert_eq!(VehicleSpeed::decode(&[]), Err(PidError::TooShort));
        assert_eq!(
            VehicleSpeed::decode(&[0x85, 0x00]),
            Err(PidError::BadLength)
        );
        assert_eq!(
            VehicleSpeed::process(&[0x02, 0x41, 0x0D]),
            Err(PidError::TooShort)
        );
        assert_eq!(
            VehicleSpeed::process(&[0x04, 0x41, 0x0D, 0x85, 0x00]),
            Err(PidError::BadLength)
        );
    }
}
