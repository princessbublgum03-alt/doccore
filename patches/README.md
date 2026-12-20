# Точечные патчи для vendor/

Положи распакованные репозитории в:
- `vendor/pdf-inspector/` (версия 1.27.2 — API полностью проверен и совместим с `anydoc`)
- `vendor/anydoc/` (версия 0.2.5)

## 1. `vendor/pdf-inspector/src/vision/oar.rs`
Защита от OOM на смартфонах:
- В `fn pipeline_concurrency() -> usize`: под `#[cfg(target_os = "android")]` вернуть `1`.
- `DETECTION_LIMIT_ESCALATED`: под Android снизить `2560` -> `1600`.

## 2. `vendor/anydoc/src/package/limits.rs`
Мобильные и браузерные лимиты памяти:
- `MAX_ENTRY_BYTES = 32 * 1024 * 1024`
- `MAX_TOTAL_BYTES = 96 * 1024 * 1024`
- `MAX_ASSET_TOTAL_BYTES = 32 * 1024 * 1024`
- `MAX_GRID_SLOTS = 500_000`
- `MAX_XML_NODES = 500_000`
