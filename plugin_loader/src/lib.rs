use libloading::{Library, Symbol};
use std::ffi::c_char;
use std::path::PathBuf;

pub struct Plugin {
    plugin: Library,
}

pub struct PluginInterface<'a> {
    pub process_image: Symbol<
        'a,
        unsafe extern "C" fn(width: u32, height: u32, rgba_data: *mut u8, params: *const c_char),
    >,
}

impl Plugin {
    pub fn new(filename: PathBuf) -> Result<Self, libloading::Error> {
        Ok(Self {
            // SAFETY: загрузка .dylib/.so из пути, предоставленного вызывающим;
            // отвечает за то, что библиотека экспортирует корректный ABI и не
            // выполняет опасных операций в своём конструкторе (DllMain / init-разделе).
            plugin: unsafe { Library::new(filename) }?,
        })
    }

    pub fn interface(&self) -> Result<PluginInterface<'_>, libloading::Error> {
        Ok(PluginInterface {
            // SAFETY: символ "process_image" должен существовать в загруженной
            // библиотеке и соответствовать сигнатуре
            // `unsafe extern "C" fn(u32, u32, *mut u8, *const c_char)`;
            // время жизни Symbol<'_> не превышает время жизни Plugin, что гарантирует
            // обращение к символу только пока библиотека остаётся загруженной.
            process_image: unsafe { self.plugin.get(b"process_image\0") }?,
        })
    }
}
