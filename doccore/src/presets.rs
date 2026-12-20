//! Пресеты сжатия и экспорта PDF под реальные лимиты (почта, банки, Госуслуги).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfPreset {
    pub id: &'static str,
    pub title_ru: &'static str,
    pub max_bytes: u64,
    pub target_dpi: u32,
    pub jpeg_quality: u8,
    pub grayscale: bool,
}

pub fn default_presets() -> Vec<PdfPreset> {
    vec![
        PdfPreset {
            id: "email-1mb",
            title_ru: "До 1 МБ (почта / анкета)",
            max_bytes: 1 * 1024 * 1024,
            target_dpi: 110,
            jpeg_quality: 58,
            grayscale: true,
        },
        PdfPreset {
            id: "bank-2mb",
            title_ru: "До 2 МБ (банк / кадры)",
            max_bytes: 2 * 1024 * 1024,
            target_dpi: 135,
            jpeg_quality: 68,
            grayscale: false,
        },
        PdfPreset {
            id: "gosuslugi-5mb",
            title_ru: "До 5 МБ (Госуслуги / порталы)",
            max_bytes: 5 * 1024 * 1024,
            target_dpi: 170,
            jpeg_quality: 78,
            grayscale: false,
        },
        PdfPreset {
            id: "archive",
            title_ru: "Архив (макс. читаемость)",
            max_bytes: 20 * 1024 * 1024,
            target_dpi: 220,
            jpeg_quality: 88,
            grayscale: false,
        },
    ]
}

pub fn find_preset(id: &str) -> Option<PdfPreset> {
    default_presets().into_iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_gosuslugi_and_email_presets() {
        assert_eq!(find_preset("email-1mb").unwrap().max_bytes, 1_048_576);
        assert_eq!(find_preset("gosuslugi-5mb").unwrap().max_bytes, 5_242_880);
    }
}
