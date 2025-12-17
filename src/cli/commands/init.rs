use crate::config::Config;
use anyhow::{Result, Context};
use colored::Colorize;
use std::path::PathBuf;

pub fn run(output: PathBuf, force: bool) -> Result<()> {
    // Check if file exists
    if output.exists() && !force {
        anyhow::bail!(
            "Config file already exists at {}. Use --force to overwrite.",
            output.display()
        );
    }

    // Create default config
    Config::create_default(&output)
        .context("Failed to create config file")?;

    println!(
        "{} Created config file at: {}",
        "✓".green(),
        output.display()
    );

    println!("\nYou can now customize the config file with your preferences.");
    println!("Run 'mdtoc update --config {}' to use this config.", output.display());

    Ok(())
}
