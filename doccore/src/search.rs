//! Локальный поиск по тексту документов (поддержка кириллицы и любых UTF-8 языков).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchHit {
    pub line_number: usize,
    pub snippet: String,
}

/// Ищет все строки, содержащие `query` (без учёта регистра).
pub fn search_markdown(markdown: &str, query: &str, max_hits: usize) -> Vec<SearchHit> {
    let q = query.trim().to_lowercase();
    if q.is_empty() || max_hits == 0 {
        return Vec::new();
    }

    let mut hits = Vec::new();
    for (idx, line) in markdown.lines().enumerate() {
        if line.to_lowercase().contains(&q) {
            hits.push(SearchHit {
                line_number: idx + 1,
                snippet: truncate_chars(line.trim(), 220),
            });
            if hits.len() >= max_hits {
                break;
            }
        }
    }
    hits
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_cyrillic_case_insensitive() {
        let md = "Договор №12\nИтоговая сумма: 45 000 ₽\nПодпись сторон";
        let hits = search_markdown(md, "СУММА", 10);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line_number, 2);
    }
}
