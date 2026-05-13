use core::ffi;
use std::path::Path;

use libloading::{Library, Symbol, library_filename};

use crate::error::AppError;

pub struct PluginInterface<'a> {
    pub process_image: Symbol<'a, extern "C" fn(
        width: u32,
        height: u32,
        rgba_data: *mut u8,
        params: *const ffi::c_char,
    )>,
}

pub struct Plugin {
    plugin: Library,
}

impl Plugin {
    pub fn new(plugin_dir: &Path, plugin_name: &str) -> Result<Self, AppError> {
        let path = plugin_dir.join(library_filename(plugin_name));
        if !path.exists() {
            return Err(AppError::PluginFileNotFound(path));
        }
        Ok(Self {
            plugin: unsafe { Library::new(path) }?,
        })
    }

    pub fn interface(&self) -> Result<PluginInterface<'_>, AppError> {
        Ok(PluginInterface {
            process_image: unsafe { self.plugin.get("process_image") }?,
        })
    }
}