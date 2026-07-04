use libloading::{Library, Symbol};
use std::ffi::c_char;
use std::path::PathBuf;

pub struct Plugin {
    plugin: Library,
}

pub struct PluginInterface<'a> {
    pub process_image: Symbol<
        'a,
        extern "C" fn(width: u32, height: u32, rgba_data: *mut u8, params: *const c_char),
    >,
}

impl Plugin {
    pub fn new(filename: PathBuf) -> Result<Self, libloading::Error> {
        Ok(Self {
            plugin: unsafe { Library::new(filename) }?,
        })
    }

    pub fn interface(&self) -> Result<PluginInterface<'_>, libloading::Error> {
        Ok(PluginInterface {
            process_image: unsafe { self.plugin.get("process_image") }?,
        })
    }
}
