# doccore v0.3 — Open Source (MIT)

Единый Rust-workspace под **4 платформы** без своего сервера:
- **Linux / Windows** (`doccore-cli`: `convert`, `to-csv`, `to-json`, `diff`, `strip-meta`, `merge`, `split`, `rotate`, `packs`)
- **Android** (`doccore` → `libdoccore.so` под `arm64-v8a` / `armeabi-v7a`, адаптер `AndroidPdfRenderer`, `OarOcrEngine` с докачкой языковых пакетов)
- **Web (браузер)** (`doccore-wasm` + готовый `web/index.html` с drag-and-drop, экспортом таблиц в CSV с UTF-8 BOM для русского Excel, очисткой метаданных и поворотом PDF)

## Что проверено
- `anydoc/src/formats/pdf.rs` на 100% совместим по API с `pdf-inspector 1.27.2`.
- В `doccore/src/table_export.rs` добавлен unit-тест кириллической таблицы → CSV с UTF-8 BOM.
