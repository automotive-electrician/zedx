use std::{
    io::ErrorKind,
    time::{Duration, Instant},
};

use socketcan::{CanFilter, CanFrame, CanSocket, EmbeddedFrame, Socket, SocketOptions, StandardId};

use crate::{
    can::error::CanError,
    consts::mode01::MODE_01,
    pids::mode01::{Pid, PidValue, strip_pci, validate_payload},
};

const RESPONSE_ID: u32 = 0x7E8;

// 0x7F8: 11111111000, Disable 29 bit frame, Disable RTR
const RESPONSE_MASK: u32 = 0x7F8 | 0x8000_0000 | 0x4000_0000;

// احتمال تغییر شناسه در صورت جواب نگرفتن از ecu
const REQUEST_ID: StandardId = match StandardId::new(0x7E0) {
    Some(id) => id,
    None => panic!("Invalid request id"),
};

pub struct CanBus {
    socket: CanSocket,
    timeout: Duration,
}

impl CanBus {
    pub fn open(interface: &str, timeout: Duration) -> Result<Self, CanError> {
        let socket = CanSocket::open(interface)?;
        socket.set_read_timeout(timeout)?;
        socket.set_filters(&[CanFilter::new(RESPONSE_ID, RESPONSE_MASK)])?;
        Ok(Self { socket, timeout })
    }

    pub fn send_request(&self, mode: u8, pid: u8) -> Result<(), CanError> {
        let data = build_request(mode, pid);
        let frame = CanFrame::new(REQUEST_ID, &data).ok_or(CanError::InvalidFrame)?; // Ex: ID: 0x7E0, Data: 8 byte
        self.socket.write_frame(&frame)?;
        Ok(())
    }

    fn read_response(&self, mode: u8, pid: u8) -> Result<CanFrame, CanError> {
        let deadline = Instant::now() + self.timeout; // Instant + Duration
        loop {
            let frame = match self.socket.read_frame() {
                Ok(f) => f,
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                    return Err(CanError::Timeout);
                }
                Err(e) => return Err(e.into()),
            };

            if is_reply(frame.data(), mode, pid) {
                return Ok(frame);
            }

            if Instant::now() >= deadline {
                return Err(CanError::Timeout);
            }
        }
    }

    pub fn query_mode01_raw<T>(
        &self,
        pid: u8,
        handle: impl FnOnce(&[u8]) -> Result<T, CanError>,
    ) -> Result<T, CanError> {
        self.send_request(MODE_01, pid)?;
        let frame = self.read_response(MODE_01, pid)?;
        let payload = strip_pci(frame.data())?;
        handle(validate_payload(payload, MODE_01, pid)?)
    }

    pub fn query<PID: Pid>(&self) -> Result<PidValue, CanError> {
        self.send_request(PID::MODE, PID::PID)?;
        let frame = self.read_response(PID::MODE, PID::PID)?;
        Ok(PID::process(frame.data())?)
    }
}

const NEGATIVE_SID: u8 = 0x7F;
const POSITIVE_OFFSET: u8 = 0x40;

#[inline]
fn is_reply(data: &[u8], mode: u8, pid: u8) -> bool {
    if data.len() < 3 {
        return false;
    }
    (data[1] == mode.wrapping_add(POSITIVE_OFFSET) && data[2] == pid)
        || (data[1] == NEGATIVE_SID && data[2] == mode)
}

#[inline]
const fn build_request(mode: u8, pid: u8) -> [u8; 8] {
    [0x02, mode, pid, 0, 0, 0, 0, 0]
}
