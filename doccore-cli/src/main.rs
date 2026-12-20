//! CLI для Windows и Linux.

use std::{env, fs, path::Path, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("doccore v0.3 — офлайн-утилита для документов и PDF");
        eprintln!("Команды:");
        eprintln!("  doccore convert <file>");
        eprintln!("  doccore to-csv <file> [output.csv]");
        eprintln!("  doccore to-json <file>");
        eprintln!("  doccore diff <old_file> <new_file>");
        eprintln!("  doccore strip-meta <input.pdf> <output.pdf>");
        eprintln!("  doccore merge <output.pdf> <a.pdf> <b.pdf> [...]");
        eprintln!("  doccore split <input.pdf> <out_dir>");
        eprintln!("  doccore rotate <input.pdf> <page> <angle> <output.pdf>");
        eprintln!("  doccore inspect-meta <input.pdf>");
        eprintln!("  doccore reorder <input.pdf> <3,1,2> <output.pdf>");
        eprintln!("  doccore search <file> <query>");
        eprintln!("  doccore presets");
        eprintln!("  doccore packs");
        process::exit(1);
    }

    match args[1].as_str() {
        "convert" if args.len() >= 3 => {
            let path = Path::new(&args[2]);
            let bytes = fs::read(path).expect("Не удалось прочитать файл");
            let ext = path.extension().and_then(|s| s.to_str());
            match doccore::convert_bytes_fast(&bytes, ext) {
                Ok(res) => println!("{}", res.markdown),
                Err(e) => {
                    eprintln!("Ошибка: {e}");
                    process::exit(2);
                }
            }
        }
        "to-csv" if args.len() >= 3 => {
            let path = Path::new(&args[2]);
            let bytes = fs::read(path).expect("Не удалось прочитать файл");
            let ext = path.extension().and_then(|s| s.to_str());
            let res = doccore::convert_bytes_fast(&bytes, ext).expect("Ошибка конвертации");
            let tables = doccore::table_export::extract_tables_from_markdown(&res.markdown);
            let csv = doccore::table_export::tables_to_csv(&tables, ';', true);
            if args.len() >= 4 {
                fs::write(&args[3], csv).expect("Не удалось записать CSV");
                eprintln!("Сохранено {} табл. -> {}", tables.len(), args[3]);
            } else {
                print!("{csv}");
            }
        }
        "to-json" if args.len() >= 3 => {
            let path = Path::new(&args[2]);
            let bytes = fs::read(path).expect("Не удалось прочитать файл");
            let ext = path.extension().and_then(|s| s.to_str());
            let res = doccore::convert_bytes_fast(&bytes, ext).expect("Ошибка конвертации");
            let tables = doccore::table_export::extract_tables_from_markdown(&res.markdown);
            println!("{}", serde_json::to_string_pretty(&tables).unwrap());
        }
        "diff" if args.len() >= 4 => {
            let p1 = Path::new(&args[2]);
            let p2 = Path::new(&args[3]);
            let b1 = fs::read(p1).expect("Не удалось прочитать первый файл");
            let b2 = fs::read(p2).expect("Не удалось прочитать второй файл");
            let report = doccore::diff_documents(
                &b1,
                p1.extension().and_then(|s| s.to_str()),
                &b2,
                p2.extension().and_then(|s| s.to_str()),
            )
            .expect("Ошибка сравнения");
            println!(
                "Изменения: +{} / -{} / ={}",
                report.added_count, report.removed_count, report.unchanged_count
            );
            for line in report.lines {
                match line.kind {
                    doccore::diff::DiffKind::Added => println!("+ {}", line.text),
                    doccore::diff::DiffKind::Removed => println!("- {}", line.text),
                    doccore::diff::DiffKind::Equal => {}
                }
            }
        }
        "strip-meta" if args.len() >= 4 => {
            let bytes = fs::read(&args[2]).expect("Не удалось прочитать PDF");
            let cleaned = doccore::pdf_ops::strip_metadata(&bytes).expect("Ошибка очистки");
            fs::write(&args[3], cleaned).expect("Не удалось сохранить PDF");
            println!("Готово: {}", args[3]);
        }
        "merge" if args.len() >= 5 => {
            let buffers: Vec<Vec<u8>> = args[3..]
                .iter()
                .map(|p| fs::read(p).expect("Не удалось прочитать PDF"))
                .collect();
            let refs: Vec<&[u8]> = buffers.iter().map(Vec::as_slice).collect();
            let merged = doccore::pdf_ops::merge_pdfs(&refs).expect("Ошибка склейки");
            fs::write(&args[2], merged).expect("Не удалось сохранить PDF");
            println!("Готово: {}", args[2]);
        }
        "split" if args.len() >= 4 => {
            let bytes = fs::read(&args[2]).expect("Не удалось прочитать PDF");
            let out_dir = Path::new(&args[3]);
            fs::create_dir_all(out_dir).expect("Не удалось создать папку");
            let parts = doccore::pdf_ops::split_pdf_single_pages(&bytes).expect("Ошибка разделения");
            for (i, part) in parts.iter().enumerate() {
                let target = out_dir.join(format!("page_{:03}.pdf", i + 1));
                fs::write(target, part).expect("Не удалось сохранить страницу");
            }
            println!("Разделено на {} файлов в {}", parts.len(), args[3]);
        }
        "rotate" if args.len() >= 6 => {
            let bytes = fs::read(&args[2]).expect("Не удалось прочитать PDF");
            let page: u32 = args[3].parse().expect("Неверный номер страницы");
            let angle: i64 = args[4].parse().expect("Неверный угол");
            let rotated = doccore::pdf_ops::rotate_page(&bytes, page, angle).expect("Ошибка поворота");
            fs::write(&args[5], rotated).expect("Не удалось сохранить PDF");
            println!("Готово: {}", args[5]);
        }
        "inspect-meta" if args.len() >= 3 => {
            let bytes = fs::read(&args[2]).expect("Не удалось прочитать PDF");
            let info = doccore::pdf_ops::inspect_metadata(&bytes).expect("Ошибка чтения метаданных");
            println!("{}", serde_json::to_string_pretty(&info).unwrap());
        }
        "reorder" if args.len() >= 5 => {
            let bytes = fs::read(&args[2]).expect("Не удалось прочитать PDF");
            let order: Vec<u32> = args[3]
                .split(',')
                .filter_map(|s| s.trim().parse::<u32>().ok())
                .collect();
            let out = doccore::pdf_ops::reorder_pages(&bytes, &order).expect("Ошибка перестановки");
            fs::write(&args[4], out).expect("Не удалось сохранить PDF");
            println!("Готово: {}", args[4]);
        }
        "search" if args.len() >= 4 => {
            let path = Path::new(&args[2]);
            let bytes = fs::read(path).expect("Не удалось прочитать файл");
            let ext = path.extension().and_then(|s| s.to_str());
            let res = doccore::convert_bytes_fast(&bytes, ext).expect("Ошибка конвертации");
            let hits = doccore::search::search_markdown(&res.markdown, &args[3], 50);
            println!("{}", serde_json::to_string_pretty(&hits).unwrap());
        }
        "presets" => {
            println!("{}", serde_json::to_string_pretty(&doccore::presets::default_presets()).unwrap());
        }
        "packs" => {
            println!("{}", serde_json::to_string_pretty(&doccore::ocr_packs::available_packs()).unwrap());
        }
        _ => {
            eprintln!("Неизвестная команда или не хватает аргументов");
            process::exit(1);
        }
    }
}
