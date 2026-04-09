# dusk

**Disk Usage SKetch** — a fast CLI tool that scans directories and visualizes their sizes with colored ASCII bar charts.

```
 Scanning /Users/you/dev ... done (331,447 files, 52,746 dirs, 7.5s)

   5.2 GB ┃█████████████░░░░░░░░░░░░░░░░░░░░░░░░░  35.4% ┃ argus/
   2.6 GB ┃███████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  17.7% ┃ cosmos/
   2.0 GB ┃█████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  13.7% ┃ regen/
 824.6 MB ┃██░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░   5.5% ┃ circom/
 715.4 MB ┃██░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░   4.8% ┃ celestia/
            (29 entries totaling 2.1 GB)
 ────────────────────────────────────────────────────────────────────────────────
  14.6 GB   Total (52,746 directories, 331,447 files)
```

Bars are color-coded: red for entries over 20% of the parent, yellow for 5–20%, and green for under 5%.

## Build

Requires [Rust](https://rustup.rs/) (1.70+).

```sh
cd dusk
cargo build --release
```

The binary is at `target/release/dusk`.

## Install

Copy the binary somewhere on your PATH:

```sh
cp target/release/dusk /usr/local/bin/
```

Or, if you prefer a user-local install:

```sh
mkdir -p ~/.local/bin
cp target/release/dusk ~/.local/bin/
```

Make sure `~/.local/bin` is in your PATH (add `export PATH="$HOME/.local/bin:$PATH"` to your `~/.zshrc` if needed).

## Usage

```
dusk [OPTIONS] [PATH]
```

If no path is given, dusk scans the current directory.

### Examples

```sh
# Scan current directory
dusk

# Scan your home directory, show top 10 entries
dusk ~ -n 10

# Drill two levels deep into a project
dusk ~/dev/myproject -d 2

# Find everything over 1 GB on the whole system
dusk / --min-size 1G

# Sort by name instead of size
dusk ~/dev --sort name

# Pipe to a file (colors disabled automatically, or use --no-color)
dusk ~ -n 20 --no-color > report.txt
```

## Options

| Flag | Short | Default | Description |
|------|-------|---------|-------------|
| `[PATH]` | | `.` | Directory to scan |
| `--depth` | `-d` | `1` | How many levels deep to display. Use `-d 2` or `-d 3` to see nested subdirectories with tree connectors. |
| `--top` | `-n` | all | Show only the top N largest entries. Remaining entries are collapsed into a summary line. |
| `--min-size` | | none | Hide entries smaller than this threshold. Accepts values like `100M`, `1G`, `500K`. |
| `--sort` | | `size` | Sort entries by `size` (largest first), `name` (alphabetical), or `count` (most files first). |
| `--no-color` | | off | Disable colored output. Also respects the `NO_COLOR` environment variable. |
| `--apparent` | | off | Show apparent file size instead of actual disk usage. By default, dusk reports disk usage (allocated blocks), which is what matters for freeing space. |
| `--help` | `-h` | | Print help information. |

## How it works

dusk uses parallel directory traversal (via [jwalk](https://crates.io/crates/jwalk)) to scan the filesystem quickly. Sizes are aggregated bottom-up so that each directory's size includes all of its descendants.

- **Symlinks** are not followed (avoids infinite loops and double-counting).
- **Permission errors** are skipped and summarized at the end (e.g., restricted macOS system directories).
- **Disk usage vs apparent size**: By default, dusk reports actual disk usage (`blocks * 512` on Unix), not the logical file size. Use `--apparent` to switch to logical size.

## Nested view

When using `-d 2` or higher, child entries are shown with tree connectors and their percentages are relative to their parent directory:

```
   5.2 GB ┃█████████████░░░░░░░░░░░░░░░░░░░░░░░░░  35.4% ┃ argus/
   2.6 GB     ┃███████████████░░░░░░░░░░░░░░░  50.3% ┃ ├── unity-projects/
   1.1 GB     ┃██████░░░░░░░░░░░░░░░░░░░░░░░░  21.3% ┃ ├── darkforest/
 232.3 MB     ┃█░░░░░░░░░░░░░░░░░░░░░░░░░░░░░   4.4% ┃ └── polaris-geth/
```

This makes it easy to see that `unity-projects/` is 50.3% of `argus/`, not 50.3% of the root.

## License

MIT
