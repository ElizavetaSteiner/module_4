use core::ffi;
use std::slice::from_raw_parts_mut;

use crate::errors::PluginError;

mod errors;
mod tests;

const PIXEL_SIZE: usize = 4;

#[derive(Debug, Default)]
struct Params {
    radius: u32,
    iterations: u8,
}

#[derive(Debug, Default)]
struct Pixel {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
    weight: f32,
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
    params: *const ffi::c_char,
) {
    let _ = process_image_inner(width, height, rgba_data, params);
}

fn process_image_inner(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const ffi::c_char,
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
    blur(width, height, pixels, params.radius, params.iterations);
    Ok(())
}

fn blur(
    width: usize,
    height: usize,
    pixels: &mut [u8],
    radius: u32,
    iterations: u8,
) {
    if radius == 0 || iterations == 0 { return; }
    let radius = radius as isize;
    for _ in 0..iterations {
        let source = pixels.to_vec();
        for y in 0..height {
            for x in 0..width {
                let new = pixel_weighted_blur(width, height, &source, radius, x, y);
                let i = (y * width + x) * PIXEL_SIZE;
                pixels[i] = (new.r / new.weight).round() as u8;
                pixels[i + 1] = (new.g / new.weight).round() as u8;
                pixels[i + 2] = (new.b / new.weight).round() as u8;
                pixels[i + 3] = (new.a / new.weight).round() as u8;
            }
        }
    }
}

fn pixel_weighted_blur(
    width: usize,
    height: usize,
    source: &[u8],
    radius: isize,
    x: usize,
    y: usize,
) -> Pixel {
    let mut pixel = Pixel::default();

    for dy in -radius..=radius {
        for dx in -radius..=radius {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx < 0 || ny < 0 || nx >= width as isize ||ny >= height as isize {
                continue;
            }
            let distance2 = (dx * dx + dy * dy) as f32;
            let weight = 1.0 / (distance2 + 1.0);

            // pixel's index
            let i = ((ny as usize) * width + (nx as usize)) * PIXEL_SIZE;
            pixel.r += source[i] as f32 * weight;
            pixel.g += source[i + 1] as f32 * weight;
            pixel.b += source[i + 2] as f32 * weight;
            pixel.a += source[i + 3] as f32 * weight;
            pixel.weight += weight;
        }
    }
    pixel
}

fn parse_params(params: *const ffi::c_char) -> Result<Params, PluginError> {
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
            "radius" => {
                result.radius = value.trim().parse()?;
            }
            "iterations" => {
                result.iterations = value.trim().parse()?;
            }
            _ => {}
        }
    }
    Ok(result)
}