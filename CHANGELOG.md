## Wave 9 — Apple + Google Material You Adaptive Studio UI
- Полностью переработан `web/index.html`: светлая/тёмная тема (авто + переключатель), стеклянная шапка, боковая панель на десктопе и плавающая нижняя навигация на мобильных, Bento KPI-карточки.
- Подключены все 13 WASM-функций (`convert_to_markdown`, `search_markdown`, `extract_tables_csv/json`, `pdf_page_count`, `pdf_inspect_metadata`, `pdf_strip_metadata`, `pdf_rotate_page`, `pdf_delete_pages`, `pdf_extract_pages`, `pdf_reorder_pages`, `get_pdf_presets`, `diff_texts`).
- Обновлён Android Jetpack Compose UI (`MainActivity.kt`): Material 3 Expressive + Dynamic Color (Android 12+), адаптивная сетка `GridCells.Adaptive(164.dp)`, Hero Bento-карточка и нижняя навигация.

# Changelog

## v0.5 (Волна 5 — аудит, исправления и новые функции)
- Исправлено: `ffi_android` теперь закрыт `#[cfg(not(target_arch = "wasm32"))]` и не попадает в WASM-сборку.
- Исправлено: в Android `PdfPageRendererBridge.kt` добавлен потолок `maxSidePx = 2400` для защиты от `OutOfMemoryError` на бюджетных смартфонах.
- Добавлено в `pdf_ops.rs`: `inspect_metadata` (с декодированием UTF-16BE) и `reorder_pages` (перестановка страниц).
- Добавлено в `doccore-cli`: команды `inspect-meta` и `reorder`.
- Добавлено в `doccore-wasm`: `pdf_inspect_metadata` и `pdf_reorder_pages`.
- Добавлены unit-тесты в `diff.rs` и `ocr_packs.rs` + хелперы `find_pack_by_id` и `is_checksum_ready`.

## v0.6 (Волна 6 — релизная гигиена, поиск и пресеты)
- Добавлен `.gitignore` (исключает `target/`, `jniLibs/`, `dist/`, `*.apk`, `*.keystore`).
- Исправлено: `delete_pages` в `pdf_ops.rs` теперь запрещает удаление всех страниц (защита от битого 0-страничного PDF) и мгновенно возвращает исходные байты при пустом списке.
- Добавлен модуль `doccore/src/presets.rs` (пресеты сжатия: `1 МБ`, `2 МБ`, `5 МБ Госуслуги`, `Архив`) с unit-тестом.
- Добавлен модуль `doccore/src/search.rs` (локальный UTF-8 поиск по документам без учёта регистра, включая кириллицу) с unit-тестом.
- Новые команды `search` и `presets` добавлены в `doccore-cli` и `doccore-wasm`.

## v0.7 (Волна 7 — глубокая сверка Rust-сигнатур с реальными исходниками vendor/)
- Исправлено 6 реальных ошибок компиляции, найденных при прямой сверке с `vendor/anydoc` и `vendor/pdf-inspector 1.27.2`:
  1. `doccore/src/lib.rs`: `anydoc::to_markdown_bytes` принимает `Option<anydoc::Format>`, а не `Option<&str>` — подключён `anydoc::Format::from_extension`.
  2. `doccore/src/android_renderer.rs`: исправлен вызов `RenderedPage::new` под точные 9 аргументов (`stride` + `PageTransform::from_corners` с инверсией оси Y между PDF и Android Bitmap).
  3. `doccore/src/android_renderer.rs` и `ocr_runner.rs`: тип `RenderOptions::dpi` исправлен с `u32` на `f32`.
  4. `doccore/src/ocr_runner.rs`: исправлена сигнатура `route_ocr_pages(mode, page_count, recommended, selected)`.
  5. `doccore/src/ocr_runner.rs`: исправлен порядок аргументов `run_ocr_pages(renderer, engine, pdf_bytes, pages, password, render_opts, ocr_opts)`.
  6. `doccore/src/ocr_runner.rs`: исправлен вызов `fuse_ocr_pages(&native.pages, &run, page_count, &OcrFusionOptions::default())` и выставлен `ModelDownloadPolicy::Offline`.

## v0.8 (Волна 8 — аудит WASM-сборки и автоматизация CI)
- Исправлено: в `doccore-wasm/Cargo.toml` отключён `wasm-opt = false` (обходит краш `wasm-pack` на bulk-memory инструкциях Rust 1.95+, подтверждено по `vendor/pdf-inspector/wasm/Cargo.toml`).
- Исправлено: в `doccore/Cargo.toml` разделены зависимости `wasm32` vs `not(wasm32)` и включён `lopdf` с `features = ["wasm_js"]` для браузера.
- Добавлен `console_error_panic_hook` в `doccore-wasm` для читаемых ошибок в консоли браузера.
- Добавлен скрипт `patches/apply_patches.py`, который сам применяет патчи к `vendor/` прямо в GitHub Actions, плюс `Swatinem/rust-cache@v2` для ускорения повторных сборок.
