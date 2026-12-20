//! Кроссплатформенные операции с PDF на lopdf (Windows, Linux, Android, Web/WASM).

use crate::DocCoreError;
use lopdf::{Document, Object, ObjectId};
use std::collections::{BTreeMap, BTreeSet};

pub fn page_count(pdf_bytes: &[u8]) -> Result<usize, DocCoreError> {
    let doc = Document::load_mem(pdf_bytes).map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    Ok(doc.get_pages().len())
}

pub fn strip_metadata(pdf_bytes: &[u8]) -> Result<Vec<u8>, DocCoreError> {
    let mut doc = Document::load_mem(pdf_bytes).map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    if let Ok(info_id) = doc.trailer.get(b"Info").and_then(Object::as_reference) {
        doc.objects.remove(&info_id);
    }
    doc.trailer.remove(b"Info");
    doc.compress();

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    Ok(out)
}

pub fn rotate_page(pdf_bytes: &[u8], page_number: u32, angle: i64) -> Result<Vec<u8>, DocCoreError> {
    let mut doc = Document::load_mem(pdf_bytes).map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    let pages = doc.get_pages();
    let &page_id = pages
        .get(&page_number)
        .ok_or_else(|| DocCoreError::InvalidInput(format!("Страница {page_number} не найдена")))?;

    if let Ok(dict) = doc.get_object_mut(page_id).and_then(Object::as_dict_mut) {
        let current = dict.get(b"Rotate").and_then(Object::as_i64).unwrap_or(0);
        let next = (current + angle).rem_euclid(360);
        dict.set("Rotate", Object::Integer(next));
    }

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    Ok(out)
}

pub fn delete_pages(pdf_bytes: &[u8], pages_to_delete: &[u32]) -> Result<Vec<u8>, DocCoreError> {
    if pages_to_delete.is_empty() {
        return Ok(pdf_bytes.to_vec());
    }
    let mut doc = Document::load_mem(pdf_bytes).map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    let total = doc.get_pages().len();
    let unique_valid = pages_to_delete
        .iter()
        .copied()
        .filter(|&p| p >= 1 && (p as usize) <= total)
        .collect::<BTreeSet<u32>>()
        .len();
    if unique_valid >= total {
        return Err(DocCoreError::InvalidInput("Нельзя удалить все страницы из PDF".into()));
    }
    doc.delete_pages(pages_to_delete);
    doc.prune_objects();
    doc.compress();

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    Ok(out)
}

/// Извлекает только указанные страницы (1-indexed) в новый PDF.
pub fn extract_pages(pdf_bytes: &[u8], keep_pages: &[u32]) -> Result<Vec<u8>, DocCoreError> {
    let doc = Document::load_mem(pdf_bytes).map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    let total = doc.get_pages().len() as u32;
    let keep: BTreeSet<u32> = keep_pages.iter().copied().collect();
    let to_delete: Vec<u32> = (1..=total).filter(|p| !keep.contains(p)).collect();
    if to_delete.len() as u32 >= total {
        return Err(DocCoreError::InvalidInput("Не выбрано ни одной существующей страницы".into()));
    }
    delete_pages(pdf_bytes, &to_delete)
}

/// Разделяет PDF на отдельные одностраничные PDF-файлы.
pub fn split_pdf_single_pages(pdf_bytes: &[u8]) -> Result<Vec<Vec<u8>>, DocCoreError> {
    let total = page_count(pdf_bytes)? as u32;
    let mut parts = Vec::with_capacity(total as usize);
    for p in 1..=total {
        parts.push(extract_pages(pdf_bytes, &[p])?);
    }
    Ok(parts)
}

