use std::{ffi::NulError, path::PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("input file not found: {0}")]
    InputFileNotFound(PathBuf),

    #[error("params file not found: {0}")]
    ParamsFileNotFound(PathBuf),

    #[error("plugin library not found: {0}")]
    PluginFileNotFound(PathBuf),

    #[error("invalid image buffer")]
    InvalidImageBuffer,

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    ImageError(#[from] image::ImageError),

    #[error(transparent)]
    LibLoadingError(#[from] libloading::Error),

    #[error(transparent)]
    CStringError(#[from] NulError),
}