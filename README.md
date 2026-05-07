# upkg

Universal package inventory and inspection for UNIX-like systems.

`upkg` is a fast Rust CLI + TUI that detects the host platform, discovers installed package managers, aggregates installed packages, and presents a normalized view across ecosystems. It is an observability layer for packages, not a replacement for native package managers.

## Why upkg?

Modern UNIX systems often have more than one package ecosystem on the same machine. A laptop might have:

- `apt` for system packages
- `brew` for user-space tooling
- `pacman` on Arch-based environments
- `dnf` on Fedora and related distributions

That makes package inventory fragmented. `upkg` solves that by providing:

- One command surface for detection and inspection
- One normalized package schema across managers
- One JSON output format for scripting and automation
- One interactive TUI for browsing package inventories quickly

## Highlights

- Cross-platform foundation for Linux and macOS
- BSD-ready detection fallback architecture
- Async-first execution using `tokio`
- Modular package manager adapters
- Normalized metadata model
- Human-readable table output
- Machine-readable JSON output
- Interactive `ratatui` dashboard
- Secure command execution without shell interpolation
- Production-oriented project organization

## Supported Platforms

### Current

- Linux
- macOS

### Designed For Future Extension

- BSD variants
- NixOS
- Container environments

## Supported Package Managers

### Implemented in MVP

- `apt`
- `pacman`
- `dnf`
- `brew`

### Planned Next

- `yum`
- `apk`
- `zypper`
- `nix`
- `snap`
- `flatpak`
- `macports`

## Core Commands

```bash
upkg detect
upkg managers
upkg list
upkg list --json
upkg list --manager apt
upkg tui
```

## What It Does

`upkg` provides a unified package inventory workflow:

1. Detect the operating system and distribution.
2. Discover supported package managers present on the host.
3. Query each detected manager asynchronously.
4. Normalize package metadata into a shared model.
5. Render results as a table, JSON, or interactive TUI.

## Unified Package Model

All adapters map native package data into the same schema:

```rust
Package {
    name: String,
    version: String,
    manager: String,
    arch: Option<String>,
    description: Option<String>,
}
```

This keeps output predictable for:

- shell pipelines
- automation scripts
- inventory systems
- future SBOM and security tooling

## Installation

There are three practical install paths:

1. Install from a local clone with the helper script
2. Install directly from GitHub with Cargo
3. Install from local source with plain `cargo install`

### Prerequisites

You need:

- Rust and Cargo installed
- A supported UNIX-like environment
- Access to one or more supported package managers if you want package inventory results

To verify Rust is available:

```bash
rustc --version
cargo --version
```

If Rust is not installed yet, install it with `rustup` and then reopen your shell.

### Option 1: Install From a Cloned Checkout

This is the easiest path if you already cloned the repository.

```bash
git clone <your-repo-url> upkg
cd upkg
./install.sh
```

What `install.sh` does:

- installs the binary with `cargo install --locked --path .`
- places the executable in `~/.cargo/bin`
- checks whether `~/.cargo/bin` is on your `PATH`
- appends the correct shell startup entry if needed

After installation, open a new shell or reload your current one.

Examples:

```bash
source ~/.bashrc
```

```bash
source ~/.zshrc
```

Then verify:

```bash
upkg --help
upkg detect
```

### Option 2: Install Directly From GitHub

Once the repository is published, this is the cleanest install flow for most users:

```bash
cargo install --git https://github.com/<owner>/upkg --locked upkg
```

After installation:

```bash
upkg detect
upkg list
```

### Option 3: Install From Local Source Without the Helper

If you prefer a minimal manual flow:

```bash
git clone <your-repo-url> upkg
cd upkg
cargo install --path . --locked
```

If `upkg` is not available immediately, add Cargo's bin directory to your shell `PATH`.

For `bash`:

```bash
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
```

For `zsh`:

```bash
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.zshrc
source ~/.zshrc
```

For `fish`:

```fish
fish_add_path $HOME/.cargo/bin
source ~/.config/fish/config.fish
```

## Quick Start

Once installed, the fastest way to understand the machine state is:

```bash
upkg detect
upkg managers
upkg list
```

If you want the interactive dashboard:

```bash
upkg tui
```

If you want machine-readable output:

```bash
upkg list --json
```

If you only care about one ecosystem:

```bash
upkg list --manager brew
```

## Setup Guide

This section is intended for first-time setup on a fresh machine.

### Linux Setup

1. Install Rust and Cargo.
2. Clone the repository or use `cargo install --git`.
3. Run `./install.sh` or `cargo install --path . --locked`.
4. Reload your shell configuration.
5. Confirm the binary is visible:

```bash
command -v upkg
upkg --help
```

6. Run a basic environment scan:

```bash
upkg detect
upkg managers
```

7. List packages:

```bash
upkg list
```

### macOS Setup

1. Install Xcode Command Line Tools if your machine does not have a Rust build toolchain yet.
2. Install Rust and Cargo.
3. Install `upkg` from the repository or GitHub.
4. Confirm Cargo's bin directory is on your `PATH`.
5. Run:

```bash
upkg detect
upkg managers
upkg list
```

On macOS, `brew` support is especially useful when Homebrew is installed alongside system tooling.

### Reinstall After Local Changes

If you change the code locally and want the globally installed `upkg` command to use the latest build:

```bash
./install.sh --force
```

## Usage

### `upkg detect`

Detects:

- operating system
- distribution or product name
- version
- architecture
- kernel version
- supported package managers present on the host

Example:

```bash
upkg detect
```

### `upkg managers`

Lists detected package managers and the binary path used for each one.

```bash
upkg managers
```

### `upkg list`

Lists installed packages across all detected supported managers.

```bash
upkg list
```

### `upkg list --json`

