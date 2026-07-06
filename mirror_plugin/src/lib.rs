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

/// # Safety
///
/// Вызывающий обязан гарантировать:
/// - `rgba_data` ненулевой, указывает на непрерывный буфер ровно
///   `width * height * 4` байт, доступный на чтение и запись; никаких других
///   ссылок на эту память не существует на всё время вызова.
/// - `params` ненулевой, указывает на валидную null-терминированную строку,
///   действительную как минимум до возврата из функции.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn process_image(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const c_char,
) {
    let result = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        // SAFETY: вызывающий гарантирует, что `rgba_data` ненулевой, указывает на
        // непрерывный буфер ровно `width * height * 4` байт, доступный на чтение
        // и запись, и что других ссылок на эту память не существует на всё время
        // выполнения замыкания. `u8` не имеет недопустимых битовых паттернов.
        let data = unsafe { slice::from_raw_parts_mut(rgba_data, (width * height * 4) as usize) };
        let mut img: ImageBuffer<Rgba<u8>, &mut [u8]> =
            ImageBuffer::from_raw(width, height, data).unwrap();

        // SAFETY: вызывающий гарантирует, что `params` ненулевой и указывает на
        // валидную null-терминированную строку в байтах UTF-8, которая остаётся
        // действительной как минимум до конца вызова `to_str()`.
        let params_str = unsafe { CStr::from_ptr(params) }.to_str().unwrap_or("");
        let params_yml = serde_yaml::from_str(params_str).unwrap_or(Params {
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

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    fn call(width: u32, height: u32, data: &mut Vec<u8>, params: &str) {
        let c = CString::new(params).unwrap();
        unsafe { super::process_image(width, height, data.as_mut_ptr(), c.as_ptr()) };
    }

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const GRN: [u8; 4] = [0, 255, 0, 255];
    const YEL: [u8; 4] = [255, 255, 0, 255];

    #[test]
    fn test_horizontal_flip() {
        let mut data: Vec<u8> = RED.iter().chain(BLUE.iter()).copied().collect();
        call(2, 1, &mut data, "params:\n  horizontal: true\n");
        assert_eq!(&data[0..4], &BLUE);
        assert_eq!(&data[4..8], &RED);
    }

    #[test]
    fn test_vertical_flip() {
        let mut data: Vec<u8> = RED.iter().chain(BLUE.iter()).copied().collect();
        call(1, 2, &mut data, "params:\n  vertical: true\n");
        assert_eq!(&data[0..4], &BLUE);
        assert_eq!(&data[4..8], &RED);
    }

    #[test]
    fn test_both_false_no_change() {
        let mut data: Vec<u8> = [RED, BLUE, GRN, YEL].iter().flatten().copied().collect();
        let original = data.clone();
        call(
            2,
            2,
            &mut data,
            "params:\n  horizontal: false\n  vertical: false\n",
        );
        assert_eq!(data, original);
    }

    #[test]
    fn test_missing_keys_default_no_flip() {
        let mut data: Vec<u8> = RED.iter().chain(BLUE.iter()).copied().collect();
        let original = data.clone();
        call(2, 1, &mut data, "params: {}\n");
        assert_eq!(data, original);
    }

    #[test]
    fn test_empty_string_fallback_no_flip() {
        let mut data: Vec<u8> = RED.iter().chain(BLUE.iter()).copied().collect();
        let original = data.clone();
        call(2, 1, &mut data, "");
        assert_eq!(data, original);
    }

    #[test]
    fn test_unknown_keys_ignored_known_key_applied() {
        let mut data: Vec<u8> = RED.iter().chain(BLUE.iter()).copied().collect();
        call(
            2,
            1,
            &mut data,
            "params:\n  horizontal: true\n  unknown_key: hello\n",
        );
        assert_eq!(&data[0..4], &BLUE);
        assert_eq!(&data[4..8], &RED);
    }

    #[test]
    fn test_non_boolean_value_fallback_no_flip() {
        let mut data: Vec<u8> = RED.iter().chain(BLUE.iter()).copied().collect();
        let original = data.clone();
        call(2, 1, &mut data, "params:\n  horizontal: 42\n");
        assert_eq!(data, original);
    }

    #[test]
    fn test_horizontal_flip_2x2() {
        let mut data: Vec<u8> = [RED, BLUE, GRN, YEL].iter().flatten().copied().collect();
        call(2, 2, &mut data, "params:\n  horizontal: true\n");
        assert_eq!(&data[0..4], &BLUE);
        assert_eq!(&data[4..8], &RED);
        assert_eq!(&data[8..12], &YEL);
        assert_eq!(&data[12..16], &GRN);
    }

    #[test]
    fn test_vertical_flip_2x2() {
        let mut data: Vec<u8> = [RED, BLUE, GRN, YEL].iter().flatten().copied().collect();
        call(2, 2, &mut data, "params:\n  vertical: true\n");
        assert_eq!(&data[0..4], &GRN);
        assert_eq!(&data[4..8], &YEL);
        assert_eq!(&data[8..12], &RED);
        assert_eq!(&data[12..16], &BLUE);
    }

    #[test]
    fn test_both_flags_only_horizontal_applied_2x2() {
        let mut data: Vec<u8> = [RED, BLUE, GRN, YEL].iter().flatten().copied().collect();
        call(
            2,
            2,
            &mut data,
            "params:\n  horizontal: true\n  vertical: true\n",
        );
        assert_eq!(&data[0..4], &BLUE);
        assert_eq!(&data[4..8], &RED);
        assert_eq!(&data[8..12], &YEL);
        assert_eq!(&data[12..16], &GRN);
    }
}
