//! Нативный запуск OCR (Windows, Linux, Android) поверх pdf-inspector 1.27.2.
//! Все сигнатуры сверены напрямую по `src/vision/{routing,fusion,render,contracts}.rs`.

use std::path::Path;
use std::sync::Arc;

use pdf_inspector::vision::{
    fuse_ocr_pages, route_ocr_pages, run_ocr_pages, ModelDownloadPolicy, ModelPaths, ModelStore,
    OarOcrEngine, OcrFusionOptions, OcrMode, OcrOptions, PageRenderer, RenderOptions,
    PP_OCR_V6_SMALL,
};

use crate::DocCoreError;

/// Загружает проверенную SHA-256 модель OCR из локальной папки (100% офлайн).
pub fn load_ocr_engine_offline(model_dir: &Path) -> Result<Arc<OarOcrEngine>, DocCoreError> {
    let options = OcrOptions {
        mode: OcrMode::Auto,
        minimum_confidence: 0.0,
        model_directory: Some(model_dir.to_path_buf()),
        model_downloads: ModelDownloadPolicy::Offline,
    };
    let store = ModelStore::from_options(&options)
        .map_err(|e| DocCoreError::Convert(format!("ModelStore error: {e}")))?;
    let paths: ModelPaths = store
        .resolve(&PP_OCR_V6_SMALL)
        .map_err(|e| DocCoreError::Convert(format!("Model verify failed: {e}")))?;
    let engine = OarOcrEngine::from_models(&paths)
        .map_err(|e| DocCoreError::Convert(format!("OarOcrEngine init failed: {e}")))?;
    Ok(Arc::new(engine))
}

/// Прогоняет выборочный OCR по страницам PDF через переданный PageRenderer
/// (на Android — системный PdfRenderer без libpdfium.so) и сливает с нативным текстом.
pub fn ocr_pdf_with_renderer<R: PageRenderer>(
    pdf_bytes: &[u8],
    renderer: &R,
    engine: &OarOcrEngine,
    dpi: f32,
    password: Option<&str>,
) -> Result<String, DocCoreError> {
    let native = pdf_inspector::extract_pages_markdown_mem(pdf_bytes, None)
        .map_err(|e| DocCoreError::Convert(e.to_string()))?;

    let page_count = native.pages.len() as u32;
    let ocr_opts = OcrOptions {
        mode: OcrMode::Auto,
        minimum_confidence: 0.0,
        model_directory: None,
        model_downloads: ModelDownloadPolicy::Offline,
    };

    let routed_pages = route_ocr_pages(
        ocr_opts.mode,
        page_count,
        &native.pages_needing_ocr,
        None,
    )
    .map_err(|e| DocCoreError::Convert(format!("route_ocr_pages error: {e}")))?;

    let render_opts = RenderOptions::new().dpi(dpi);

    let run = run_ocr_pages(
        renderer,
        engine,
        pdf_bytes,
        &routed_pages,
        password,
        &render_opts,
        &ocr_opts,
    )
    .map_err(|e| DocCoreError::Convert(format!("run_ocr_pages error: {e}")))?;

    let fused = fuse_ocr_pages(
        &native.pages,
        &run,
        page_count,
        &OcrFusionOptions::default(),
    )
    .map_err(|e| DocCoreError::Convert(format!("fuse_ocr_pages error: {e}")))?;

    Ok(fused
        .pages
        .into_iter()
        .map(|p| p.markdown)
        .collect::<Vec<_>>()
        .join("\n\n---\n\n"))
}
