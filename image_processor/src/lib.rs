use std::{ffi::CString, fs, path::Path};

use image::{ImageBuffer, ImageReader, Rgba};

use crate::error::AppError;

pub mod error;
pub mod plugin_loader;

#[derive(Debug)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>
}

impl Image {
    pub fn new(path: &Path) -> Result<Self, AppError> {
        if !path.exists() {
            return  Err(AppError::InputFileNotFound(path.to_path_buf()));
        }
        let img = ImageReader::open(path)?.decode()?;
        let rgba = img.to_rgba8();

        let width = rgba.width();
        let height = rgba.height();
        let pixels = rgba.into_raw();

        Ok(Self { width, height, pixels })
    }

    pub fn save(&self, path: &Path) -> Result<(), AppError> {
        let img = ImageBuffer::<Rgba<u8>, Vec<u8>>::from_raw(
            self.width,
            self.height,
            self.pixels.clone(),
        ).ok_or(AppError::InvalidImageBuffer)?;

        img.save(path)?;
        Ok(())
    }
}

pub fn read_params(path: &Path) -> Result<CString, AppError> {
    if !path.exists() {
        return Err(AppError::ParamsFileNotFound(path.to_path_buf()));
    }

    let text = fs::read_to_string(path)?;
    let params = CString::new(text)?;

    Ok(params)
}