//! Движок сравнения двух документов «было / стало» (LCS без внешних зависимостей).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffKind {
    Equal,
    Added,
    Removed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: DiffKind,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffReport {
    pub added_count: usize,
    pub removed_count: usize,
    pub unchanged_count: usize,
    pub lines: Vec<DiffLine>,
}

/// Строит построчный diff (с защитой от квадратичного взрыва на огромных файлах).
pub fn diff_lines(old_text: &str, new_text: &str) -> DiffReport {
    let old_lines: Vec<&str> = old_text.lines().collect();
    let new_lines: Vec<&str> = new_text.lines().collect();

    // Ограничитель матрицы LCS для мобильных устройств (O(N*M) память).
    const MAX_LCS_CELLS: usize = 2_000_000;
    if old_lines.len().saturating_mul(new_lines.len()) > MAX_LCS_CELLS {
        return fast_linear_diff(&old_lines, &new_lines);
    }

    let n = old_lines.len();
    let m = new_lines.len();
    let mut dp = vec![vec![0u32; m + 1]; n + 1];

    for i in (0..n).rev() {
        for j in (0..m).rev() {
            if normalize(old_lines[i]) == normalize(new_lines[j]) {
                dp[i][j] = dp[i + 1][j + 1] + 1;
            } else {
                dp[i][j] = dp[i + 1][j].max(dp[i][j + 1]);
            }
        }
    }

    let mut i = 0;
    let mut j = 0;
    let mut added_count = 0;
    let mut removed_count = 0;
    let mut unchanged_count = 0;
    let mut lines = Vec::new();

    while i < n && j < m {
        if normalize(old_lines[i]) == normalize(new_lines[j]) {
            lines.push(DiffLine {
                kind: DiffKind::Equal,
                old_line: Some(i + 1),
                new_line: Some(j + 1),
                text: new_lines[j].to_string(),
            });
            unchanged_count += 1;
            i += 1;
            j += 1;
        } else if dp[i + 1][j] >= dp[i][j + 1] {
            lines.push(DiffLine {
                kind: DiffKind::Removed,
                old_line: Some(i + 1),
                new_line: None,
                text: old_lines[i].to_string(),
            });
            removed_count += 1;
            i += 1;
        } else {
            lines.push(DiffLine {
                kind: DiffKind::Added,
                old_line: None,
                new_line: Some(j + 1),
                text: new_lines[j].to_string(),
            });
            added_count += 1;
            j += 1;
        }
    }

    while i < n {
        lines.push(DiffLine {
            kind: DiffKind::Removed,
            old_line: Some(i + 1),
            new_line: None,
            text: old_lines[i].to_string(),
        });
        removed_count += 1;
        i += 1;
    }

    while j < m {
        lines.push(DiffLine {
            kind: DiffKind::Added,
            old_line: None,
            new_line: Some(j + 1),
            text: new_lines[j].to_string(),
        });
        added_count += 1;
        j += 1;
    }

    DiffReport {
        added_count,
        removed_count,
        unchanged_count,
        lines,
    }
}

fn fast_linear_diff(old_lines: &[&str], new_lines: &[&str]) -> DiffReport {
    let max_len = old_lines.len().max(new_lines.len());
    let mut lines = Vec::new();
    let mut added_count = 0;
    let mut removed_count = 0;
    let mut unchanged_count = 0;

    for idx in 0..max_len {
        match (old_lines.get(idx), new_lines.get(idx)) {
            (Some(a), Some(b)) if normalize(a) == normalize(b) => {
                lines.push(DiffLine {
                    kind: DiffKind::Equal,
                    old_line: Some(idx + 1),
                    new_line: Some(idx + 1),
                    text: (*b).to_string(),
                });
                unchanged_count += 1;
            }
            (Some(a), Some(b)) => {
                lines.push(DiffLine {
                    kind: DiffKind::Removed,
                    old_line: Some(idx + 1),
                    new_line: None,
                    text: (*a).to_string(),
                });
                lines.push(DiffLine {
                    kind: DiffKind::Added,
                    old_line: None,
                    new_line: Some(idx + 1),
                    text: (*b).to_string(),
                });
                removed_count += 1;
                added_count += 1;
            }
            (Some(a), None) => {
                lines.push(DiffLine {
                    kind: DiffKind::Removed,
                    old_line: Some(idx + 1),
                    new_line: None,
                    text: (*a).to_string(),
                });
                removed_count += 1;
            }
            (None, Some(b)) => {
                lines.push(DiffLine {
                    kind: DiffKind::Added,
                    old_line: None,
                    new_line: Some(idx + 1),
                    text: (*b).to_string(),
                });
                added_count += 1;
            }
            (None, None) => {}
        }
    }

    DiffReport {
        added_count,
        removed_count,
        unchanged_count,
        lines,
    }
}

fn normalize(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_added_and_removed_russian_lines() {
        let old = "Сумма: 10 000 ₽\nСрок: 10 дней\n";
        let new = "Сумма: 12 500 ₽\nСрок: 10 дней\nШтраф: 1%\n";
        let r = diff_lines(old, new);
        assert_eq!(r.unchanged_count, 1);
        assert_eq!(r.removed_count, 1);
        assert_eq!(r.added_count, 2);
    }
}
