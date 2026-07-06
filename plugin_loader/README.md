# plugin-loader

Загружает `.dylib` / `.so` и резолвит символ `process_image` через `libloading`.

```rust
let plugin = Plugin::new(PathBuf::from("target/debug/libblur.dylib"))?;
let iface  = plugin.interface()?;
(iface.process_image)(width, height, rgba_data, params);
```

`PluginInterface` держит `Symbol<'_>` с временем жизни, привязанным к `Plugin`, — выгрузка библиотеки происходит автоматически при дропе.
