use thiserror::Error;

use crate::reader::ReaderError;

mod addr_cache;
mod code_table;
mod decode;

#[derive(Error, Debug)]
pub enum N64Error {
    #[error(transparent)]
    ReaderError(#[from] ReaderError),
    #[error("invalid header")]
    InvalidHeader,
    #[error("feature not implemented: {0}")]
    NotImplemented(&'static str),
    #[error("invalid indicator")]
    InvalidWinIndicator,
    #[error("window size mismatch: expected {0} bytes, got {1}")]
    WindowSizeMismatch(usize, usize),
    #[error("window checksum mismatch: expected {0:x}, got {1:x}")]
    WindowsChecksumMismatch(u32, u32),
    #[error("leftover section data")]
    LeftoverSectionData,
    #[error("invalid addr: {0}")]
    InvalidAddr(u32),
}

pub fn decode_xdelta(source: &[u8], delta: &[u8]) -> Result<Vec<u8>, N64Error> {
    decode::decode(source, delta)
}
