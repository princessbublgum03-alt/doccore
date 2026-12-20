<div align="right">

**[English](README.md) | Русский**

</div>

<div align="center">

# <a href="https://github.com/princessbublgum03-alt/doccore">doccore</a>

<p>
  <strong>Одно ядро для документов. Четыре платформы. Без сервера.</strong>
</p>

<p>
  <a href="https://github.com/princessbublgum03-alt/doccore/actions/workflows/build-all.yml"><strong>Статус сборки</strong></a>
  &nbsp;·&nbsp;
  <a href="https://princessbublgum03-alt.github.io/doccore/"><strong>Открыть Web-приложение</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/princessbublgum03-alt/doccore/actions"><strong>Артефакты сборки</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/princessbublgum03-alt/doccore">Исходный код</a>
</p>

<p>
  <strong><span style="color:#7C6EE6">RUST</span></strong>
  &nbsp; / &nbsp;
  <strong><span style="color:#299D83">OFFLINE-FIRST</span></strong>
  &nbsp; / &nbsp;
  <strong><span style="color:#D18A42">LINUX · WINDOWS · ANDROID · WEB</span></strong>
</p>

<p>
  <img src="https://img.shields.io/badge/core-0.8.0-7C6EE6?style=flat-square" alt="Core 0.8.0">
  <img src="https://img.shields.io/badge/CLI-0.3.0-299D83?style=flat-square" alt="CLI 0.3.0">
  <img src="https://img.shields.io/badge/license-MIT-D18A42?style=flat-square" alt="MIT License">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=flat-square" alt="Rust">
</p>

</div>

---

**doccore** — кроссплатформенное Rust-ядро для обработки документов. В проект входят CLI, нативная Android-библиотека и браузерная сборка на WebAssembly. Оно конвертирует поддерживаемые документы в Markdown, извлекает таблицы, сравнивает версии документов, ищет текст и выполняет основные операции с PDF.

Обработка рассчитана на локальный запуск. WebAssembly-версия работает непосредственно в браузере и не отправляет документы на сервер приложения.

## Возможности

### Обработка документов

- **Конвертация в Markdown.** Используются vendored-парсеры `anydoc` и `pdf-inspector`.
- **Извлечение текста из PDF.** Быстрый разбор текстовых PDF и OCR для сканированных страниц в нативных сборках.
- **Модульные OCR-пакеты.** Наборы распознавания для кириллицы и английского, европейской латиницы, CJK и арабской письменности.
- **Извлечение таблиц.** Разбор Markdown-таблиц с экспортом в JSON и CSV.
- **CSV для Excel.** UTF-8 BOM и разделитель «;» помогают сохранить кириллицу в Windows Excel.
- **Поиск по тексту.** Поиск без учёта регистра с номерами строк и контекстными фрагментами.
- **Сравнение документов.** Показывает добавленные, удалённые и неизменённые строки после конвертации.

### Инструменты PDF

- Просмотр метаданных и количества страниц.
- Очистка метаданных документа.
- Объединение нескольких PDF.
- Разделение PDF на отдельные страницы.
- Поворот, удаление, извлечение и перестановка страниц.

### Поддерживаемые платформы

| Платформа | Результат | Назначение |
| --- | --- | --- |
| **Linux x86_64** | CLI-бинарник | Конвертация документов и операции с PDF |
| **Windows x86_64** | CLI-executable | Конвертация документов и операции с PDF |
| **Android ARM64 / ARMv7** | Нативные библиотеки (`libdoccore.so`) | Интеграция в Android-приложения |
| **WebAssembly** | WASM-пакет и браузерный интерфейс | Локальная обработка документов в браузере |

## Запустить в браузере

