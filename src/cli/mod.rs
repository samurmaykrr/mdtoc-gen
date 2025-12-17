pub mod args;
pub mod commands;

pub use args::{Cli, Commands};

use anyhow::Result;
use clap::Parser;

/// Runs the CLI application.
pub fn run() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Completions { shell } => {
            Cli::print_completions(shell);
            Ok(())
        }

        Commands::Generate {
            file,
            max_depth,
            min_depth,
            ordered,
            indent,
            no_markers,
        } => commands::generate::run(file, max_depth, min_depth, ordered, indent, no_markers),

        Commands::Update {
            paths,
            recursive,
            dry_run,
            config,
            max_depth,
            ordered,
        } => commands::update::run(paths, recursive, dry_run, config, max_depth, ordered),

        Commands::Check {
            files,
            config,
            strict,
        } => commands::check::run(files, config, strict),

        Commands::Init { output, force } => commands::init::run(output, force),
    }
}