Outputs the normalized package inventory as JSON.

```bash
upkg list --json
```

### `upkg list --manager <manager>`

Filters output to one package manager.

```bash
upkg list --manager apt
upkg list --manager pacman
upkg list --manager dnf
upkg list --manager brew
```

### `upkg tui`

Launches the interactive terminal UI.

```bash
upkg tui
```

## TUI Guide

The TUI is designed for fast keyboard-driven inspection.

### Main Areas

- Package table
- System and manager sidebar
- Package details panel
- Status bar with filters and mode information

### Controls

- `q`: quit
- `Ctrl+C`: quit
- `↑` / `↓`: move selection
- `j` / `k`: move selection
- `/`: enter search mode
- `Enter`: leave search mode
- `Esc`: exit search mode or clear active interaction state
- `m`: cycle manager filters
- `s`: cycle sort field
- `r`: reverse sort order

### TUI Behavior

- package inventory loads asynchronously
- the UI renders immediately while package collection runs in the background
- manager filters update the table without relaunching
- the details panel follows the selected package

## Output Modes

### Human-Readable Tables

Default output is a terminal-friendly table for operators and developers.

### JSON

Use JSON when integrating with:

- shell scripts
- observability pipelines
- inventory exports
- future SBOM generation

## Example Output

Examples are included in the repository:

- [detect.txt](examples/cli/detect.txt)
- [managers.txt](examples/cli/managers.txt)
- [list.txt](examples/cli/list.txt)
- [list.json](examples/cli/list.json)

## Screenshots

Screenshot placeholders live under [assets/screenshots](assets/screenshots/README.md).

Suggested release assets:

- `dashboard.png`
- `search.png`
- `details.png`
- `dashboard.gif`

## Architecture Overview

```text
src/
├── cli/        # clap command definitions
├── detect/     # OS and package manager detection
├── managers/   # adapter implementations and aggregation
├── models/     # system, manager, and package models
├── output/     # table and JSON rendering
├── tui/        # ratatui application
├── utils/      # shared command execution helpers
├── lib.rs      # top-level orchestration
└── main.rs     # async entrypoint
```

### Design Principles

- trait-based adapters for extensibility
- strongly typed normalized models
- async process execution
- no shell interpolation
- secure direct command spawning
- clean separation of detection, collection, rendering, and UI

### Execution Model

- `which` discovers supported managers
- `tokio::process::Command` executes native package manager queries
- results are collected concurrently
- adapter-specific parsers convert native output into normalized `Package` records

## Package Manager Adapters

Each adapter implements the shared package manager trait and is isolated in its own module.

Current adapters:

- [src/managers/apt.rs](src/managers/apt.rs)
- [src/managers/pacman.rs](src/managers/pacman.rs)
- [src/managers/dnf.rs](src/managers/dnf.rs)
- [src/managers/brew.rs](src/managers/brew.rs)

This structure makes it straightforward to add future support for additional ecosystems without rewriting the CLI or TUI layers.

## Development Setup

If you want to contribute or modify the codebase locally:

### 1. Clone the repository

```bash
git clone <your-repo-url> upkg
cd upkg
```

### 2. Build the project

```bash
cargo build
```

### 3. Run the tool without installing globally

```bash
cargo run -- detect
cargo run -- managers
cargo run -- list
cargo run -- tui
```

### 4. Format the code

```bash
cargo fmt
```

### 5. Run static compilation checks

```bash
cargo check
```

### 6. Run tests

```bash
cargo test
```

### 7. Install the current local version globally

```bash
./install.sh --force
```

## Extending the Project

The codebase is intentionally structured for future growth.

High-value future features include:

- package search
- install/remove workflows
- dependency graphing
- lockfile export/import
- SBOM generation
- CVE scanning
- package diffing
- remote inventory collection
- telemetry integration
- plugin systems

### Adding a New Adapter

The current architecture supports incremental adapter additions.

Typical steps:

1. Add a new manager variant in [src/models/manager.rs](src/models/manager.rs)
2. Implement a new adapter module in `src/managers/`
3. Register it in [src/managers/mod.rs](src/managers/mod.rs)
4. Add detection logic in [src/detect/managers.rs](src/detect/managers.rs)
5. Verify normalized mapping into the shared `Package` model

## Security and Scope

`upkg` is intentionally conservative.

It does:

- inspect the local system
- query native package tools
- normalize and present package inventory

It does not:

- replace native package managers
- require root by design for the MVP
- mutate installed packages
- perform privileged package operations

## Troubleshooting

### `upkg: command not found`

Check whether the binary exists:

```bash
ls ~/.cargo/bin/upkg
```

Check whether Cargo's bin directory is on `PATH`:

```bash
echo $PATH
```

If needed, add:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

to your shell startup file and reload the shell.

### No package managers detected

Run:

```bash
upkg detect
upkg managers
```

If the machine uses an unsupported package manager, detection may return no results even though the system has packages installed.

### A manager is installed but package listing fails

Possible reasons:

- the manager binary is present but not functional
- command output differs from expected formatting
- the environment is restricted or containerized
- the package manager requires behavior not yet normalized by the adapter

Use `upkg detect` first and verify the expected manager path.

### TUI does not start correctly

Check:

- that you are in a real terminal
- that the terminal supports alternate screen mode
- that the binary was built successfully

You can also verify the CLI path still works:

```bash
upkg list
```

## Project Status

`upkg` currently ships as an MVP focused on detection, inventory, normalization, and interactive inspection. The architecture is production-oriented, but the supported manager list is intentionally narrow in the first release so the adapter layer stays maintainable.

## Repository Layout

```text
.
├── Cargo.toml
├── install.sh
├── src/
├── examples/
└── assets/
```

## License

MIT
