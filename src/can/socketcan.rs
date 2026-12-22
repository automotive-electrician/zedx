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

// 0x7FF: 11111111111, Disable 29 bit frame, Disable RTR
const RESPONSE_MASK: u32 = 0x7FF | 0x8000_0000 | 0x4000_0000;

const REQUEST_ID: StandardId = match StandardId::new(0x7DF) {
    Some(id) => id,
    None => panic!("Invalid request id"),
};

// Flow Control به آدرس فیزیکی ECU می‌رود، نه 0x7DF
const FLOW_CONTROL_ID: StandardId = match StandardId::new(0x7E0) {
    Some(id) => id,
    None => panic!("Invalid flow control id"),
};

// Continue To Send، بدون محدودیت بلوک، STmin = 0
const FLOW_CONTROL: [u8; 8] = [0x30, 0, 0, 0, 0, 0, 0, 0];

const NEGATIVE_SID: u8 = 0x7F;
const POSITIVE_OFFSET: u8 = 0x40;
const RESPONSE_PENDING: u8 = 0x78;
const PENDING_TIMEOUT: Duration = Duration::from_secs(5);
const CONSECUTIVE_TIMEOUT: Duration = Duration::from_secs(1);

pub struct CanBus {
    socket: CanSocket,
    timeout: Duration,
    // payload آخرین پاسخ؛ برای هر درخواست دوباره استفاده می‌شود
    rx: Vec<u8>,
}

impl CanBus {
    pub fn open(interface: &str, timeout: Duration) -> Result<Self, CanError> {
        let socket = CanSocket::open(interface)?;
        socket.set_filters(&[CanFilter::new(RESPONSE_ID, RESPONSE_MASK)])?;
        Ok(Self {
            socket,
            timeout,
            rx: Vec::with_capacity(64),
        })
    }

    fn send(&mut self, id: StandardId, data: &[u8]) -> Result<(), CanError> {
        let frame = CanFrame::new(id, data).ok_or(CanError::InvalidFrame)?;
        self.socket.write_frame(&frame)?;
        Ok(())
    }

    fn drain(&mut self) -> Result<(), CanError> {
        self.socket.set_nonblocking(true)?;
        while self.socket.read_frame().is_ok() {}

        self.socket.set_nonblocking(false)?;
        Ok(())
    }

    fn read_before(&mut self, deadline: Instant) -> Result<CanFrame, CanError> {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(CanError::Timeout);
        }

        self.socket.set_read_timeout(remaining)?;

        match self.socket.read_frame() {
            Ok(frame) => Ok(frame),
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                Err(CanError::Timeout)
            }
            Err(error) => Err(error.into()),
        }
    }

    /// payload کامل پاسخ را در self.rx می‌گذارد
    fn read_response(&mut self, request: &[u8]) -> Result<(), CanError> {
        let mut deadline = Instant::now() + self.timeout;

        loop {
            let frame = self.read_before(deadline)?;
            let data = frame.data();

            match data.first().map(|pci| pci >> 4) {
                // Single Frame
                Some(0) => {
                    let len = usize::from(data[0] & 0x0F);
                    let Some(payload) = data.get(1..1 + len) else {
                        continue;
                    };
                    if !is_reply(payload, request) {
                        continue;
                    }
                    if is_pending(payload) {
                        deadline = Instant::now() + PENDING_TIMEOUT;
                        continue;
                    }

                    self.rx.clear();
                    self.rx.extend_from_slice(payload);
                    return Ok(());
                }
                // First Frame
                Some(1) if data.len() == 8 => {
                    let total = usize::from(data[0] & 0x0F) << 8 | usize::from(data[1]);
                    if total < 8 || !is_reply(&data[2..], request) {
                        continue;
                    }

                    self.rx.clear();
                    self.rx.extend_from_slice(&data[2..]);
                    return self.read_consecutive(total);
                }
                _ => {}
            }
        }
    }

    fn read_consecutive(&mut self, total: usize) -> Result<(), CanError> {
        self.send(FLOW_CONTROL_ID, &FLOW_CONTROL)?;
        let mut sequence = 1;

        while self.rx.len() < total {
            let frame = self.read_before(Instant::now() + CONSECUTIVE_TIMEOUT)?;
            let data = frame.data();

            if data.first().map(|pci| pci >> 4) != Some(2) {
                continue;
            }
            if data[0] & 0x0F != sequence {
                return Err(CanError::BadSequence);
            }

            // padding فریم آخر دور ریخته می‌شود
            let count = (total - self.rx.len()).min(data.len() - 1);
            self.rx.extend_from_slice(&data[1..1 + count]);
            sequence = (sequence + 1) & 0x0F;
        }
        Ok(())
    }

    /// برای هر سرویسی: request یعنی SID و بعد شناسه، مثلاً [0x22, 0xF1, 0x90].
    /// payload کامل پاسخ را برمی‌گرداند.
    pub fn request(&mut self, request: &[u8]) -> Result<&[u8], CanError> {
        let frame = build_request(request)?;
        self.drain()?;
        self.send(REQUEST_ID, &frame)?;
        self.read_response(request)?;
        Ok(&self.rx)
    }

    /// Mode 01
    pub fn query<PID: Pid>(&mut self) -> Result<PidValue, CanError> {
        let payload = self.request(&[PID::MODE, PID::PID])?;
        Ok(PID::process(payload)?)
    }
}

#[inline]
fn is_reply(payload: &[u8], request: &[u8]) -> bool {
    let Some((&sid, id)) = request.split_first() else {
        return false;
    };
    match payload {
        [NEGATIVE_SID, rejected, ..] => *rejected == sid,
        [reply, rest @ ..] => *reply == sid.wrapping_add(POSITIVE_OFFSET) && rest.starts_with(id),
        _ => false,
    }
}

#[inline]
fn is_pending(payload: &[u8]) -> bool {
    matches!(payload, [NEGATIVE_SID, _, RESPONSE_PENDING, ..])
}

#[inline]
fn build_request(request: &[u8]) -> Result<[u8; 8], CanError> {
    // درخواست فقط Single Frame است: ۱ تا ۷ بایت
    if request.is_empty() || request.len() > 7 {
        return Err(CanError::InvalidFrame);
    }
    let mut frame = [0; 8];
    frame[0] = request.len() as u8;
    frame[1..=request.len()].copy_from_slice(request);
    Ok(frame)
}
