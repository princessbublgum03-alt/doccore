# android-app — Kotlin + Jetpack Compose + RuStore

Тонкая Android-оболочка поверх `libdoccore.so` (Rust).

## Что уже заложено
- `app/build.gradle.kts` — `CameraX`, `Jetpack Compose (Material 3)`, `Yandex Mobile Ads SDK (РСЯ)` (подключается после публикации первой бесплатной версии в RuStore).
- `app/src/main/java/ru/doccore/app/PdfPageRendererBridge.kt` — системный рендер страниц через `android.graphics.pdf.PdfRenderer` в RGB (без `libpdfium.so`).
- `app/src/main/java/ru/doccore/app/MainActivity.kt` — главный экран-хаб: Сканер, Конвертер, Таблицы→CSV, Очистка метаданных PDF, Сравнение «было/стало», выбор языковых пакетов OCR.
- `app/src/main/java/ru/doccore/app/AdsManager.kt` — аккуратная обёртка под РСЯ (баннер внизу + Rewarded Video за бонусы).

## Подключение Rust-ядра
1. Положи собранный артефакт `jniLibs/` из GitHub Actions в `android-app/app/src/main/jniLibs/`.
2. Сгенерируй Kotlin-биндинги через `uniffi-bindgen` из `doccore/src/doccore.udl` и подключи JNA (`net.java.dev.jna:jna:5.14.0@aar`).
