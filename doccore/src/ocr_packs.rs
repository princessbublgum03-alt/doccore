//! Модульный реестр языковых пакетов OCR (1 общий детектор + сменные модели).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OcrQuality {
    Fast,
    Accurate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScriptGroup {
    CyrillicEn,
    LatinEurope,
    Cjk,
    Arabic,
    Greek,
    Devanagari,
}

#[derive(Debug, Clone, Serialize)]
pub struct OcrModelFile {
    pub filename: &'static str,
    pub approx_size_mb: u32,
    pub sha256: &'static str,
    pub url: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct OcrLanguagePack {
    pub id: &'static str,
    pub display_name_ru: &'static str,
    pub script: ScriptGroup,
    pub quality: OcrQuality,
    pub bundled_by_default: bool,
    pub rec_model: OcrModelFile,
    pub dict_file: OcrModelFile,
}

pub const SHARED_DETECTOR: OcrModelFile = OcrModelFile {
    filename: "pp-ocrv6_small_det.onnx",
    approx_size_mb: 10,
    sha256: "d73e0058b7a8086bbd57f3d10b8bcd4ff95363f67e06e2762b5e814fe9c9410e",
    url: "https://github.com/GreatV/oar-ocr/releases/download/v0.7.0/pp-ocrv6_small_det.onnx",
};

pub fn available_packs() -> Vec<OcrLanguagePack> {
    vec![
        OcrLanguagePack {
            id: "cyrillic-en-fast",
            display_name_ru: "Кириллица + English (Быстро)",
            script: ScriptGroup::CyrillicEn,
            quality: OcrQuality::Fast,
            bundled_by_default: true,
            rec_model: OcrModelFile {
                filename: "pp-ocrv6_small_rec_cyrillic.onnx",
                approx_size_mb: 16,
                sha256: "VERIFY_ON_DOWNLOAD",
                url: "https://huggingface.co/metrika-labs/PP-OCRv6_small_rec_cyrillic",
            },
            dict_file: OcrModelFile {
                filename: "ppocrv6_cyrillic_dict.txt",
                approx_size_mb: 1,
                sha256: "VERIFY_ON_DOWNLOAD",
                url: "https://huggingface.co/metrika-labs/PP-OCRv6_small_rec_cyrillic",
            },
        },
        OcrLanguagePack {
            id: "cyrillic-en-accurate",
            display_name_ru: "Кириллица + English (Точно)",
            script: ScriptGroup::CyrillicEn,
            quality: OcrQuality::Accurate,
            bundled_by_default: false,
            rec_model: OcrModelFile {
                filename: "pp-ocrv6_medium_rec_cyrillic.onnx",
                approx_size_mb: 42,
                sha256: "VERIFY_ON_DOWNLOAD",
                url: "https://huggingface.co/metrika-labs/PP-OCRv6_medium_rec_cyrillic_onnx",
            },
            dict_file: OcrModelFile {
                filename: "ppocrv6_cyrillic_dict.txt",
                approx_size_mb: 1,
                sha256: "VERIFY_ON_DOWNLOAD",
                url: "https://huggingface.co/metrika-labs/PP-OCRv6_medium_rec_cyrillic_onnx",
            },
        },
        OcrLanguagePack {
            id: "latin-europe-fast",
            display_name_ru: "Европа / English (Быстро)",
            script: ScriptGroup::LatinEurope,
            quality: OcrQuality::Fast,
            bundled_by_default: false,
            rec_model: OcrModelFile {
                filename: "pp-ocrv6_small_rec_latin.onnx",
                approx_size_mb: 16,
                sha256: "VERIFY_ON_DOWNLOAD",
                url: "https://huggingface.co/PaddlePaddle",
            },
            dict_file: OcrModelFile {
                filename: "latin_dict.txt",
                approx_size_mb: 1,
                sha256: "VERIFY_ON_DOWNLOAD",
                url: "https://huggingface.co/PaddlePaddle",
            },
        },
        OcrLanguagePack {
            id: "cjk-fast",
            display_name_ru: "Китайский / Японский / Корейский",
            script: ScriptGroup::Cjk,
            quality: OcrQuality::Fast,
            bundled_by_default: false,
            rec_model: OcrModelFile {
                filename: "pp-ocrv6_small_rec_cjk.onnx",
                approx_size_mb: 22,
                sha256: "5435fd747c9e0efe15a96d0b378d5bd157e9492ed8fd80edf08f30d02fa24634",
                url: "https://github.com/GreatV/oar-ocr/releases/download/v0.7.0/pp-ocrv6_small_rec.onnx",
            },
            dict_file: OcrModelFile {
                filename: "ppocrv6_dict.txt",
                approx_size_mb: 1,
                sha256: "b5f2bfe2bdd9448429e3e82b51c789775d9b42f2403d082b00662eb77e401c5d",
                url: "https://github.com/GreatV/oar-ocr/releases/download/v0.7.0/ppocrv6_dict.txt",
            },
        },
        OcrLanguagePack {
            id: "arabic-fast",
            display_name_ru: "Арабский (RTL)",
            script: ScriptGroup::Arabic,
            quality: OcrQuality::Fast,
            bundled_by_default: false,
            rec_model: OcrModelFile {
                filename: "pp-ocrv5_arabic_rec.onnx",
                approx_size_mb: 10,
                sha256: "VERIFY_ON_DOWNLOAD",
                url: "https://huggingface.co/PaddlePaddle",
            },
            dict_file: OcrModelFile {
                filename: "arabic_dict.txt",
                approx_size_mb: 1,
                sha256: "VERIFY_ON_DOWNLOAD",
                url: "https://huggingface.co/PaddlePaddle",
            },
        },
    ]
}

/// Поиск языкового пакета по ID.
pub fn find_pack_by_id(id: &str) -> Option<OcrLanguagePack> {
    available_packs().into_iter().find(|p| p.id == id)
}

/// Проверяет, что у файла проставлен реальный SHA-256 (а не заглушка).
pub fn is_checksum_ready(file: &OcrModelFile) -> bool {
    file.sha256.len() == 64 && file.sha256.chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_cyrillic_pack_exists() {
        let pack = find_pack_by_id("cyrillic-en-fast").expect("base pack missing");
        assert!(pack.bundled_by_default);
        assert!(is_checksum_ready(&SHARED_DETECTOR));
    }
}
