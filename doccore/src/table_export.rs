//! Парсер GFM-таблиц из Markdown -> RFC 4180 CSV (с UTF-8 BOM для Excel РФ) и JSON.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedTable {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

/// Извлекает все GFM-таблицы из Markdown-документа.
pub fn extract_tables_from_markdown(markdown: &str) -> Vec<ParsedTable> {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut tables = Vec::new();
    let mut i = 0;

    while i + 1 < lines.len() {
        let header_line = lines[i].trim();
        let sep_line = lines[i + 1].trim();

        if looks_like_row(header_line) && is_separator_row(sep_line) {
            let headers = split_row(header_line);
            let mut rows = Vec::new();
            i += 2;

            while i < lines.len() {
                let row_line = lines[i].trim();
                if row_line.is_empty() || !looks_like_row(row_line) {
                    break;
                }
                let mut cells = split_row(row_line);
                if cells.len() < headers.len() {
                    cells.resize(headers.len(), String::new());
                }
                rows.push(cells);
                i += 1;
            }

            tables.push(ParsedTable { headers, rows });
            continue;
        }
        i += 1;
    }

    tables
}

/// Конвертирует таблицы в CSV (RFC 4180).
/// `delimiter`: обычно `;` для русского Excel или `,` для стандартного CSV.
/// `with_bom`: добавляет UTF-8 BOM, чтобы Windows Excel не ломал кириллицу.
pub fn tables_to_csv(tables: &[ParsedTable], delimiter: char, with_bom: bool) -> String {
    let mut out = String::new();
    if with_bom {
        out.push('\u{FEFF}');
    }

    for (idx, table) in tables.iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        write_csv_row(&mut out, &table.headers, delimiter);
        for row in &table.rows {
            write_csv_row(&mut out, row, delimiter);
        }
    }
    out
}

fn write_csv_row(out: &mut String, cells: &[String], delimiter: char) {
    for (i, cell) in cells.iter().enumerate() {
        if i > 0 {
            out.push(delimiter);
        }
        let needs_quote = cell.contains(delimiter)
            || cell.contains('"')
            || cell.contains('\n')
            || cell.contains('\r');
        if needs_quote {
            out.push('"');
            for ch in cell.chars() {
                if ch == '"' {
                    out.push('"');
                }
                out.push(ch);
            }
            out.push('"');
        } else {
            out.push_str(cell);
        }
    }
    out.push_str("\r\n");
}

fn looks_like_row(line: &str) -> bool {
    line.contains('|') && line.len() >= 2
}

fn is_separator_row(line: &str) -> bool {
    if !line.contains('|') || !line.contains('-') {
        return false;
    }
    split_row(line).iter().all(|cell| {
        let trimmed = cell.trim();
        !trimmed.is_empty()
            && trimmed
                .chars()
                .all(|c| c == '-' || c == ':' || c.is_whitespace())
    })
}

fn split_row(line: &str) -> Vec<String> {
    let mut s = line.trim();
    if let Some(rest) = s.strip_prefix('|') {
        s = rest;
    }
    if let Some(rest) = s.strip_suffix('|') {
        s = rest;
    }

    let mut cells = Vec::new();
    let mut current = String::new();
    let mut escaped = false;

    for ch in s.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '|' {
            cells.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(current.trim().to_string());
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cyrillic_table_and_exports_excel_csv() {
        let md = "# Отчёт\n\n| Товар | Цена, ₽ |\n| :--- | ---: |\n| Хлеб | 55 |\n| Кофе | 240 |\n";
        let tables = extract_tables_from_markdown(md);
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].headers, vec!["Товар", "Цена, ₽"]);
        assert_eq!(tables[0].rows.len(), 2);

        let csv = tables_to_csv(&tables, ';', true);
        assert!(csv.starts_with('\u{FEFF}'));
        assert!(csv.contains("Товар;Цена, ₽"));
        assert!(csv.contains("Хлеб;55"));
    }
}
