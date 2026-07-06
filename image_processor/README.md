# image-processor

```sh
cargo run -p image-processor -- -i input.png -o output.png -p <plugin> --params <file.yaml>
```

## Аргументы

| Флаг | Описание |
|---|---|
| `-i` / `--input` | входное изображение |
| `-o` / `--output` | куда сохранить результат |
| `-p` / `--plugin` | имя плагина без префикса и расширения (`blur`, `mirror`) |
| `--params` | YAML-файл с параметрами плагина |
| `--plugin-path` | директория с `.dylib` / `.so` (по умолчанию `target/debug`) |

## Примеры

```sh
cargo run -p image-processor -- -i input.png -o output.png -p blur   --params params/blur.yaml
cargo run -p image-processor -- -i input.png -o output.png -p mirror --params params/mirror.yaml
```
