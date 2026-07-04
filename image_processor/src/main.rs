use clap::Parser;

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
    /// Путь к текстовому файлу с параметрами обработки
    #[arg(long, short)]
    params: String,
    /// Путь к директории, где находится плагин (по умолчанию target/debug
    #[arg(long, default_value = "target/debug")]
    plugin_path: Option<String>,
}

fn main() {
    println!("Hello, world!");
}
