use kohaku_tornadocash::NoteError;
use rand::rngs::SysError;

use crate::types::HexError;

/// An error returned by an exported function.
///
/// Each variant carries the message of the error it was converted from.
#[derive(Debug, thiserror::Error, uniffi::Error)]
#[non_exhaustive]
pub enum TornadoError {
    #[error("{message}")]
    InvalidInput { message: String },

    #[error("{message}")]
    Note { message: String },

    #[error("{message}")]
    Rng { message: String },
}

impl From<HexError> for TornadoError {
    fn from(error: HexError) -> Self {
        Self::InvalidInput {
            message: error.to_string(),
        }
    }
}

impl From<NoteError> for TornadoError {
    fn from(error: NoteError) -> Self {
        Self::Note {
            message: error.to_string(),
        }
    }
}

impl From<SysError> for TornadoError {
    fn from(error: SysError) -> Self {
        Self::Rng {
            message: error.to_string(),
        }
    }
}
