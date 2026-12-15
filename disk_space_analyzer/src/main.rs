use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Clone)]
struct FileInfo {
    path: PathBuf,
    size: u64,
}

#[derive(Default)]
struct CategoryInfo {
    count: u64,
    size: u64,
}

#[derive(Default)]
struct ScanResult {
    total_files: u64,
    total_folders: u64,
    total_size: u64,
    largest_files: Vec<FileInfo>,
    categories: BTreeMap<String, CategoryInfo>,
}

fn main() {
    println!("========== DISK SPACE ANALYZER ==========");

    let directory = ask_for_directory();

    if !directory.exists() {
        println!("The path does not exist: {}", directory.display());
        return;
    }

    if !directory.is_dir() {
        println!("This is not a directory: {}", directory.display());
        return;
    }

    let mut result = ScanResult::default();

    scan_folder(&directory, &mut result);

    result.largest_files.sort_by(|a, b| {
        b.size
            .cmp(&a.size)
            .then_with(|| a.path.cmp(&b.path))
    });

    result.largest_files.truncate(10);

    print_report(&directory, &result);
}

fn ask_for_directory() -> PathBuf {
    print!("Enter folder path, or press Enter for current folder: ");
    io::stdout().flush().expect("Could not flush output.");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Could not read input.");

    let cleaned = input.trim().trim_matches('"').trim();

    if cleaned.is_empty() {
        env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    } else {
        PathBuf::from(cleaned)
    }
}

fn scan_folder(folder: &Path, result: &mut ScanResult) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            println!(
                "Warning: could not read folder '{}': {}",
                folder.display(),
                error
            );
            return;
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                println!("Warning: could not read one entry: {}", error);
                continue;
            }
        };

        let path = entry.path();

        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) => {
                println!(
                    "Warning: could not inspect '{}': {}",
                    path.display(),
                    error
                );
                continue;
            }
        };

        let file_type = metadata.file_type();

        // Skip symlinks to avoid loops and misleading sizes.
        if file_type.is_symlink() {
            continue;
        }

        if file_type.is_dir() {
            result.total_folders += 1;
            scan_folder(&path, result);
        } else if file_type.is_file() {
            let size = metadata.len();

            result.total_files += 1;
            result.total_size += size;

            add_to_category(&path, size, result);

            result.largest_files.push(FileInfo {
                path,
                size,
            });
        }
    }
}

fn add_to_category(path: &Path, size: u64, result: &mut ScanResult) {
    let category_name = category_for_file(path).to_string();

    let category = result
        .categories
        .entry(category_name)
        .or_insert_with(CategoryInfo::default);

    category.count += 1;
    category.size += size;
}

fn category_for_file(path: &Path) -> &'static str {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    match extension.as_str() {
        "pdf" => "PDF",

        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "svg" | "ico" => {
            "Images"
        }

        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" => "Videos",

        "mp3" | "wav" | "flac" | "aac" | "ogg" => "Audio",

        "txt" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "csv" => {
            "Documents"
        }

        "zip" | "rar" | "7z" | "tar" | "gz" => "Archives",

        "rs" | "py" | "js" | "ts" | "java" | "c" | "cpp" | "h" | "html"
        | "css" | "sql" | "toml" | "json" | "xml" => "Code",

        "" => "No Extension",

        _ => "Other",
    }
}

fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{} B", bytes);
    }

    let units = ["KB", "MB", "GB", "TB", "PB"];

    let mut value = bytes as f64 / 1024.0;
    let mut unit_index = 0;

    while value >= 1024.0 && unit_index < units.len() - 1 {
        value /= 1024.0;
        unit_index += 1;
    }

    format!("{:.2} {}", value, units[unit_index])
}

fn shorten_text(text: &str, max_width: usize) -> String {
    if max_width <= 3 {
        return "...".to_string();
    }

    if text.chars().count() <= max_width {
        return text.to_string();
    }

    let mut shortened: String = text.chars().take(max_width - 3).collect();
    shortened.push_str("...");
    shortened
}

fn print_report(directory: &Path, result: &ScanResult) {
    println!();
    println!("========== DISK SPACE ANALYZER ==========");
    println!("Directory:     {}", directory.display());
    println!("Total Files:   {}", result.total_files);
    println!("Total Folders: {}", result.total_folders);
    println!("Total Storage: {}", format_bytes(result.total_size));

    println!();
    println!("Largest Files:");

    if result.largest_files.is_empty() {
        println!("  No files found.");
    } else {
        let width = result
            .largest_files
            .iter()
            .map(|file| file.path.display().to_string().len())
            .max()
            .unwrap_or(20)
            .min(70);

        for (index, file) in result.largest_files.iter().enumerate() {
            let path_text = file.path.display().to_string();
            let path_text = shorten_text(&path_text, width);

            println!(
                "{:>2}. {:<width$} {:>12}",
                index + 1,
                path_text,
                format_bytes(file.size),
                width = width
            );
        }
    }

    println!();
    println!("File Categories:");

    if result.categories.is_empty() {
        println!("  No files found.");
    } else {
        let mut categories: Vec<(&String, &CategoryInfo)> =
            result.categories.iter().collect();

        categories.sort_by(|a, b| {
            b.1.size
                .cmp(&a.1.size)
                .then_with(|| a.0.cmp(b.0))
        });

        for (name, info) in categories {
            println!(
                "{:<15} {:>8} {:>12}",
                format!("{}:", name),
                info.count,
                format_bytes(info.size)
            );
        }
    }

    println!("=========================================");
}