use anyhow::{Context, Result};
use clap::Parser;
use plugin_loader::Plugin;
use std::ffi::CString;
use std::fs;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "image_processor", about, version)]
struct Cli {
    /// Путь к исходному изображению
    #[arg(long, short)]
    input: String,
    /// Путь, по которому будет сохранено обработанное изображение
    #[arg(long, short)]
    output: String,
    /// Имя плагина (динамической библиотеки) без префикса и расширения (например, `mirror`)
    #[arg(long, short)]
    plugin: String,
    /// Путь к YAML-файлу с параметрами обработки
    #[arg(long)]
    params: String,
    /// Путь к директории, где находится плагин (по умолчанию target/debug)
    #[arg(long, default_value = "target/debug")]
    plugin_path: String,
}

fn get_plugin_path(plugin_path: &str, plugin_name: &str) -> PathBuf {
    #[cfg(target_os = "macos")]
    let filename = format!("lib{}.dylib", plugin_name);
    #[cfg(target_os = "linux")]
    let filename = format!("lib{}.so", plugin_name);
    #[cfg(target_os = "windows")]
    let filename = format!("{}.dll", plugin_name);

    PathBuf::from(plugin_path).join(filename)
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let input_path = cli.input.as_str();
    let output_path = cli.output.as_str();
    let plugin_name = cli.plugin.as_str();
    let plugin_path = cli.plugin_path;

    let image_f = image::open(input_path)
        .with_context(|| format!("не удалось открыть входное изображение '{input_path}'"))?;
    let mut image_vec = image_f.to_rgba8();
    let (width, height) = image_vec.dimensions();

    let full_path = get_plugin_path(&plugin_path, plugin_name);
    let plugin = Plugin::new(full_path.clone())
        .with_context(|| format!("не удалось загрузить плагин '{}'", full_path.display()))?;
    let iface = plugin
        .interface()
        .with_context(|| format!("символ `process_image` не найден в плагине '{plugin_name}'"))?;

    let params_str = fs::read_to_string(&cli.params)
        .with_context(|| format!("не удалось прочитать файл параметров '{}'", cli.params))?;
    let params_cstr = CString::new(params_str)
        .context("файл параметров содержит нулевой байт, недопустимый в C-строке")?;

    // SAFETY: rgba_data указывает на непрерывный буфер width*height*4 байт,
    // принадлежащий image_vec, который живёт до конца функции; params_cstr —
    // валидная null-терминированная C-строка, действительная на всё время вызова.
    unsafe {
        (iface.process_image)(width, height, image_vec.as_mut_ptr(), params_cstr.as_ptr());
    }

    image_vec
        .save(output_path)
        .with_context(|| format!("не удалось сохранить результат в '{output_path}'"))?;

    Ok(())
}
