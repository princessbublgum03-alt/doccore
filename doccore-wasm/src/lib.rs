//! WASM-обёртка для веб-версии (100% локально в браузере, без сервера).

use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn init_panic_hook() {
    console_error_panic_hook::set_once();
}

#[wasm_bindgen]
pub fn convert_to_markdown(bytes: &[u8], format_hint: Option<String>) -> Result<String, JsValue> {
    let res = doccore::convert_bytes_fast(bytes, format_hint.as_deref())
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_json::to_string(&res).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn extract_tables_csv(markdown: &str, with_bom: bool) -> String {
    let tables = doccore::table_export::extract_tables_from_markdown(markdown);
    doccore::table_export::tables_to_csv(&tables, ';', with_bom)
}

#[wasm_bindgen]
pub fn extract_tables_json(markdown: &str) -> Result<String, JsValue> {
    let tables = doccore::table_export::extract_tables_from_markdown(markdown);
    serde_json::to_string_pretty(&tables).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn diff_texts(old_text: &str, new_text: &str) -> Result<String, JsValue> {
    let report = doccore::diff::diff_lines(old_text, new_text);
    serde_json::to_string(&report).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn pdf_page_count(bytes: &[u8]) -> Result<usize, JsValue> {
    doccore::pdf_ops::page_count(bytes).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn pdf_strip_metadata(bytes: &[u8]) -> Result<Vec<u8>, JsValue> {
    doccore::pdf_ops::strip_metadata(bytes).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn pdf_rotate_page(bytes: &[u8], page_number: u32, angle: i32) -> Result<Vec<u8>, JsValue> {
    doccore::pdf_ops::rotate_page(bytes, page_number, angle as i64)
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn pdf_delete_pages(bytes: &[u8], pages: &[u32]) -> Result<Vec<u8>, JsValue> {
    doccore::pdf_ops::delete_pages(bytes, pages).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn pdf_extract_pages(bytes: &[u8], keep_pages: &[u32]) -> Result<Vec<u8>, JsValue> {
    doccore::pdf_ops::extract_pages(bytes, keep_pages).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn pdf_inspect_metadata(bytes: &[u8]) -> Result<String, JsValue> {
    let info = doccore::pdf_ops::inspect_metadata(bytes)
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_json::to_string_pretty(&info).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn pdf_reorder_pages(bytes: &[u8], new_order: &[u32]) -> Result<Vec<u8>, JsValue> {
    doccore::pdf_ops::reorder_pages(bytes, new_order)
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn search_markdown(markdown: &str, query: &str, max_hits: usize) -> Result<String, JsValue> {
    let hits = doccore::search::search_markdown(markdown, query, max_hits);
    serde_json::to_string(&hits).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn get_pdf_presets() -> Result<String, JsValue> {
    serde_json::to_string_pretty(&doccore::presets::default_presets())
        .map_err(|e| JsValue::from_str(&e.to_string()))
}
