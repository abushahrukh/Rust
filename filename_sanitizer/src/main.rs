use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Clone)]
enum RenameStatus {
    Ready,
    NoChange,
    Conflict(String),
}

struct RenamePlan {
    path: PathBuf,
    original_name: String,
    new_name: String,
    status: RenameStatus,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {}", error);
    }
}

fn run() -> io::Result<()> {
    println!("========== FILE NAME SANITIZER ==========");

    let folder = ask_for_folder()?;

    if !folder.exists() {
        println!("The path does not exist: {}", folder.display());
        return Ok(());
    }

    if !folder.is_dir() {
        println!("This is not a directory: {}", folder.display());
        return Ok(());
    }

    let mut plans = collect_plans(&folder)?;

    mark_conflicts(&mut plans);

    if !print_preview(&plans) {
        return Ok(());
    }

    if !ask_yes_no("Apply changes? (y/n): ")? {
        println!("No files were renamed.");
        return Ok(());
    }

    apply_renames(&plans);

    Ok(())
}

fn ask_for_folder() -> io::Result<PathBuf> {
    print!("Enter folder path, or press Enter for current folder: ");
    io::stdout().flush()?;

    let input = read_input_line()?;
    let cleaned = input.trim().trim_matches('"').trim();

    if cleaned.is_empty() {
        env::current_dir()
    } else {
        Ok(PathBuf::from(cleaned))
    }
}

fn read_input_line() -> io::Result<String> {
    let mut input = String::new();
    let bytes_read = io::stdin().read_line(&mut input)?;

    if bytes_read == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "no input provided",
        ));
    }

    Ok(input)
}

fn ask_yes_no(prompt: &str) -> io::Result<bool> {
    loop {
        print!("{}", prompt);
        io::stdout().flush()?;

        let input = read_input_line()?;

        match input.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" => return Ok(true),
            "n" | "no" => return Ok(false),
            _ => println!("Please enter y or n."),
        }
    }
}

fn collect_plans(folder: &Path) -> io::Result<Vec<RenamePlan>> {
    let mut paths = Vec::new();

    let entries = fs::read_dir(folder)?;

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
                println!("Warning: could not inspect '{}': {}", path.display(), error);
                continue;
            }
        };

        // Skip symlinks to avoid unexpected changes.
        if metadata.file_type().is_symlink() {
            continue;
        }

        // This program renames files only, not folders.
        if metadata.file_type().is_file() {
            paths.push(path);
        }
    }

    paths.sort();

    let mut plans = Vec::new();

    for path in paths {
        let original_name = match path.file_name().and_then(|name| name.to_str()) {
            Some(name) => name.to_string(),
            None => {
                println!(
                    "Warning: skipped file with non-UTF-8 name: {}",
                    path.display()
                );
                continue;
            }
        };

        let new_name = sanitize_filename(&original_name);

        let status = if new_name == original_name {
            RenameStatus::NoChange
        } else {
            RenameStatus::Ready
        };

        plans.push(RenamePlan {
            path,
            original_name,
            new_name,
            status,
        });
    }

    Ok(plans)
}

fn sanitize_filename(filename: &str) -> String {
    let path = Path::new(filename);

    let stem = path
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("file");

    let extension = path.extension().and_then(|name| name.to_str());

    let clean_stem = clean_part(stem);

    let clean_stem = if clean_stem.is_empty() {
        "file".to_string()
    } else {
        clean_stem
    };

    match extension {
        Some(ext) => {
            let clean_extension = clean_part(ext);

            if clean_extension.is_empty() {
                clean_stem
            } else {
                format!("{}.{}", clean_stem, clean_extension)
            }
        }
        None => clean_stem,
    }
}

fn clean_part(text: &str) -> String {
    let mut cleaned = String::new();
    let mut last_was_underscore = false;

    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            cleaned.push(ch.to_ascii_lowercase());
            last_was_underscore = false;
        } else {
            if !last_was_underscore {
                cleaned.push('_');
                last_was_underscore = true;
            }
        }
    }

    cleaned.trim_matches('_').to_string()
}

fn mark_conflicts(plans: &mut [RenamePlan]) {
    let mut target_counts: HashMap<String, usize> = HashMap::new();

    for plan in plans.iter() {
        *target_counts
            .entry(plan.new_name.clone())
            .or_insert(0) += 1;
    }

    for plan in plans.iter_mut() {
        let count = target_counts
            .get(&plan.new_name)
            .copied()
            .unwrap_or(0);

        if count > 1 {
            plan.status = RenameStatus::Conflict("duplicate target name".to_string());
            continue;
        }

        if plan.new_name != plan.original_name {
            let target = plan.path.with_file_name(plan.new_name.as_str());

            if target != plan.path && target.exists() && !same_existing_path(&plan.path, &target) {
                plan.status =
                    RenameStatus::Conflict("target name already exists".to_string());
            }
        }
    }
}


// The match pattern must be a tuple because fs::canonicalize() returns a tuple of Results.
fn same_existing_path(first: &Path, second: &Path) -> bool {
    match (fs::canonicalize(first), fs::canonicalize(second)) {
        (Ok(first_canonical), Ok(second_canonical)) => {
            first_canonical == second_canonical
        }
        _ => false,
    }
}

fn print_preview(plans: &[RenamePlan]) -> bool {
    let ready_count = plans
        .iter()
        .filter(|plan| matches!(&plan.status, RenameStatus::Ready))
        .count();

    let conflict_count = plans
        .iter()
        .filter(|plan| matches!(&plan.status, RenameStatus::Conflict(_)))
        .count();

    println!();
    println!("Preview:");
    println!("--------");

    for plan in plans {
        match &plan.status {
            RenameStatus::NoChange => {
                continue;
            }

            RenameStatus::Ready => {
                println!("Original: {}", plan.original_name);
                println!("New:      {}", plan.new_name);
                println!();
            }

            RenameStatus::Conflict(reason) => {
                println!("Original: {}", plan.original_name);
                println!("New:      {}", plan.new_name);
                println!("Skipped:  {}", reason);
                println!();
            }
        }
    }

    if ready_count == 0 && conflict_count == 0 {
        println!("All filenames are already clean.");
        return false;
    }

    println!("{} files require renaming.", ready_count);

    if conflict_count > 0 {
        println!("{} file(s) were skipped because of conflicts.", conflict_count);
    }

    ready_count > 0
}

fn apply_renames(plans: &[RenamePlan]) {
    println!();

    let mut renamed = 0;
    let mut failed = 0;

    for plan in plans {
        match &plan.status {
            RenameStatus::Ready => {
                let target = plan.path.with_file_name(plan.new_name.as_str());

                match fs::rename(&plan.path, &target) {
                    Ok(()) => {
                        println!("Renamed: {} -> {}", plan.original_name, plan.new_name);
                        renamed += 1;
                    }
                    Err(error) => {
                        println!(
                            "Failed to rename '{}': {}",
                            plan.original_name, error
                        );
                        failed += 1;
                    }
                }
            }

            _ => {}
        }
    }

    println!();
    println!("Renamed successfully: {}", renamed);
    println!("Failed: {}", failed);
}