use crate::config::Config;
use crate::processor::FileProcessor;
use anyhow::{Result, Context};
use colored::Colorize;
use std::path::PathBuf;
use walkdir::WalkDir;

pub fn run(
    paths: Vec<PathBuf>,
    recursive: bool,
    dry_run: bool,
    config_path: Option<PathBuf>,
    max_depth: Option<usize>,
    ordered: bool,
) -> Result<()> {
    // Load configuration
    let mut config = if let Some(config_file) = config_path {
        Config::from_file(config_file)
            .context("Failed to load config file")?
    } else {
        // Try to load .mdtoc.toml from current directory
        if std::path::Path::new(".mdtoc.toml").exists() {
            Config::from_file(".mdtoc.toml")
                .context("Failed to load .mdtoc.toml")?
        } else {
            Config::default()
        }
    };

    // Override config with CLI options
    if let Some(depth) = max_depth {
        config.toc.max_depth = depth;
    }
    if ordered {
        config.toc.ordered = true;
    }

    let processor = FileProcessor::new(config);
    let mut total_files = 0;
    let mut updated_files = 0;
    let mut error_files = 0;

    // Process each path
    for path in paths {
        if path.is_file() {
            // Process single file
            process_file(&processor, &path, dry_run, &mut total_files, &mut updated_files, &mut error_files);
        } else if path.is_dir() {
            // Process directory
            if recursive {
                for entry in WalkDir::new(&path)
                    .into_iter()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_type().is_file())
                    .filter(|e| {
                        e.path()
                            .extension()
                            .and_then(|s| s.to_str())
                            .map(|s| s == "md" || s == "markdown")
                            .unwrap_or(false)
                    })
                {
                    process_file(&processor, entry.path(), dry_run, &mut total_files, &mut updated_files, &mut error_files);
                }
            } else {
                eprintln!("{}: Directory requires --recursive flag", path.display());
                continue;
            }
        }
    }

    // Print summary
    println!("\n{}", "Summary:".bold());
    println!("  Total files processed: {}", total_files);
    println!("  Files updated: {}", updated_files.to_string().green());
    
    if error_files > 0 {
        println!("  Files with errors: {}", error_files.to_string().red());
    }

    if dry_run {
        println!("\n{}", "Note: This was a dry run. No files were modified.".yellow());
    }

    Ok(())
}

fn process_file(
    processor: &FileProcessor,
    path: &std::path::Path,
    dry_run: bool,
    total: &mut usize,
    updated: &mut usize,
    errors: &mut usize,
) {
    *total += 1;
    let result = processor.process(path, dry_run);

    if result.success {
        if result.updated {
            *updated += 1;
            println!(
                "  {} {} ({} headers)",
                "✓".green(),
                path.display(),
                result.headers_found
            );
        } else if dry_run {
            println!(
                "  {} {} (would update, {} headers)",
                "○".yellow(),
                path.display(),
                result.headers_found
            );
        } else {
            println!(
                "  {} {} (already up-to-date, {} headers)",
                "−".dimmed(),
                path.display(),
                result.headers_found
            );
        }
    } else {
        *errors += 1;
        eprintln!(
            "  {} {}: {}",
            "✗".red(),
            path.display(),
            result.error.unwrap_or_else(|| "Unknown error".to_string())
        );
    }
}