**[Открыть doccore Web App](https://princessbublgum03-alt.github.io/doccore/)**

Браузерная версия работает локально через WebAssembly. Загрузи документ, чтобы конвертировать его, извлечь таблицы, выполнить поиск, сравнить текст или использовать доступные PDF-инструменты.

## Архитектура

| Компонент | Назначение |
| --- | --- |
| **`doccore/`** | Общее Rust-ядро: конвертация, OCR-интеграция, поиск, diff, экспорт таблиц и операции с PDF |
| **`doccore-cli/`** | Командная строка для Linux и Windows |
| **`doccore-wasm/`** | Интерфейс wasm-bindgen для браузерной сборки |
| **`web/`** | Браузерное приложение |
| **`vendor/anydoc`** | Зафиксированный Git submodule для разбора документов |
| **`vendor/pdf-inspector`** | Зафиксированный Git submodule для извлечения PDF и OCR |
| **`.github/workflows/build-all.yml`** | CI-сборка для нескольких платформ |

## CLI

Исполняемый файл называется `doccore`.

```bash
# Конвертация документа в Markdown
doccore convert report.pdf

# Извлечение таблиц в CSV (разделитель ;, UTF-8 BOM)
doccore to-csv report.pdf tables.csv

# Экспорт таблиц в JSON
doccore to-json report.pdf

# Сравнение двух документов
doccore diff old.pdf new.pdf

# Поиск по документу
doccore search report.pdf "номер договора"

# Просмотр и удаление метаданных PDF
doccore inspect-meta report.pdf
doccore strip-meta input.pdf cleaned.pdf

# Операции со страницами PDF
doccore merge merged.pdf first.pdf second.pdf
doccore split report.pdf pages/
doccore rotate report.pdf 1 90 rotated.pdf
doccore reorder report.pdf 3,1,2 reordered.pdf

# Список пресетов и доступных OCR-пакетов
doccore presets
doccore packs
```

Запуск `doccore` без аргументов выводит полный список команд.

## Сборка

### Требования

- Rust **1.88 или новее** (в общем ядре указан `rust-version = "1.88"`)
- Git с поддержкой submodules
- Python 3 для шага подготовки исходников
- Для WebAssembly: target `wasm32-unknown-unknown` и `wasm-pack`
- Для Android: Android NDK и соответствующие Rust targets

### Клонирование

```bash
git clone --recurse-submodules https://github.com/princessbublgum03-alt/doccore.git
cd doccore
```

Если репозиторий уже клонирован без submodules:

```bash
git submodule update --init --recursive
```

### Сборка CLI

```bash
python patches/apply_patches.py
cargo build --release -p doccore-cli
```

Исполняемый файл появится в `target/release/doccore` (в Windows — `doccore.exe`).

### Сборка WebAssembly

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
python patches/apply_patches.py
mkdir -p dist/wasm
cp web/index.html dist/index.html
wasm-pack build doccore-wasm --target web --release --out-dir ../dist/wasm
```

### Сборка Android-библиотек

Установите Android NDK, добавьте Rust targets и установите cargo-ndk:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install cargo-ndk
python patches/apply_patches.py
cargo ndk -t arm64-v8a -t armeabi-v7a -o jniLibs build --release -p doccore
```

Нативные библиотеки Android будут созданы в каталоге `jniLibs/`.

## Непрерывная интеграция

Workflow `.github/workflows/build-all.yml` запускается при push в `main`, а также вручную. Он собирает:

- CLI для Linux x86_64
- CLI для Windows x86_64
- Нативные библиотеки Android ARM64 и ARMv7
- Браузерное приложение и WebAssembly-пакет

Результаты успешных jobs публикуются как GitHub Actions artifacts. См. [историю запусков](https://github.com/princessbublgum03-alt/doccore/actions).

## Примечания о совместимости

- OCR включён для нативных платформ. Конфигурация WebAssembly намеренно не включает нативный OCR pipeline.
- Для OCR могут потребоваться языковые модели. Доступность и качество распознавания зависят от выбранного пакета и исходного документа.
- Результат разбора PDF зависит от структуры файла. Зашифрованные, повреждённые и состоящие только из изображений документы могут требовать дополнительной обработки.
- Проект не обещает одинаковую скорость или идентичный результат для всех документов и платформ.

## Лицензия

Проект распространяется по лицензии **MIT**. См. [LICENSE](LICENSE), если файл присутствует в репозитории.

---

<div align="center">

<strong><span style="color:#7C6EE6">Обрабатывай локально.</span> <span style="color:#299D83">Используй открытые форматы.</span> <span style="color:#D18A42">Собирай под разные платформы.</span></strong>

<sub>doccore · Rust · PDF · OCR · WebAssembly</sub>

</div>
