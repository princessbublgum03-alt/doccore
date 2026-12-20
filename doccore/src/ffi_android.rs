//! Тонкий C/JNI-совместимый слой контрактов для Android (Kotlin / Compose).
//! Используется вместе с `doccore.udl` (UniFFI) на этапе генерации биндингов.

use crate::{diff, ocr_packs, pdf_ops, table_export, DocCoreError};

#[derive(Debug, Clone)]
pub struct FfiConvertResult {
    pub markdown: String,
    pub used_ocr: bool,
    pub pages_needing_ocr: Vec<u32>,
    pub page_count: Option<u32>,
    pub processing_time_ms: Option<u64>,
    pub has_encoding_issues: bool,
    pub title: Option<String>,
    pub author: Option<String>,
    pub tables_count: u64,
}

#[derive(Debug, Clone)]
pub struct FfiDiffReport {
    pub added_count: u64,
    pub removed_count: u64,
    pub unchanged_count: u64,
    pub lines_json: String,
}

pub fn ffi_convert_bytes_fast(
    data: Vec<u8>,
    format_hint: Option<String>,
) -> Result<FfiConvertResult, DocCoreError> {
    let r = crate::convert_bytes_fast(&data, format_hint.as_deref())?;
    Ok(FfiConvertResult {
        markdown: r.markdown,
        used_ocr: r.used_ocr,
        pages_needing_ocr: r.pages_needing_ocr,
        page_count: r.page_count,
        processing_time_ms: r.processing_time_ms,
        has_encoding_issues: r.has_encoding_issues,
        title: r.title,
        author: r.author,
        tables_count: r.tables_count as u64,
    })
}

pub fn ffi_extract_tables_csv(markdown: String, with_bom: bool) -> String {
    let tables = table_export::extract_tables_from_markdown(&markdown);
    table_export::tables_to_csv(&tables, ';', with_bom)
}

pub fn ffi_extract_tables_json(markdown: String) -> Result<String, DocCoreError> {
    let tables = table_export::extract_tables_from_markdown(&markdown);
    serde_json::to_string_pretty(&tables).map_err(|e| DocCoreError::Convert(e.to_string()))
}

pub fn ffi_diff_texts(old_text: String, new_text: String) -> FfiDiffReport {
    let r = diff::diff_lines(&old_text, &new_text);
    FfiDiffReport {
        added_count: r.added_count as u64,
        removed_count: r.removed_count as u64,
        unchanged_count: r.unchanged_count as u64,
        lines_json: serde_json::to_string(&r.lines).unwrap_or_else(|_| "[]".to_string()),
    }
}

pub fn ffi_available_ocr_packs_json() -> String {
    serde_json::to_string(&ocr_packs::available_packs()).unwrap_or_else(|_| "[]".to_string())
}

pub fn ffi_pdf_page_count(data: Vec<u8>) -> Result<u32, DocCoreError> {
    Ok(pdf_ops::page_count(&data)? as u32)
}

pub fn ffi_pdf_strip_metadata(data: Vec<u8>) -> Result<Vec<u8>, DocCoreError> {
    pdf_ops::strip_metadata(&data)
}

pub fn ffi_pdf_rotate_page(data: Vec<u8>, page_number: u32, angle: i32) -> Result<Vec<u8>, DocCoreError> {
    pdf_ops::rotate_page(&data, page_number, angle as i64)
}

pub fn ffi_pdf_delete_pages(data: Vec<u8>, pages: Vec<u32>) -> Result<Vec<u8>, DocCoreError> {
    pdf_ops::delete_pages(&data, &pages)
}

pub fn ffi_pdf_extract_pages(data: Vec<u8>, keep_pages: Vec<u32>) -> Result<Vec<u8>, DocCoreError> {
    pdf_ops::extract_pages(&data, &keep_pages)
}

pub fn ffi_pdf_merge(inputs: Vec<Vec<u8>>) -> Result<Vec<u8>, DocCoreError> {
    let refs: Vec<&[u8]> = inputs.iter().map(Vec::as_slice).collect();
    pdf_ops::merge_pdfs(&refs)
}
