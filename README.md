# image-processor

CLI для обработки изображений через плагины. Плагины — динамические библиотеки (`.dylib` / `.so`), загружаемые в рантайме.

## Крейты

| Крейт | Тип | Назначение |
|---|---|---|
| `image-processor` | bin | CLI, загружает плагин и вызывает его |
| `plugin-loader` | lib | обёртка над `libloading`, резолвит символ `process_image` |
| `blur` | cdylib | box blur с параметрами `radius` и `iterations` |
| `mirror` | cdylib | отражение по горизонтали / вертикали |

## Сборка и запуск

```sh
# собрать всё
cargo build

# запустить
cargo run -p image-processor -- \
  -i input.png -o output.png \
  -p blur --params params/blur.yaml

# тесты
cargo test
```

## Плагины

Каждый плагин экспортирует один символ:

```rust
pub unsafe extern "C" fn process_image(
    width: u32, height: u32,
    rgba_data: *mut u8,
    params: *const c_char,
)
```

Параметры передаются YAML-файлом через `--params`. Если файл не распарсился — применяются значения по умолчанию.
