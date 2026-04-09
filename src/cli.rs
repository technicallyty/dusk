use clap::Parser;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum SortBy {
    Size,
    Name,
    Count,
}

#[derive(Parser, Debug)]
#[command(name = "dusk", about = "Disk Usage SKetch — visualize directory sizes with ASCII bar charts")]
pub struct Args {
    /// Directory to scan
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// How many levels deep to display
    #[arg(short, long, default_value_t = 1)]
    pub depth: usize,

    /// Show only the top N entries
    #[arg(short = 'n', long)]
    pub top: Option<usize>,

    /// Hide entries smaller than this (e.g. 100M, 1G)
    #[arg(long)]
    pub min_size: Option<String>,

    /// Sort entries by size, name, or file count
    #[arg(long, value_enum, default_value_t = SortBy::Size)]
    pub sort: SortBy,

    /// Disable colored output
    #[arg(long)]
    pub no_color: bool,

    /// Show apparent size instead of disk usage
    #[arg(long)]
    pub apparent: bool,
}
