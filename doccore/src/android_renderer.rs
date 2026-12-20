//! Адаптер PageRenderer поверх android.graphics.pdf.PdfRenderer (без libpdfium.so).
//! Проверено по сигнатурам pdf-inspector 1.27.2 (RenderOptions, RenderedPage::new, PageTransform).

use pdf_inspector::vision::{
    PageRenderer, PageTransform, RenderOptions, RenderPixelFormat, RenderedPage,
};
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("Android PdfRenderer error: {0}")]
pub struct AndroidRenderError(pub String);

#[derive(Debug, Clone)]
pub struct RgbFrame {
    pub page_number: u32,
    pub width: u32,
    pub height: u32,
    pub width_points: f32,
    pub height_points: f32,
    pub rgb_bytes: Vec<u8>,
}

pub trait PlatformPageSource: Send + Sync {
    fn render_page_rgb(
        &self,
        pdf_bytes: &[u8],
        page_number: u32,
        dpi: f32,
        password: Option<&str>,
    ) -> Result<RgbFrame, String>;
}

pub struct AndroidPdfRenderer {
    source: Arc<dyn PlatformPageSource>,
}

impl AndroidPdfRenderer {
    pub fn new(source: Arc<dyn PlatformPageSource>) -> Self {
        Self { source }
    }
}

impl PageRenderer for AndroidPdfRenderer {
    type Error = AndroidRenderError;

    fn render_pages(
        &self,
        pdf_bytes: &[u8],
        pages: &[u32],
        password: Option<&str>,
        options: &RenderOptions,
    ) -> Result<Vec<RenderedPage>, Self::Error> {
        let mut out = Vec::with_capacity(pages.len());
        for &page_num in pages {
            let frame = self
                .source
                .render_page_rgb(pdf_bytes, page_num, options.dpi, password)
                .map_err(AndroidRenderError)?;

            let stride = (frame.width as usize)
                .checked_mul(3)
                .ok_or_else(|| AndroidRenderError("RGB stride overflow".into()))?;

            // В PDF начало координат (0, 0) снизу слева, а у битмапа Android — сверху слева.
            let transform = PageTransform::from_corners(
                frame.width,
                frame.height,
                (0.0, f64::from(frame.height_points)),
                (f64::from(frame.width_points), f64::from(frame.height_points)),
                (0.0, 0.0),
            )
            .ok_or_else(|| AndroidRenderError("Некорректные размеры страницы для PageTransform".into()))?;

            let rendered = RenderedPage::new(
                frame.page_number,
                frame.width_points,
                frame.height_points,
                frame.width,
                frame.height,
                stride,
                RenderPixelFormat::Rgb8,
                frame.rgb_bytes,
                transform,
            )
            .map_err(|e| AndroidRenderError(e.to_string()))?;

            out.push(rendered);
        }
        Ok(out)
    }
}
