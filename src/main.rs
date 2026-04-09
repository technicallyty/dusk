mod cli;
mod format;
mod render;
mod scan;
mod tree;

use std::time::Instant;

use clap::Parser;
use colored::control::set_override;

use crate::cli::Args;
use crate::format::{format_count, parse_size};
use crate::render::{render, RenderConfig};
use crate::scan::scan;

fn main() {
    let args = Args::parse();

    if args.no_color || std::env::var("NO_COLOR").is_ok() {
        set_override(false);
    }

    let path = &args.path;
    if !path.exists() {
        eprintln!("Error: path '{}' does not exist", path.display());
        std::process::exit(1);
    }

    eprint!(" Scanning {} ...", path.display());
    let start = Instant::now();

    let (mut root, stats) = scan(path, args.apparent);
    let elapsed = start.elapsed();

    eprintln!(
        " done ({} files, {} dirs, {:.1}s)",
        format_count(stats.file_count),
        format_count(stats.dir_count),
        elapsed.as_secs_f64(),
    );

    if stats.error_count > 0 {
        eprintln!(
            " ({} entries skipped due to permission errors)",
            stats.error_count
        );
    }

    // Apply min-size filter
    if let Some(ref min_size_str) = args.min_size {
        if let Some(min_bytes) = parse_size(min_size_str) {
            root.filter_min_size(min_bytes);
        } else {
            eprintln!("Warning: could not parse --min-size '{}', ignoring", min_size_str);
        }
    }

    // Sort
    root.sort_children(args.sort);

    // Truncate depth for display
    root.truncate_depth(args.depth);

    // Determine terminal width
    let term_width = terminal_size::terminal_size()
        .map(|(w, _)| w.0 as usize)
        .unwrap_or(80);

    let config = RenderConfig {
        terminal_width: term_width,
        max_depth: args.depth,
        top_n: args.top,
        no_color: args.no_color,
    };

    let output = render(&root, &config);
    print!("{}", output);
}
