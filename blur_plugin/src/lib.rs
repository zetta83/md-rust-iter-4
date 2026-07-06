use serde::Deserialize;
use std::ffi::{CStr, c_char};
use std::{panic, slice};

#[derive(Debug, Deserialize)]
struct Params {
    params: ParamsAttr,
}

#[derive(Debug, Deserialize)]
struct ParamsAttr {
    #[serde(default)]
    radius: usize,
    #[serde(default)]
    iterations: usize,
}

fn box_blur(data: &mut [u8], width: usize, height: usize, radius: usize) {
    if radius == 0 {
        return;
    }
    let src = data.to_vec();

    for y in 0..height {
        for x in 0..width {
            let x0 = x.saturating_sub(radius);
            let x1 = (x + radius).min(width - 1);
            let y0 = y.saturating_sub(radius);
            let y1 = (y + radius).min(height - 1);

            let count = ((x1 - x0 + 1) * (y1 - y0 + 1)) as u64;
            let mut sum = [0u64; 4];

            for py in y0..=y1 {
                for px in x0..=x1 {
                    let i = (py * width + px) * 4;
                    sum[0] += src[i] as u64;
                    sum[1] += src[i + 1] as u64;
                    sum[2] += src[i + 2] as u64;
                    sum[3] += src[i + 3] as u64;
                }
            }

            let i = (y * width + x) * 4;
            data[i] = (sum[0] / count) as u8;
            data[i + 1] = (sum[1] / count) as u8;
            data[i + 2] = (sum[2] / count) as u8;
            data[i + 3] = (sum[3] / count) as u8;
        }
    }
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

        // SAFETY: вызывающий гарантирует, что `params` ненулевой и указывает на
        // валидную null-терминированную строку в байтах UTF-8, которая остаётся
        // действительной как минимум до конца вызова `to_str()`.
        let params_str = unsafe { CStr::from_ptr(params) }.to_str().unwrap_or("");
        let parsed = serde_yaml::from_str(params_str).unwrap_or(Params {
            params: ParamsAttr {
                radius: 1,
                iterations: 1,
            },
        });

        let radius = parsed.params.radius;
        let iterations = parsed.params.iterations.max(1);

        for _ in 0..iterations {
            box_blur(data, width as usize, height as usize, radius);
        }
    }));

    if result.is_err() {
        eprintln!("blur_plugin: panic in process_image");
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::CString;

    fn call(width: u32, height: u32, data: &mut Vec<u8>, params: &str) {
        let c = CString::new(params).unwrap();
        unsafe { super::process_image(width, height, data.as_mut_ptr(), c.as_ptr()) };
    }

    #[test]
    fn test_box_blur_radius_zero_is_noop() {
        let mut data = vec![10u8, 20, 30, 255, 40, 50, 60, 255, 70, 80, 90, 255];
        let original = data.clone();
        super::box_blur(&mut data, 3, 1, 0);
        assert_eq!(data, original);
    }

    #[test]
    fn test_box_blur_uniform_image_unchanged() {
        let pixel = [120u8, 180, 60, 255];
        let mut data: Vec<u8> = (0..9).flat_map(|_| pixel).collect();
        let original = data.clone();
        super::box_blur(&mut data, 3, 3, 1);
        assert_eq!(data, original);
    }

    #[test]
    fn test_box_blur_center_pixel_averaging() {
        let mut data = vec![0u8, 0, 0, 255, 255, 255, 255, 255, 0, 0, 0, 255];
        super::box_blur(&mut data, 3, 1, 1);
        assert_eq!(data[0], 127);
        assert_eq!(data[4], 85);
        assert_eq!(data[8], 127);
    }

    #[test]
    fn test_valid_params_applied() {
        let mut data = vec![0u8, 0, 0, 255, 255, 255, 255, 255, 0, 0, 0, 255];
        call(3, 1, &mut data, "params:\n  radius: 1\n  iterations: 1\n");
        assert_eq!(data[0], 127);
        assert_eq!(data[4], 85);
        assert_eq!(data[8], 127);
    }

    #[test]
    fn test_missing_keys_default_to_zero_radius() {
        let mut data = vec![0u8, 0, 0, 255, 255, 255, 255, 255, 0, 0, 0, 255];
        let original = data.clone();
        call(3, 1, &mut data, "params: {}\n");
        assert_eq!(data, original);
    }

    #[test]
    fn test_empty_string_uses_fallback() {
        let pixel = [80u8, 160, 240, 255];
        let mut data: Vec<u8> = (0..9).flat_map(|_| pixel).collect();
        let original = data.clone();
        call(3, 3, &mut data, "");
        assert_eq!(data, original);
    }

    #[test]
    fn test_unknown_keys_ignored_known_key_applied() {
        let mut data = vec![0u8, 0, 0, 255, 255, 255, 255, 255, 0, 0, 0, 255];
        call(
            3,
            1,
            &mut data,
            "params:\n  radius: 1\n  iterations: 1\n  bogus: 99\n",
        );
        assert_eq!(data[0], 127);
        assert_eq!(data[4], 85);
        assert_eq!(data[8], 127);
    }

    #[test]
    fn test_non_numeric_radius_uses_fallback() {
        let pixel = [90u8, 90, 90, 255];
        let mut data: Vec<u8> = (0..9).flat_map(|_| pixel).collect();
        let original = data.clone();
        call(
            3,
            3,
            &mut data,
            "params:\n  radius: not_a_number\n  iterations: 1\n",
        );
        assert_eq!(data, original);
    }

    #[test]
    fn test_monotone_buffer_unchanged() {
        let pixel = [200u8, 150, 100, 255];
        let mut data: Vec<u8> = (0..9).flat_map(|_| pixel).collect();
        let original = data.clone();
        call(3, 3, &mut data, "params:\n  radius: 2\n  iterations: 3\n");
        assert_eq!(data, original);
    }

    #[test]
    fn test_single_bright_center_pixel_spreads_to_neighbors() {
        let mut data: Vec<u8> = vec![
            0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255, 255, 0, 0, 0,
            255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255,
        ];
        super::box_blur(&mut data, 3, 3, 1);

        assert_eq!(data[0], 63); // (0,0)
        assert_eq!(data[8], 63); // (2,0)
        assert_eq!(data[24], 63); // (0,2)
        assert_eq!(data[32], 63); // (2,2)
        assert_eq!(data[4], 42); // (1,0)
        assert_eq!(data[12], 42); // (0,1)
        assert_eq!(data[20], 42); // (2,1)
        assert_eq!(data[28], 42); // (1,2)
        assert_eq!(data[16], 28); // (1,1)
    }
}
