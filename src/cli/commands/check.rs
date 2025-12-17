use crate::config::Config;
use crate::processor::FileProcessor;
use anyhow::{Result, Context};
use colored::Colorize;
use std::path::PathBuf;

pub fn run(
    files: Vec<PathBuf>,
    config_path: Option<PathBuf>,
    strict: bool,
) -> Result<()> {
    // Load configuration
    let config = if let Some(config_file) = config_path {
        Config::from_file(config_file)
            .context("Failed to load config file")?
    } else if std::path::Path::new(".mdtoc.toml").exists() {
        Config::from_file(".mdtoc.toml")
            .context("Failed to load .mdtoc.toml")?
    } else {
        Config::default()
    };

    let processor = FileProcessor::new(config);
    let mut all_up_to_date = true;
    let mut error_occurred = false;

    for file in files {
        match processor.check(&file) {
            Ok(needs_update) => {
                if needs_update {
                    all_up_to_date = false;
                    println!(
                        "  {} {} (needs update)",
                        "✗".red(),
                        file.display()
                    );
                } else {
                    println!(
                        "  {} {} (up-to-date)",
                        "✓".green(),
                        file.display()
                    );
                }
            }
            Err(e) => {
                error_occurred = true;
                eprintln!(
                    "  {} {}: {}",
                    "✗".red(),
                    file.display(),
                    e
                );
            }
        }
    }

    println!();
    if error_occurred {
        anyhow::bail!("Errors occurred while checking files");
    } else if !all_up_to_date && strict {
        anyhow::bail!("Some files need TOC updates");
    } else if all_up_to_date {
        println!("{}", "All files are up-to-date!".green());
    } else {
        println!("{}", "Some files need updates.".yellow());
    }

    Ok(())
}
