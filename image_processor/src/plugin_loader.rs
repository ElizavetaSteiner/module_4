use core::ffi;
use std::path::Path;

use libloading::{Library, library_filename};

use crate::error::AppError;

/// Processes an RGBA image buffer in place through the plugin API.
///
/// # Safety
///
/// The caller must guarantee that:
///
/// - `rgba_data` points to a valid writable buffer containing
///   at least `width * height * 4` bytes;
/// - the buffer is exclusively borrowed for the duration of the call;
/// - `params` points to a valid null-terminated C string;
/// - both pointers remain valid for the entire duration of the call;
/// - the plugin does not access the pointers after returning;
/// - width and height correctly describe the image dimensions.
///
/// The buffer is expected to contain pixels in RGBA format:
///
/// ```text
/// R G B A R G B A ...
/// ```
pub type ProcessImageFn = unsafe extern "C" fn(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const ffi::c_char,
);

pub struct LoadedPlugin {
    _library: Library,
    pub process_image: ProcessImageFn,
}

impl LoadedPlugin {
    pub fn new(plugin_dir: &Path, plugin_name: &str) -> Result<Self, AppError> {
        let path = plugin_dir.join(library_filename(plugin_name));
        if !path.exists() {
            return Err(AppError::PluginFileNotFound(path));
        }

        // SAFETY:
        // The library path points to a valid dynamic library file.
        // The library is kept alive inside LoadedPlugin for the entire
        // lifetime of the loaded function pointer.
        let lib = unsafe { Library::new(path) }?;

        // SAFETY:
        // The plugin contract requires the library to export
        // a function named `process_image` with the exact ProcessImageFn signature.
        let process_image = unsafe {
            *lib.get::<ProcessImageFn>("process_image")?
        };

        Ok(Self { _library: lib, process_image })
    }
}