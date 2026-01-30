use thiserror::Error;

/// A [`Result`] wrapper type for [`Error`].
pub type Result<T> = std::result::Result<T, Error>;

/// Custom error type for the OSC Zeevonk client.
#[derive(Debug, Error)]
pub enum Error {
    /// An IO error occurred.
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// An error occurred in the Zeevonk client.
    #[error("Zeevonk client error: {0}")]
    ZeevonkClient(#[from] zeevonk::client::Error),

    /// An error occurred in the Zeevonk library.
    #[error("Zeevonk error: {0}")]
    Zeevonk(#[from] zeevonk::Error),

    /// An error occurred while handling OSC messages.
    #[error("OSC error: {0}")]
    Osc(#[from] rosc::OscError),

    /// The OSC address is not a valid identifier.
    #[error("OSC address is not a valid identifier")]
    InvalidIdentifier,

    /// The trigger channel closed unexpectedly.
    #[error("Trigger channel closed unexpectedly")]
    TriggerChannelClosed,
}
