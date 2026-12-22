use crate::standard_pids::mode01::PidError;

#[derive(Debug)]
pub enum CanError {
    Io(std::io::Error),
    Timeout,
    InvalidFrame,
    Pid(PidError),
    BadSequence,
}

impl From<std::io::Error> for CanError {
    fn from(value: std::io::Error) -> Self {
        CanError::Io(value)
    }
}

impl From<PidError> for CanError {
    fn from(value: PidError) -> Self {
        CanError::Pid(value)
    }
}
