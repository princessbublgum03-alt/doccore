//! doccore v0.7 — единое кроссплатформенное офлайн-ядро (Windows, Linux, Android, Web/WASM).

#[cfg(not(target_arch = "wasm32"))]
pub mod android_renderer;
pub mod diff;
#[cfg(not(target_arch = "wasm32"))]
pub mod ffi_android;
pub mod ocr_packs;
#[cfg(not(target_arch = "wasm32"))]
pub mod ocr_runner;
pub mod pdf_ops;
pub mod presets;
pub mod search;
pub mod table_export;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DocCoreError {
    #[error("Ошибка конвертации документа: {0}")]
    Convert(String),
    #[error("Документ содержит сканы и требует OCR (страницы: {pages:?})")]
    NeedsOcr { pages: Vec<u32>, page_count: u32 },
    #[error("Ошибка операции с PDF: {0}")]
    PdfOp(String),
    #[error("Документ защищён паролем")]
    Encrypted,
    #[error("Некорректный входной файл: {0}")]
    InvalidInput(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConvertResult {
    pub markdown: String,
    pub used_ocr: bool,
    pub pages_needing_ocr: Vec<u32>,
    pub page_count: Option<u32>,
    pub processing_time_ms: Option<u64>,
    pub has_encoding_issues: bool,
    pub title: Option<String>,
    pub author: Option<String>,
    pub tables_count: usize,
}

/// Ступень 1: мгновенный разбор любого цифрового документа без OCR.
pub fn convert_bytes_fast(bytes: &[u8], format_hint: Option<&str>) -> Result<ConvertResult, DocCoreError> {
    let is_pdf = format_hint
        .map(|f| f.eq_ignore_ascii_case("pdf"))
        .unwrap_or_else(|| bytes.starts_with(b"%PDF-"));

    if is_pdf {
        let res = pdf_inspector::process_pdf_mem(bytes).map_err(|e| match e {
            pdf_inspector::PdfError::Encrypted => DocCoreError::Encrypted,
            other => DocCoreError::Convert(other.to_string()),
        })?;

        let md = res.markdown.unwrap_or_default();
        if !res.pages_needing_ocr.is_empty() && md.trim().is_empty() {
            return Err(DocCoreError::NeedsOcr {
                pages: res.pages_needing_ocr,
                page_count: res.page_count,
            });
        }

        let tables_count = table_export::extract_tables_from_markdown(&md).len();

        return Ok(ConvertResult {
            markdown: md,
            used_ocr: false,
            pages_needing_ocr: res.pages_needing_ocr,
            page_count: Some(res.page_count),
            processing_time_ms: Some(res.processing_time_ms),
            has_encoding_issues: res.has_encoding_issues,
            title: res.title,
            author: res.author,
            tables_count,
        });
    }

    let parsed_fmt = format_hint.and_then(|ext| anydoc::Format::from_extension(ext.trim_start_matches('.')));
    let md = anydoc::to_markdown_bytes(bytes, parsed_fmt)
        .map_err(|e| DocCoreError::Convert(e.to_string()))?;
    let tables_count = table_export::extract_tables_from_markdown(&md).len();

    Ok(ConvertResult {
        markdown: md,
        used_ocr: false,
        pages_needing_ocr: Vec::new(),
        page_count: None,
        processing_time_ms: None,
        has_encoding_issues: false,
        title: None,
        author: None,
        tables_count,
    })
}

/// Сравнивает два любых документа (PDF/DOCX/TXT/MD) в режиме «было / стало».
pub fn diff_documents(
    old_bytes: &[u8],
    old_hint: Option<&str>,
    new_bytes: &[u8],
    new_hint: Option<&str>,
) -> Result<diff::DiffReport, DocCoreError> {
    let old_md = convert_bytes_fast(old_bytes, old_hint)?.markdown;
    let new_md = convert_bytes_fast(new_bytes, new_hint)?.markdown;
    Ok(diff::diff_lines(&old_md, &new_md))
}
