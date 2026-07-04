use std::ffi::c_char;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn process_image(width: u32, height: u32, rgba_data: *mut u8, params: *const c_char) {
    println!("call process_image for blur!");
}
