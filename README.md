# Image FFI Project

Учебный проект: обработка PNG-изображений через динамически загружаемые плагины на Rust.

## 📋 Оглавление
- [Архитектура](#архитектура-проекта)
- [Сборка](#сборка)
- [Запуск](#запуск)
- [CLI-аргументы](#cli-аргументы)
- [Тестирование](#тестирование-плагинов)

## Архитектура проекта

```text
image_ffi_project/
│
├── Cargo.toml
├── image_processor/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── error.rs
│       └── plugin_loader.rs
├── mirror_plugin/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── error.rs
│       └── tests.rs
├── blur_plugin/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── error.rs
│       └── tests.rs
└── README.md
```

## Сборка

```bash
cargo build
```

Плагины собираются как динамические библиотеки (`cdylib`) и появляются в `target/debug/`

Например на Linux:
```
target/debug/libmirror_plugin.so
target/debug/libblur_plugin.so
```

## Запуск
```bash
cargo run -p image_processor -- process \
  --input input.png \
  --output output.png \
  --plugin mirror_plugin \
  --params params.txt
```

**По умолчанию плагины ищутся в `target/debug`**

Можно указать другую директорию:
```bash
cargo run -p image_processor -- process \
  -i input.png \
  -o images/output.png \
  --plugin blur_plugin \
  --params blur_params.txt \
  --plugin-path plugins/
```

## CLI-аргументы

| Аргумент | Описание |
| --- | --- |
| `-i`, `--input` | путь к исходному PNG |
| `-o`, `--output` | путь для сохранения результата |
| `--plugin` | имя плагина без расширения |
| `--params` | путь к текстовому файлу параметров |
| `--plugin-path` | директория с динамической библиотекой, по умолчанию `target/debug` |

## Тестирование плагинов
```bash
cargo test
```