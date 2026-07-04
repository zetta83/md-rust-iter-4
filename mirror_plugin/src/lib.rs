use image::{ImageBuffer, Rgba};
use serde::Deserialize;
use std::ffi::{CStr, c_char};
use std::panic;
use std::slice;

#[derive(Debug, Deserialize)]
struct Params {
    params: ParamsAttr,
}

#[derive(Debug, Deserialize)]
struct ParamsAttr {
    #[serde(default)]
    horizontal: bool,
    #[serde(default)]
    vertical: bool,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn process_image(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const c_char,
) {
    let result = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        // SAFETY: вызывающий гарантирует валидность [src, src+len) на время вызова.
        let data = unsafe { slice::from_raw_parts_mut(rgba_data, (width * height * 4) as usize) };
        let mut img: ImageBuffer<Rgba<u8>, &mut [u8]> =
            ImageBuffer::from_raw(width, height, data).unwrap();

        let params_str = unsafe { CStr::from_ptr(params) }.to_str().unwrap_or("");
        let params_yml = serde_yaml::from_str(params_str).unwrap_or_else(|_| Params {
            params: ParamsAttr {
                horizontal: false,
                vertical: false,
            },
        });

        if params_yml.params.horizontal {
            image::imageops::flip_horizontal_in_place(&mut img);
        } else if params_yml.params.vertical {
            image::imageops::flip_vertical_in_place(&mut img);
        }
    }));

    if result.is_err() {
        eprintln!("mirror_plugin: panic in process_image");
    }
}
