use core::ffi::{self, c_char};
use std::{panic, slice::from_raw_parts_mut};

use crate::errors::PluginError;

mod errors;
mod tests;

const PIXEL_SIZE: usize = 4;

#[derive(Debug, Default)]
struct Params {
    horizontal: bool,
    vertical: bool,
}

/// Processes an RGBA image buffer in place.
///
/// # Safety
///
/// The caller must guarantee that:
///
/// - `rgba_data` points to a valid writable buffer of at least
///   `width * height * 4` bytes;
/// - the buffer contains pixels in RGBA format;
/// - `params` points to a valid null-terminated C string;
/// - both pointers remain valid for the duration of the call;
/// - no other mutable references to the same buffer exist during this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn process_image(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const c_char,
) {
    let _ = panic::catch_unwind(|| {
        let _ = process_image_inner(width, height, rgba_data, params);
    });
}

fn process_image_inner(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const c_char,
) -> Result<(), PluginError> {
    if rgba_data.is_null() {
        return Err(PluginError::NullData);
    }
    let params = parse_params(params)?;

    let width = width as usize;
    let height = height as usize; 
    let len = width * height * PIXEL_SIZE;

    // SAFETY:
    // `rgba_data` is checked for null above.
    // The host guarantees that the buffer contains width * height * 4 bytes
    // and remains valid for the duration of this call.
    let pixels = unsafe { from_raw_parts_mut(rgba_data, len) };

    if params.horizontal {
        flip_horizontal(width, height, pixels);
    }
    if params.vertical {
        flip_vertical(width, height, pixels);
    }
    Ok(())
}

fn flip_vertical(width: usize, height: usize, pixels: &mut [u8]) {
    let stride = width * PIXEL_SIZE;
    for y in 0..height {
        let row_start = y * stride;
        for x in 0..width / 2 {
            let left = row_start + x * PIXEL_SIZE;
            let right = row_start + (width - 1 - x) * PIXEL_SIZE;

            for i in 0..PIXEL_SIZE {
                pixels.swap(left + i, right + i);
            }
        }
    }
}

fn flip_horizontal(width: usize, height: usize, pixels: &mut [u8]) {
    let stride = width * PIXEL_SIZE;
    for y in 0..height / 2 {
        let top = y * stride;
        let bottom = (height - 1 - y) * stride;
        for i in 0..stride {
            pixels.swap(top + i, bottom + i);
        }
    }
}

fn parse_params(params: *const c_char) -> Result<Params, PluginError> {
    if params.is_null() {
        return Err(PluginError::NullParams);
    }

    // SAFETY:
    // `params` is checked for null above.
    // The host guarantees that params points to a
    // valid null-terminated C string for the duration of this call.
    let params = unsafe { ffi::CStr::from_ptr(params) };

    let params = params.to_str().map_err(|_| PluginError::InvalidUtf8)?;
    let mut result = Params::default();

    for line in params.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }

        let mut split_symbol = ':';
        if line.contains('=') { split_symbol = '='; }
        let Some((key, value)) = line.split_once(split_symbol) else {
            continue;
        };

        match key.trim() {
            "horizontal" => {
                result.horizontal = value.trim().eq_ignore_ascii_case("true");
            }
            "vertical" => {
                result.vertical = value.trim().eq_ignore_ascii_case("true");
            }
            _ => {}
        }
    }
    Ok(result)
}
