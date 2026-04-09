use colored::Colorize;

use crate::format::{format_count, format_size, truncate_name};
use crate::tree::DirEntry;

const BAR_FILLED: char = '█';
const BAR_EMPTY: char = '░';
const SEP: &str = "┃";

pub struct RenderConfig {
    pub terminal_width: usize,
    pub max_depth: usize,
    pub top_n: Option<usize>,
    pub no_color: bool,
}

pub fn render(root: &DirEntry, config: &RenderConfig) -> String {
    let mut output = String::new();

    render_entries(&mut output, &root.children, root.size, 0, config);

    // Summary line
    let line_width = config.terminal_width.min(80);
    let separator: String = "─".repeat(line_width);
    output.push_str(&format!(" {}\n", separator));
    output.push_str(&format!(
        " {:>8}   Total ({} directories, {} files)\n",
        format_size(root.size),
        format_count(root.dir_count),
        format_count(root.file_count),
    ));

    output
}

fn render_entries(
    output: &mut String,
    entries: &[DirEntry],
    parent_size: u64,
    depth: usize,
    config: &RenderConfig,
) {
    let entries_to_show: &[DirEntry] = if let Some(n) = config.top_n {
        if depth == 0 { &entries[..n.min(entries.len())] } else { entries }
    } else {
        entries
    };

    let remaining = if let Some(n) = config.top_n {
        if depth == 0 && entries.len() > n {
            Some(&entries[n..])
        } else {
            None
        }
    } else {
        None
    };

    let count = entries_to_show.len();
    for (i, entry) in entries_to_show.iter().enumerate() {
        let is_last = i == count - 1 && remaining.is_none();
        render_entry(output, entry, parent_size, depth, is_last, config);

        // Render children if depth allows
        if depth + 1 < config.max_depth && !entry.children.is_empty() {
            render_entries(output, &entry.children, entry.size, depth + 1, config);
        }
    }

    // Collapsed entries
    if let Some(rest) = remaining {
        let rest_size: u64 = rest.iter().map(|e| e.size).sum();
        let rest_count = rest.len();
        output.push_str(&format!(
            "            ({} entries totaling {})\n",
            rest_count,
            format_size(rest_size).trim(),
        ));
    }
}

fn render_entry(
    output: &mut String,
    entry: &DirEntry,
    parent_size: u64,
    depth: usize,
    is_last: bool,
    config: &RenderConfig,
) {
    let size_col_width = 8;
    let pct_col_width = 6;
    let indent_width = depth * 4;
    let connector_width = if depth > 0 { 4 } else { 0 };
    let overhead = size_col_width + 3 + pct_col_width + 3 + indent_width + connector_width + 2; // separators + spacing
    let usable_width = config.terminal_width.min(100);
    let name_width = 20.min(usable_width.saturating_sub(overhead));
    let bar_width = usable_width.saturating_sub(overhead + name_width);

    let pct = if parent_size > 0 {
        (entry.size as f64 / parent_size as f64) * 100.0
    } else {
        0.0
    };

    let filled = if bar_width > 0 {
        ((pct / 100.0) * bar_width as f64).round() as usize
    } else {
        0
    };
    let empty = bar_width.saturating_sub(filled);

    let bar_filled_str: String = std::iter::repeat(BAR_FILLED).take(filled).collect();
    let bar_empty_str: String = std::iter::repeat(BAR_EMPTY).take(empty).collect();

    let pct_str = format!("{:5.1}%", pct);

    let display_name = if entry.is_dir {
        format!("{}/", entry.name)
    } else {
        entry.name.clone()
    };
    let display_name = truncate_name(&display_name, name_width);

    let indent: String = " ".repeat(indent_width);
    let connector = if depth > 0 {
        if is_last { "└── " } else { "├── " }
    } else {
        ""
    };

    // Color the bar based on percentage
    let colored_bar = if config.no_color {
        format!("{}{}", bar_filled_str, bar_empty_str)
    } else if pct > 20.0 {
        format!("{}{}", bar_filled_str.red(), bar_empty_str.dimmed())
    } else if pct > 5.0 {
        format!("{}{}", bar_filled_str.yellow(), bar_empty_str.dimmed())
    } else {
        format!("{}{}", bar_filled_str.green(), bar_empty_str.dimmed())
    };

    let colored_pct = if config.no_color {
        pct_str.normal().to_string()
    } else if pct > 20.0 {
        pct_str.red().bold().to_string()
    } else if pct > 5.0 {
        pct_str.yellow().to_string()
    } else {
        pct_str.dimmed().to_string()
    };

    output.push_str(&format!(
        " {:>8} {}{}{} {} {} {}{}\n",
        format_size(entry.size).trim(),
        indent,
        SEP,
        colored_bar,
        colored_pct,
        SEP,
        connector,
        display_name,
    ));
}
