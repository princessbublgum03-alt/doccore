#!/usr/bin/env python3
"""Автоматически применяет мобильные/WASM патчи к vendor/pdf-inspector и vendor/anydoc."""

from pathlib import Path
import sys

# GitHub Windows runners default to cp1252; project diagnostics contain Russian text.
if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")

ROOT = Path(__file__).resolve().parent.parent

def patch_file(path: Path, replacements: list[tuple[str, str]]) -> None:
    if not path.exists():
        print(f"[SKIP] Не найден файл: {path}")
        return
    text = path.read_text(encoding="utf-8")
    changed = False
    for old, new in replacements:
        if new in text:
            continue
        if old in text:
            text = text.replace(old, new, 1)
            changed = True
        else:
            print(f"[WARN] Не найден фрагмент в {path.name}: {old[:60]!r}")
    if changed:
        path.write_text(text, encoding="utf-8")
        print(f"[OK] Пропатчен: {path}")
    else:
        print(f"[OK] Уже пропатчен: {path}")

def main() -> int:
    oar = ROOT / "vendor/pdf-inspector/src/vision/oar.rs"
    patch_file(oar, [
        (
            "const DETECTION_LIMIT_ESCALATED: u32 = 2560;",
            """#[cfg(target_os = "android")]
const DETECTION_LIMIT_ESCALATED: u32 = 1600;
#[cfg(not(target_os = "android"))]
const DETECTION_LIMIT_ESCALATED: u32 = 2560;""",
        ),
        (
            """fn pipeline_concurrency() -> usize {
    let cores =""",
            """fn pipeline_concurrency() -> usize {
    #[cfg(target_os = "android")]
    {
        return 1;
    }
    let cores =""",
        ),
    ])

    limits = ROOT / "vendor/anydoc/src/package/limits.rs"
    patch_file(limits, [
        ("pub const MAX_ENTRY_BYTES: u64 = 128 * 1024 * 1024;", "pub const MAX_ENTRY_BYTES: u64 = 32 * 1024 * 1024;"),
        ("pub const MAX_TOTAL_BYTES: u64 = 512 * 1024 * 1024;", "pub const MAX_TOTAL_BYTES: u64 = 96 * 1024 * 1024;"),
        ("pub const MAX_ASSET_TOTAL_BYTES: usize = 128 * 1024 * 1024;", "pub const MAX_ASSET_TOTAL_BYTES: usize = 32 * 1024 * 1024;"),
        ("pub const MAX_GRID_SLOTS: u64 = 4_000_000;", "pub const MAX_GRID_SLOTS: u64 = 500_000;"),
        ("pub const MAX_XML_NODES: usize = 2_000_000;", "pub const MAX_XML_NODES: usize = 500_000;"),
    ])
    return 0

if __name__ == "__main__":
    sys.exit(main())
