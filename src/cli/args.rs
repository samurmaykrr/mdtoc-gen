use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "mdtoc")]
#[command(about = "Markdown Table of Contents Generator", long_about = None)]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

impl Cli {
    /// Generate shell completions
    pub fn print_completions(shell: Shell) {
        let mut cmd = Self::command();
        generate(shell, &mut cmd, "mdtoc", &mut std::io::stdout());
    }
}

#[derive(Subcommand)]
pub enum Commands {
    /// Generate shell completions
    Completions {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: Shell,
    },

    /// Generate TOC and print to stdout
    Generate {
        /// Markdown file to process
        file: PathBuf,

        /// Maximum heading depth (1-6)
        #[arg(long, short = 'd', default_value = "6")]
        max_depth: usize,

        /// Minimum heading depth (1-6)
        #[arg(long, default_value = "1")]
        min_depth: usize,

        /// Use ordered (numbered) list
        #[arg(long, short = 'o')]
        ordered: bool,

        /// Indentation (number of spaces)
        #[arg(long, default_value = "2")]
        indent: usize,

        /// Don't include markers
        #[arg(long)]
        no_markers: bool,
    },

    /// Update TOC in file(s)
    Update {
        /// File(s) or directory to update
        #[arg(required = true)]
        paths: Vec<PathBuf>,

        /// Recursive directory processing
        #[arg(long, short = 'r')]
        recursive: bool,

        /// Dry run (don't write changes)
        #[arg(long)]
        dry_run: bool,

        /// Config file path
        #[arg(long, short = 'c')]
        config: Option<PathBuf>,

        /// Maximum heading depth
        #[arg(long, short = 'd')]
        max_depth: Option<usize>,

        /// Use ordered lists
        #[arg(long, short = 'o')]
        ordered: bool,
    },

    /// Check if TOC is up-to-date
    Check {
        /// File(s) to check
        #[arg(required = true)]
        files: Vec<PathBuf>,

        /// Config file path
        #[arg(long, short = 'c')]
        config: Option<PathBuf>,

        /// Exit with error if outdated
        #[arg(long)]
        strict: bool,
    },

    /// Initialize config file
    Init {
        /// Output path for config file
        #[arg(default_value = ".mdtoc.toml")]
        output: PathBuf,

        /// Force overwrite if exists
        #[arg(long, short = 'f')]
        force: bool,
    },
}
