use std::num::ParseIntError;

#[derive(Debug, thiserror::Error)]
pub enum PluginError {
    #[error("rgba_data pointer is null")]
    NullData,
    #[error("params pointer is null")]
    NullParams,
    #[error("params are not valid UTF-8")]
    InvalidUtf8,
    #[error(transparent)]
    Io(#[from] ParseIntError),
}