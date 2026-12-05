// OBD standards this vehicle conforms to

use crate::{
    consts::mode01::{names::PID_1C_NAME, pids::PID_1C},
    pids::mode01::{Pid, PidError},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdStandard {
    CarbObdII,        // 1
    EpaObd,           // 2
    ObdAndObdII,      // 3
    ObdI,             // 4
    NotObdCompliant,  // 5
    Eobd,             // 6
    EobdAndObdII,     // 7
    EobdAndObd,       // 8
    EobdObdAndObdII,  // 9
    Jobd,             // 10
    JobdAndObdII,     // 11
    JobdAndEobd,      // 12
    JobdEobdAndObdII, // 13
    ObdEobdKobd,      // 14
    ObdObdIIEobdKobd, // 15
    Emd,              // 17
    EmdPlus,          // 18
    HdObdC,           // 19
    HdObd,            // 20
    WwhObd,           // 21
    HdEobdI,          // 23
    HdEobdIN,         // 24
    HdEobdII,         // 25
    HdEobdIIN,        // 26
    HdZev,            // 27
    ObdBr1,           // 28
    ObdBr2,           // 29
    Kobd,             // 30
    IobdI,            // 31
    IobdII,           // 32
    HdEobdIV,         // 33
    ObdObdIIAndHdObd, // 34
    ObdBr3,           // 35
    Reserved(u8),
    J1939Special(u8),
}

impl ObdStandard {
    pub const fn from_byte(a: u8) -> Self {
        match a {
            1 => Self::CarbObdII,
            2 => Self::EpaObd,
            3 => Self::ObdAndObdII,
            4 => Self::ObdI,
            5 => Self::NotObdCompliant,
            6 => Self::Eobd,
            7 => Self::EobdAndObdII,
            8 => Self::EobdAndObd,
            9 => Self::EobdObdAndObdII,
            10 => Self::Jobd,
            11 => Self::JobdAndObdII,
            12 => Self::JobdAndEobd,
            13 => Self::JobdEobdAndObdII,
            14 => Self::ObdEobdKobd,
            15 => Self::ObdObdIIEobdKobd,
            17 => Self::Emd,
            18 => Self::EmdPlus,
            19 => Self::HdObdC,
            20 => Self::HdObd,
            21 => Self::WwhObd,
            23 => Self::HdEobdI,
            24 => Self::HdEobdIN,
            25 => Self::HdEobdII,
            26 => Self::HdEobdIIN,
            27 => Self::HdZev,
            28 => Self::ObdBr1,
            29 => Self::ObdBr2,
            30 => Self::Kobd,
            31 => Self::IobdI,
            32 => Self::IobdII,
            33 => Self::HdEobdIV,
            34 => Self::ObdObdIIAndHdObd,
            35 => Self::ObdBr3,
            251..=255 => Self::J1939Special(a),
            _ => Self::Reserved(a),
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::CarbObdII => "OBD-II as defined by the CARB",
            Self::EpaObd => "OBD as defined by the EPA",
            Self::ObdAndObdII => "OBD and OBD-II",
            Self::ObdI => "OBD-I",
            Self::NotObdCompliant => "Not OBD compliant",
            Self::Eobd => "EOBD (Europe)",
            Self::EobdAndObdII => "EOBD and OBD-II",
            Self::EobdAndObd => "EOBD and OBD",
            Self::EobdObdAndObdII => "EOBD, OBD and OBD II",
            Self::Jobd => "JOBD (Japan)",
            Self::JobdAndObdII => "JOBD and OBD II",
            Self::JobdAndEobd => "JOBD and EOBD",
            Self::JobdEobdAndObdII => "JOBD, EOBD, and OBD II",
            Self::ObdEobdKobd => "OBD, EOBD, and KOBD",
            Self::ObdObdIIEobdKobd => "OBD, OBD II, EOBD, and KOBD",
            Self::Emd => "Engine Manufacturer Diagnostics (EMD)",
            Self::EmdPlus => "Engine Manufacturer Diagnostics Enhanced (EMD+)",
            Self::HdObdC => "Heavy Duty On-Board Diagnostics (Child/Partial) (HD OBD-C)",
            Self::HdObd => "Heavy Duty On-Board Diagnostics (HD OBD)",
            Self::WwhObd => "World Wide Harmonized OBD (WWH OBD)",
            Self::HdEobdI => "Heavy Duty Euro OBD Stage I without NOx control (HD EOBD-I)",
            Self::HdEobdIN => "Heavy Duty Euro OBD Stage I with NOx control (HD EOBD-I N)",
            Self::HdEobdII => "Heavy Duty Euro OBD Stage II without NOx control (HD EOBD-II)",
            Self::HdEobdIIN => "Heavy Duty Euro OBD Stage II with NOx control (HD EOBD-II N)",
            Self::HdZev => "Heavy Duty ZEV",
            Self::ObdBr1 => "Brazil OBD Phase 1 (OBDBr-1)",
            Self::ObdBr2 => "Brazil OBD Phase 2 (OBDBr-2)",
            Self::Kobd => "Korean OBD (KOBD)",
            Self::IobdI => "India OBD I (IOBD I)",
            Self::IobdII => "India OBD II (IOBD II)",
            Self::HdEobdIV => "Heavy Duty Euro OBD Stage VI (HD EOBD-IV)",
            Self::ObdObdIIAndHdObd => "OBD, OBD-II, and HD OBD",
            Self::ObdBr3 => "Brazil OBD Phase 3 (OBDBr-3)",
            Self::Reserved(_) => "Reserved",
            Self::J1939Special(_) => "Not available for assignment (SAE J1939)",
        }
    }
}

pub struct ObdStandardPid;
impl Pid for ObdStandardPid {
    const MODE: u8 = 0x01;
    const PID: u8 = PID_1C;
    const DATA_LEN: Option<usize> = Some(1);
    const NAME: &'static str = PID_1C_NAME;
    const UNIT: Option<&'static str> = None;

    type Value = ObdStandard;
    fn decode(data: &[u8]) -> Result<Self::Value, PidError> {
        Self::validate_data_len(data)?;
        let a = *data.first().ok_or(PidError::TooShort)?;
        Ok(ObdStandard::from_byte(a))
    }
}