pub fn merge_pdfs(inputs: &[&[u8]]) -> Result<Vec<u8>, DocCoreError> {
    if inputs.is_empty() {
        return Err(DocCoreError::InvalidInput("Пустой список PDF".into()));
    }
    if inputs.len() == 1 {
        return Ok(inputs[0].to_vec());
    }

    let mut max_id = 1u32;
    let mut documents_pages: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut documents_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut target = Document::with_version("1.5");

    for raw in inputs {
        let mut doc = Document::load_mem(raw).map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        for (_, object_id) in doc.get_pages() {
            if let Ok(obj) = doc.get_object(object_id) {
                documents_pages.insert(object_id, obj.clone());
            }
        }
        documents_objects.extend(doc.objects);
    }

    let mut catalog_object: Option<(ObjectId, Object)> = None;
    let mut pages_object: Option<(ObjectId, Object)> = None;

    for (object_id, object) in documents_objects {
        match object.type_name().unwrap_or(b"") {
            b"Catalog" => {
                if catalog_object.is_none() {
                    catalog_object = Some((object_id, object));
                }
            }
            b"Pages" => {
                if let Ok(dictionary) = object.as_dict() {
                    let mut dictionary = dictionary.clone();
                    if let Some((_, ref existing)) = pages_object {
                        if let Ok(old_dict) = existing.as_dict() {
                            dictionary.extend(old_dict);
                        }
                    }
                    pages_object = Some((
                        pages_object.map(|(id, _)| id).unwrap_or(object_id),
                        Object::Dictionary(dictionary),
                    ));
                }
            }
            b"Page" | b"Outlines" | b"Outline" => {}
            _ => {
                target.objects.insert(object_id, object);
            }
        }
    }

    let (pages_id, pages_obj) = pages_object
        .ok_or_else(|| DocCoreError::PdfOp("Не найден объект Pages".into()))?;
    let (catalog_id, catalog_obj) = catalog_object
        .ok_or_else(|| DocCoreError::PdfOp("Не найден объект Catalog".into()))?;

    let mut kids = Vec::new();
    for (page_id, mut page_obj) in documents_pages {
        if let Ok(dict) = page_obj.as_dict_mut() {
            dict.set("Parent", pages_id);
        }
        target.objects.insert(page_id, page_obj);
        kids.push(Object::Reference(page_id));
    }

    if let Ok(mut pages_dict) = pages_obj.as_dict().cloned() {
        pages_dict.set("Count", Object::Integer(kids.len() as i64));
        pages_dict.set("Kids", Object::Array(kids));
        target.objects.insert(pages_id, Object::Dictionary(pages_dict));
    }
    if let Ok(mut catalog_dict) = catalog_obj.as_dict().cloned() {
        catalog_dict.set("Pages", pages_id);
        catalog_dict.remove(b"Outlines");
        target.objects.insert(catalog_id, Object::Dictionary(catalog_dict));
    }

    target.trailer.set("Root", catalog_id);
    target.max_id = target.objects.len() as u32 + max_id;
    target.renumber_objects();
    target.compress();

    let mut out = Vec::new();
    target
        .save_to(&mut out)
        .map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    Ok(out)
}

use serde::{Deserialize, Serialize};

/// Метаданные из словаря Info, чтобы показать пользователю перед очисткой.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PdfMetadataInfo {
    pub page_count: usize,
    pub pdf_version: String,
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub creator: Option<String>,
    pub producer: Option<String>,
    pub keywords: Option<String>,
    pub has_info_dict: bool,
}

fn read_info_string(doc: &Document, key: &[u8]) -> Option<String> {
    let info_id = doc.trailer.get(b"Info").and_then(Object::as_reference).ok()?;
    let dict = doc.get_object(info_id).and_then(Object::as_dict).ok()?;
    let raw = dict.get(key).ok()?;
    match raw {
        Object::String(bytes, _) => {
            if bytes.starts_with(&[0xFE, 0xFF]) {
                let u16s: Vec<u16> = bytes[2..]
                    .chunks_exact(2)
                    .map(|c| u16::from_be_bytes([c[0], c[1]]))
                    .collect();
                Some(String::from_utf16_lossy(&u16s))
            } else {
                Some(String::from_utf8_lossy(bytes).into_owned())
            }
        }
        _ => None,
    }
}

/// Читает метаданные PDF (перед отправкой или очисткой).
pub fn inspect_metadata(pdf_bytes: &[u8]) -> Result<PdfMetadataInfo, DocCoreError> {
    let doc = Document::load_mem(pdf_bytes).map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    let has_info_dict = doc.trailer.get(b"Info").is_ok();
    Ok(PdfMetadataInfo {
        page_count: doc.get_pages().len(),
        pdf_version: doc.version.clone(),
        title: read_info_string(&doc, b"Title"),
        author: read_info_string(&doc, b"Author"),
        subject: read_info_string(&doc, b"Subject"),
        creator: read_info_string(&doc, b"Creator"),
        producer: read_info_string(&doc, b"Producer"),
        keywords: read_info_string(&doc, b"Keywords"),
        has_info_dict,
    })
}

/// Переставляет страницы PDF в заданном порядке (1-indexed).
/// Например: [3, 1, 2] поменяет порядок трёхстраничного документа.
pub fn reorder_pages(pdf_bytes: &[u8], new_order: &[u32]) -> Result<Vec<u8>, DocCoreError> {
    if new_order.is_empty() {
        return Err(DocCoreError::InvalidInput("Пустой порядок страниц".into()));
    }
    let mut doc = Document::load_mem(pdf_bytes).map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    let pages = doc.get_pages();

    let mut kids = Vec::with_capacity(new_order.len());
    for &p in new_order {
        let &id = pages
            .get(&p)
            .ok_or_else(|| DocCoreError::InvalidInput(format!("Страница {p} не найдена")))?;
        kids.push(Object::Reference(id));
    }

    let catalog_id = doc
        .trailer
        .get(b"Root")
        .and_then(Object::as_reference)
        .map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    let pages_id = doc
        .get_object(catalog_id)
        .and_then(Object::as_dict)
        .and_then(|d| d.get(b"Pages"))
        .and_then(Object::as_reference)
        .map_err(|e| DocCoreError::PdfOp(e.to_string()))?;

    if let Ok(pages_dict) = doc.get_object_mut(pages_id).and_then(Object::as_dict_mut) {
        pages_dict.set("Count", Object::Integer(kids.len() as i64));
        pages_dict.set("Kids", Object::Array(kids));
    }
    doc.prune_objects();
    doc.compress();

    let mut out = Vec::new();
    doc.save_to(&mut out)
        .map_err(|e| DocCoreError::PdfOp(e.to_string()))?;
    Ok(out)
}
