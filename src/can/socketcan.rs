use std::{
    io::ErrorKind,
    time::{Duration, Instant},
};

use socketcan::{CanFilter, CanFrame, CanSocket, EmbeddedFrame, Socket, SocketOptions, StandardId};

use crate::{
    can::error::CanError,
    standard_pids::mode01::{Pid, PidValue},
};

const RESPONSE_ID: u32 = 0x7E8;

const RESPONSE_MASK: u32 = 0x7FF | 0x8000_0000 | 0x4000_0000;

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
        let start = Instant::now();
        loop {
            let remaining = self.timeout.saturating_sub(start.elapsed());
            if remaining.is_zero() {
                return Err(CanError::Timeout);
            }
            self.socket
                .set_read_timeout(remaining.max(Duration::from_micros(1)))?;
            let frame = match self.socket.read_frame() {
                Ok(f) => f,
                Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                    return Err(CanError::Timeout);
                }
                Err(e) => return Err(e.into()),
            };

            if start.elapsed() >= self.timeout {
                return Err(CanError::Timeout);
            }
            if is_reply(frame.data(), mode, pid) {
                return Ok(frame);
            }
        }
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
